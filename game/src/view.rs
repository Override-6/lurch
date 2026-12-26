use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::primitives::Aabb;
use bevy::camera::RenderTarget;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::cluster::ClusterConfig;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::render::renderer::RenderAdapterInfo;
use bevy::render::settings::Backends;
use bevy::render::view::screenshot::{save_to_disk, Screenshot, ScreenshotCaptured};
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use lurch::sim::math::V3;
use lurch::world::Tri;

use crate::convert::{dir, pos, rot, vfov, INCH};
use crate::data::Props;
use crate::sim::{Pose, Sim};
use crate::viewmodel::gpu_image;
use crate::{advance_frame, common, Config, Frame, FrameIndex, Paused, PendingShots, Watching};

pub const SKY: Color = Color::srgb(0.55, 0.70, 0.85);
pub const BODY_LAYER: usize = 2;
const TILE: f32 = 256.0;
const FLOOR: f32 = 16384.0;
const ROPE_RADIUS: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Window,
    Image { w: u32, h: u32 },
}

pub struct ViewPlugin {
    pub target: Target,
}

impl Default for ViewPlugin {
    fn default() -> Self {
        ViewPlugin { target: Target::Window }
    }
}

#[derive(Component)]
pub struct MainCamera;

#[derive(Component)]
pub struct Body;

/// The image the main camera renders into, when it is not a window.
#[derive(Resource, Clone)]
pub struct ViewImage(pub Handle<Image>);

#[derive(Resource, Clone, Copy)]
struct ViewTarget(Target);

/// The present mode asked for and the adapter in use, for the log and the HUD. Whether the
/// driver honoured the mode is not readable here.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct DisplayInfo {
    pub present: String,
    pub adapter: String,
    /// The render backend, as WebGL2 or Vulkan.
    pub backend: &'static str,
    /// It draws on the processor: no graphics card does.
    pub software: bool,
}

impl DisplayInfo {
    /// `name` as the driver gives it; `cpu`: the driver says it is no graphics card.
    pub fn new(name: &str, backend: Backends, cpu: bool) -> DisplayInfo {
        use Backends as B;
        let backend = match backend {
            B::VULKAN => "Vulkan",
            B::DX12 => "DirectX 12",
            B::METAL => "Metal",
            B::BROWSER_WEBGPU => "WebGPU",
            B::GL if cfg!(target_arch = "wasm32") => "WebGL2",
            B::GL => "OpenGL",
            _ => "none",
        };
        // Browsers wrap the card's name: `ANGLE (Intel, Mesa Intel(R) Graphics (RPL-P), OpenGL 4.6)`.
        let inner = name.strip_prefix("ANGLE (").and_then(|n| Some(n.split_once(", ")?.1.rsplit_once(", ")?.0));
        let named = name.to_lowercase();
        let software = cpu || ["swiftshader", "llvmpipe", "softpipe", "basic render"].iter().any(|s| named.contains(s));
        DisplayInfo { present: String::new(), adapter: inner.unwrap_or(name).to_string(), backend, software }
    }

    /// For the player: what draws the game.
    pub fn words(&self) -> String {
        let on = if self.software { "the processor (CPU), slow" } else { "the graphics card (GPU)" };
        let name = if self.adapter.is_empty() { String::new() } else { format!(": {}", self.adapter) };
        format!("{} on {on}{name}", self.backend)
    }
}

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        common(app);
        app.insert_resource(ViewTarget(self.target))
            .insert_resource(ClearColor(SKY))
            .insert_resource(GlobalAmbientLight::NONE)
            .init_resource::<DisplayInfo>()
            .add_systems(PreUpdate, draw_ground.run_if(resource_exists_and_changed::<crate::sim::Ground>))
            .add_systems(Startup, (setup, spawn_props, log_display))
            .add_systems(Update, (sync_camera.after(crate::viewmodel::Animate), sync_body, apply_cursor).in_set(Frame::View))
            .add_systems(Last, take_shots.before(advance_frame));
    }
}

/// Ambient light from the sky above and the floor below, so a face is shaded by where it
/// points even out of the sun.
pub fn sky_light(images: &mut Assets<Image>) -> EnvironmentMapLight {
    let (sky, ground) = (Color::srgb(0.80, 0.85, 0.92), Color::srgb(0.45, 0.43, 0.40));
    EnvironmentMapLight { intensity: 1500.0, ..EnvironmentMapLight::hemispherical_gradient(images, sky, sky.mix(&ground, 0.5), ground) }
}

fn srgb(r: f32, g: f32, b: f32) -> [f32; 4] {
    Color::srgb(r, g, b).to_linear().to_f32_array()
}

/// The two axes of the plane a triangle faces most: along the ground or the wall, then up it.
fn facing(&[a, b, c]: &Tri) -> (usize, usize) {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]].map(f32::abs);
    if n[2] >= n[0] && n[2] >= n[1] {
        (0, 1)
    } else if n[0] >= n[1] {
        (1, 2)
    } else {
        (0, 2)
    }
}

fn tint(t: &Tri) -> [f32; 4] {
    match facing(t) {
        (0, 1) => srgb(0.75, 0.75, 0.75),
        (1, 2) => srgb(0.80, 0.64, 0.50),
        _ => srgb(0.50, 0.62, 0.80),
    }
}

/// Units one repeat of the grid covers.
const GRID: f32 = 64.0;

/// What is drawn on every surface, to judge distance and speed by: a line every 16 units, a
/// strong one every 64, squares of 32 in two shades, and a grain that shows up close.
fn grid() -> Image {
    const SIZE: usize = 512;
    let unit = GRID / SIZE as f32;
    let mut level: Vec<f32> = (0..SIZE * SIZE)
        .map(|i| {
            let (x, y) = (i % SIZE, i / SIZE);
            let near = |every: f32| [x, y].map(|c| ((c as f32 + 0.5) * unit + every * 0.5).rem_euclid(every) - every * 0.5).map(f32::abs).into_iter().fold(f32::MAX, f32::min);
            let grain = |cell: usize| {
                let h = ((x / cell) as u32).wrapping_mul(0x9e37_79b1) ^ ((y / cell) as u32).wrapping_mul(0x85eb_ca77);
                let h = (h ^ h >> 15).wrapping_mul(0x2c1b_3c6d);
                (h >> 24) as f32 / 255.0 - 0.5
            };
            let shade = if (x * 2 / SIZE + y * 2 / SIZE).is_multiple_of(2) { 1.0 } else { 0.86 };
            let line = if near(64.0) < 0.7 { 0.45 } else if near(16.0) < 0.2 { 0.72 } else { 1.0 };
            (shade * line * (0.94 + 0.10 * grain(4) + 0.06 * grain(16))).clamp(0.0, 1.0)
        })
        .collect();
    // Each level is the mean of the one before, so the grid fades far off and does not shimmer.
    let (mut data, mut size, mut levels) = (Vec::new(), SIZE, 0);
    loop {
        data.extend(level.iter().flat_map(|v| { let b = (v * 255.0) as u8; [b, b, b, 255] }));
        levels += 1;
        if size == 1 {
            break;
        }
        let half = size / 2;
        level = (0..half * half).map(|i| { let (x, y) = (i % half * 2, i / half * 2); (level[y * size + x] + level[y * size + x + 1] + level[(y + 1) * size + x] + level[(y + 1) * size + x + 1]) / 4.0 }).collect();
        size = half;
    }
    let extent = Extent3d { width: SIZE as u32, height: SIZE as u32, depth_or_array_layers: 1 };
    let mut image = Image::new_uninit(extent, TextureDimension::D2, TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, anisotropy_clamp: 16, ..ImageSamplerDescriptor::linear() });
    image
}

fn floor_tiles(push: &mut impl FnMut(Tri, [f32; 4])) {
    let n = (2.0 * FLOOR / TILE) as i32;
    for i in 0..n {
        for j in 0..n {
            let (x0, y0) = (-FLOOR + i as f32 * TILE, -FLOOR + j as f32 * TILE);
            let (x1, y1) = (x0 + TILE, y0 + TILE);
            let grey = if (i + j) % 2 == 0 { 0.42 } else { 0.50 };
            let c = srgb(grey, grey, grey);
            push([[x0, y0, 0.0], [x1, y0, 0.0], [x1, y1, 0.0]], c);
            push([[x0, y0, 0.0], [x1, y1, 0.0], [x0, y1, 0.0]], c);
        }
    }
}

/// A rope's span drawn as a thin square tube: drawing only, ropes do not collide.
fn rope_tris(a: V3, b: V3, radius: f32) -> Vec<Tri> {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let side = if d[0].abs() < 1e-3 && d[1].abs() < 1e-3 { [1.0, 0.0, 0.0] } else { [-d[1], d[0], 0.0] };
    let l = (side[0] * side[0] + side[1] * side[1] + side[2] * side[2]).sqrt();
    let u = side.map(|c| c / l * radius);
    let w = [d[1] * u[2] - d[2] * u[1], d[2] * u[0] - d[0] * u[2], d[0] * u[1] - d[1] * u[0]];
    let lw = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt();
    let w = w.map(|c| c / lw * radius);
    let corner = |p: V3, s: f32, t: f32| [p[0] + u[0] * s + w[0] * t, p[1] + u[1] * s + w[1] * t, p[2] + u[2] * s + w[2] * t];
    let ring = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];
    let mut out = Vec::new();
    for i in 0..4 {
        let ((s0, t0), (s1, t1)) = (ring[i], ring[(i + 1) % 4]);
        let (p0, p1, q0, q1) = (corner(a, s0, t0), corner(a, s1, t1), corner(b, s0, t0), corner(b, s1, t1));
        out.push([p0, p1, q1]);
        out.push([p0, q1, q0]);
    }
    out
}

/// The side of a piece of the map drawn on its own.
const CHUNK: f32 = 2048.0;
/// Its positions, colours and places on the grid.
type Piece = (Vec<Vec3>, Vec<[f32; 4]>, Vec<[f32; 2]>);

/// The map as flat-shaded meshes, one for each square of it with their bounds, so the renderer
/// skips those out of view: the floor drawn as a checker (collision keeps its two triangles),
/// everything else tinted, and the ziplines' ropes.
pub fn map_meshes(map: &lurch::testmap::TestMap) -> Vec<(Mesh, Aabb)> {
    let tris = &map.tris;
    let mut chunks: std::collections::BTreeMap<(i32, i32), Piece> = Default::default();
    let mut push = |t: Tri, c: [f32; 4]| {
        let cell = |i: usize| ((t[0][i] + t[1][i] + t[2][i]) / 3.0 / CHUNK).floor() as i32;
        let (positions, colors, uvs) = chunks.entry((cell(0), cell(1))).or_default();
        let (a, b) = facing(&t);
        for v in t {
            positions.push(pos(v));
            colors.push(c);
            uvs.push([v[a] / GRID, -v[b] / GRID]);
        }
    };
    floor_tiles(&mut push);
    for t in &tris[2..] {
        push(*t, tint(t));
    }
    let rope = srgb(0.15, 0.15, 0.15);
    for z in map.ziplines.iter().filter(|z| z.rope) {
        for w in z.points.windows(2) {
            for t in rope_tris(w[0], w[1], ROPE_RADIUS) {
                push(t, rope);
            }
        }
    }
    chunks
        .into_values()
        .filter_map(|(positions, colors, uvs)| {
            let bounds = Aabb::enclosing(&positions)?;
            let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
                .with_computed_flat_normals();
            Some((mesh, bounds))
        })
        .collect()
}

/// A piece of the ground.
#[derive(Component)]
struct GroundPiece;

fn draw_ground(mut commands: Commands, old: Query<Entity, With<GroundPiece>>, ground: Res<crate::sim::Ground>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>, mut kept: Local<Option<Handle<StandardMaterial>>>) {
    for e in &old {
        commands.entity(e).despawn();
    }
    let material = kept.get_or_insert_with(|| materials.add(StandardMaterial { base_color: Color::WHITE, base_color_texture: Some(images.add(grid())), perceptual_roughness: 1.0, cull_mode: None, double_sided: true, ..default() }));
    for (mesh, bounds) in map_meshes(&ground.0) {
        commands.spawn((GroundPiece, Mesh3d(meshes.add(mesh)), MeshMaterial3d(material.clone()), bounds));
    }
}

#[allow(clippy::too_many_arguments)] // Bevy's system parameters
fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>, target: Res<ViewTarget>, pose: Res<Pose>, cfg: Res<Config>) {
    commands.spawn((
        DirectionalLight { shadow_maps_enabled: cfg.shadows, ..default() },
        Transform::default().looking_to(Vec3::new(0.55, -0.65, -0.52), Vec3::Y),
        RenderLayers::from_layers(&[0, 1, BODY_LAYER]),
    ));
    let projection = Projection::Perspective(PerspectiveProjection { near: 0.05, far: 2000.0, fov: vfov(pose.0.fov), ..default() });
    let transform = Transform::from_translation(pos(pose.0.origin)).with_rotation(rot(pose.0.angles));
    // One light cluster: the scene has no point or spot lights to sort into more, and each
    // cluster costs the frame.
    let mut camera = commands.spawn((Camera3d::default(), MainCamera, IsDefaultUiCamera, projection, transform, sky_light(&mut images), ClusterConfig::Single));
    if let Target::Image { w, h } = target.0 {
        let mut image = Image::new_target_texture(w, h, TextureFormat::Rgba8UnormSrgb, None);
        image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let handle = images.add(image);
        camera.insert(RenderTarget::Image(handle.clone().into()));
        commands.insert_resource(ViewImage(handle));
    }
    let grey = StandardMaterial { base_color: Color::srgb(0.6, 0.6, 0.6), ..default() };
    commands.spawn((Body, Mesh3d(meshes.add(Cuboid::default())), MeshMaterial3d(materials.add(grey)), RenderLayers::layer(BODY_LAYER), NotShadowCaster, Transform::default()));
}

/// Each prop mesh with its albedo tinted by its vertex colours; the models' winding is
/// clockwise.
fn spawn_props(mut commands: Commands, props: Option<Res<Props>>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>) {
    let Some(props) = props else { return };
    for m in &props.0 {
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, m.positions.iter().map(|&p| pos(p).to_array()).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, m.normals.iter().map(|&n| dir(n).to_array()).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, m.uvs.clone())
            .with_inserted_indices(Indices::U16(m.indices.chunks(3).flat_map(|t| [t[0], t[2], t[1]]).collect()));
        if !m.colors.is_empty() {
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, m.colors.iter().map(|&[r, g, b, a]| Color::srgba_u8(r, g, b, a).to_linear().to_f32_array()).collect::<Vec<_>>());
        }
        let base_color_texture = m.albedo.as_ref().and_then(gpu_image).map(|i| images.add(i));
        let material = materials.add(StandardMaterial { base_color_texture, perceptual_roughness: 0.8, ..default() });
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(material)));
    }
}

pub(crate) fn sync_camera(pose: Res<Pose>, mut cams: Query<(&mut Transform, &mut Projection), With<MainCamera>>) {
    for (mut t, mut proj) in &mut cams {
        *t = Transform::from_translation(pos(pose.0.origin)).with_rotation(rot(pose.0.angles));
        if let Projection::Perspective(p) = &mut *proj {
            p.fov = vfov(pose.0.fov);
        }
    }
}

fn sync_body(sim: Res<Sim>, mut bodies: Query<&mut Transform, With<Body>>) {
    let p = &sim.pilot.player;
    let (lo, hi) = if p.ducked() { (p.hull_duck_min, p.hull_duck_max) } else { (p.hull_min, p.hull_max) };
    let o = sim.pilot.origin;
    let centre = [o[0] + (lo[0] + hi[0]) * 0.5, o[1] + (lo[1] + hi[1]) * 0.5, o[2] + (lo[2] + hi[2]) * 0.5];
    let size = dir([hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]]).abs() * INCH;
    for mut t in &mut bodies {
        *t = Transform::from_translation(pos(centre)).with_scale(size);
    }
}

fn log_display(windows: Query<&Window, With<PrimaryWindow>>, adapter: Option<Res<RenderAdapterInfo>>, mut info: ResMut<DisplayInfo>) {
    *info = adapter.map_or(DisplayInfo { adapter: "none".into(), backend: "none", ..default() }, |a| {
        // Bevy does not pass the type of `device_type` on.
        DisplayInfo::new(&a.name, a.backend.into(), format!("{:?}", a.device_type) == "Cpu")
    });
    #[cfg(target_arch = "wasm32")]
    if info.adapter.is_empty() {
        info.adapter = crate::web::card();
    }
    info.present = windows.iter().next().map_or("none".into(), |w| format!("{:?}", w.present_mode));
    info!("present mode {} (requested), {}", info.present, info.words());
}

/// Paused shows the cursor and frees it; playing hides and locks it (X11 falls back to
/// confined). A focus change drops the grab, so resuming re-grabs.
fn apply_cursor(paused: Res<Paused>, watching: Res<Watching>, mut cursors: Query<&mut CursorOptions, With<PrimaryWindow>>) {
    if !paused.is_changed() && !watching.is_changed() {
        return;
    }
    for mut c in &mut cursors {
        (c.visible, c.grab_mode) = if paused.0 || watching.0 { (true, CursorGrabMode::None) } else { (false, CursorGrabMode::Locked) };
    }
}

/// Without a script the app exits once its screenshot is saved; with one, `script_end` waits
/// for it.
fn take_shots(mut commands: Commands, frame: Res<FrameIndex>, cfg: Res<Config>, mut pending: ResMut<PendingShots>) {
    let Some((at, path)) = &cfg.shot else { return };
    if frame.0 != *at || cfg.headless {
        return;
    }
    pending.0 += 1;
    commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path.clone())).observe(
        |_: On<ScreenshotCaptured>, mut pending: ResMut<PendingShots>, cfg: Res<Config>, mut exit: MessageWriter<AppExit>| {
            pending.0 -= 1;
            if pending.0 == 0 && !cfg.scripted {
                exit.write(AppExit::Success);
            }
        },
    );
}
