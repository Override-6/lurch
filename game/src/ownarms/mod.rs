//! First-person arms of our own, for whoever has no R5Reloaded install to read the game's from:
//! on the web page, above all. Their shape and their moves are the files of `assets/arms/`,
//! which a page fetches from the site and a desktop build carries.
//!
//! No fidelity claimed: they follow the same movement as the game's arms (`viewmodel`), at the
//! same pace, but every pose is ours. The hands are placed and the elbows follow, so in a mantle
//! they lie on the ledge itself. A swing is only seen: it does not lunge, since its timing is
//! not the game's.

pub mod gunplay;
pub mod model;
pub mod moves;

use std::collections::HashMap;

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::light::NotShadowCaster;
use bevy::math::Affine3A;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::prelude::*;
use lurch::anim::proxy::Traversal;
use lurch::anim::Activity;
use lurch::sim::buttons::IN_ATTACK;
use lurch::sim::cue::Cue;

use crate::convert::{pos, rot, vfov, INCH};
use crate::sim::{FrameCues, History, Pose as EyePose, Sim};
use crate::thirdperson::{FreeCamera, ThirdPerson};
use crate::view::{MainCamera, ViewImage};
use crate::gun::Gun;
use crate::viewmodel::{spawn_camera, GunRequests, InspectRequest, ViewmodelCamera, DEFAULT_VIEWMODEL_FOV, VIEWMODEL_LAYER};
use crate::{Config, Frame, Respawn};
use gunplay::{left_on, Gunplay, BELOW, MAGAZINE};
use model::{Curl, Model, Part, Piece};
use moves::{mix, Hand, Moves, Pace};

const CM: f32 = 0.01;
/// The wrist from the shoulder in the resting arm.
const WRIST: f32 = 54.14 * CM;
/// The shoulder from the eye.
const SHOULDER: Vec3 = Vec3::new(0.17, -0.23, 0.05);
/// The way an elbow bends.
const ELBOW: Vec3 = Vec3::new(0.6, -1.0, 0.15);
/// How far each joint of a finger, then of the thumb, closes, in degrees.
const FINGER: [f32; 3] = [72.0, 98.0, 62.0];
const THUMB: [f32; 3] = [30.0, 34.0, 46.0];
const THUMB_AXIS: Vec3 = Vec3::new(-0.56, -0.56, 0.49);
/// Closing fingers press against each other: how far each leans, in degrees (`tools/grips.py`).
const GATHER: [f32; 4] = [-7.0, 0.0, 7.0, 13.0];
/// Below this speed on the ground, in units a second, the arms idle.
const STILL: f32 = 25.0;
/// How long off the ground before the arms go up: not on a step down.
const OFF_GROUND: f32 = 0.09;
const ZIPLINE_MOUNTING: i32 = lurch::sim::zipline::MOUNTING;

pub struct OwnArmsPlugin;

impl Plugin for OwnArmsPlugin {
    fn build(&self, app: &mut App) {
        if app.world().resource::<Config>().r5r.is_some() {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        app.init_asset::<Fetched>().init_asset_loader::<FetchedLoader>().add_systems(Startup, ask).add_systems(Update, fetched.run_if(resource_exists::<Asked>).before(Frame::View));
        #[cfg(not(target_arch = "wasm32"))]
        app.add_systems(Startup, |mut commands: Commands| arrive(&mut commands, [MODEL.as_bytes(), MOVES.as_bytes(), SKIN, ITEMS[0].1, ITEMS[1].1, ITEMS[2].1]));
        app.init_resource::<InspectRequest>().add_systems(
            Update,
            (spawn.run_if(resource_added::<Files>), animate.run_if(resource_exists::<Rig>).in_set(crate::viewmodel::Animate)).chain().in_set(Frame::View),
        );
    }
}

pub const MODEL: &str = include_str!("../../assets/arms/arms.model");
pub const MOVES: &str = include_str!("../../assets/arms/arms.moves");

pub const SKIN: &[u8] = include_bytes!("../../assets/arms/arms.mesh");

/// What the hands hold, by the names `arms.model` gives.
pub const ITEMS: [(&str, &[u8]); 3] = [
    ("knife", include_bytes!("../../assets/arms/knife.mesh")),
    ("rifle", include_bytes!("../../assets/arms/rifle.mesh")),
    ("shotgun", include_bytes!("../../assets/arms/shotgun.mesh")),
];

/// The files, read, with the right arm and the left.
#[derive(Resource)]
struct Files {
    model: Model,
    moves: Moves,
    arms: [Mesh; 2],
    items: Vec<(&'static str, Vec<Piece>)>,
}

/// The model, the moves, the arm and the items, in that order.
fn arrive(commands: &mut Commands, [model, moves, skin, items @ ..]: [&[u8]; 6]) {
    let read = || {
        let model = Model::parse(&String::from_utf8_lossy(model)).map_err(|e| format!("arms.model: {e}"))?;
        let moves = Moves::parse(&String::from_utf8_lossy(moves)).map_err(|e| format!("arms.moves: {e}"))?;
        let arm = |left| model.arm(skin, left).map_err(|e| format!("arms.mesh: {e}"));
        let items = ITEMS.iter().zip(items).map(|(i, shape)| Ok((i.0, model::item(shape).map_err(|e| format!("{}.mesh: {e}", i.0))?))).collect::<Result<_, String>>()?;
        Ok::<_, String>(Files { arms: [arm(false)?, arm(true)?], items, model, moves })
    };
    match read() {
        Ok(files) => commands.insert_resource(files),
        Err(e) => warn!("{e}: playing without arms"),
    }
}

/// A file fetched from the site.
#[cfg(target_arch = "wasm32")]
#[derive(Asset, TypePath)]
struct Fetched(Vec<u8>);

#[cfg(target_arch = "wasm32")]
#[derive(Default, TypePath)]
struct FetchedLoader;

#[cfg(target_arch = "wasm32")]
impl bevy::asset::AssetLoader for FetchedLoader {
    type Asset = Fetched;
    type Settings = ();
    type Error = std::io::Error;

    async fn load(&self, reader: &mut dyn bevy::asset::io::Reader, _: &(), _: &mut bevy::asset::LoadContext<'_>) -> Result<Fetched, std::io::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Ok(Fetched(bytes))
    }

    fn extensions(&self) -> &[&str] {
        &["model", "moves", "mesh"]
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Resource)]
struct Asked([Handle<Fetched>; 6]);

#[cfg(target_arch = "wasm32")]
fn ask(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Asked(["arms/arms.model", "arms/arms.moves", "arms/arms.mesh", "arms/knife.mesh", "arms/rifle.mesh", "arms/shotgun.mesh"].map(|p| assets.load(p))));
}

#[cfg(target_arch = "wasm32")]
fn fetched(mut commands: Commands, asked: Res<Asked>, files: Res<Assets<Fetched>>) {
    let here = asked.0.each_ref().map(|h| files.get(h).map(|f| f.0.as_slice()));
    if here.iter().all(Option::is_some) {
        arrive(&mut commands, here.map(Option::unwrap_or_default));
        commands.remove_resource::<Asked>();
    }
}

/// The arms as they are drawn, and where their moves are.
#[derive(Resource)]
struct Rig {
    /// Right, then left.
    joints: [Vec<Entity>; 2],
    /// How much of each clip that goes on is shown.
    shares: HashMap<&'static str, f32>,
    /// Turns made since the start, by seconds and by way: a clip's own length divides them.
    clock: f32,
    way: f32,
    /// The clips playing once, each since how long and for how long: its own length, or a gun's.
    once: Vec<(&'static str, f32, Option<f32>)>,
    /// The mantle's hands: how much they hold the ledge, and the ledge last held.
    hold: f32,
    ledge: Option<Traversal>,
    /// The hands lag the view and the fall, and dip on a landing.
    sway: Spring,
    dip: Spring,
    angles: [f32; 3],
    now: f32,
    left_ground: f32,
    attack: bool,
    cuts: u32,
    /// What is in the hand: an item of the model.
    held: Option<&'static str>,
    /// A shot throws the gun back.
    kick: Spring,
    /// What moves on the gun itself.
    gun: Gunplay,
}

#[derive(Component)]
struct ArmPart;

#[derive(Component)]
struct Held(&'static str, Part);

#[derive(Default)]
struct Spring {
    at: Vec2,
    speed: Vec2,
}

impl Spring {
    /// Toward `to`, the same whatever the frame rate.
    fn step(&mut self, to: Vec2, stiff: f32, damp: f32, dt: f32) {
        let n = (dt * 480.0).ceil().clamp(1.0, 64.0);
        for _ in 0..n as u32 {
            self.speed += ((to - self.at) * stiff - self.speed * damp) * (dt / n);
            self.at += self.speed * (dt / n);
        }
    }
}

#[allow(clippy::too_many_arguments)] // Bevy's system parameters
fn spawn(
    mut commands: Commands,
    files: Res<Files>,
    sim: Res<Sim>,
    pose: Res<EyePose>,
    image: Option<Res<ViewImage>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    main: Query<Entity, With<MainCamera>>,
    cams: Query<(), With<ViewmodelCamera>>,
) {
    if cams.is_empty() {
        spawn_camera(&mut commands, &main, true, DEFAULT_VIEWMODEL_FOV, &pose, image.as_deref(), &mut images);
    }
    let cloth = materials.add(StandardMaterial { perceptual_roughness: 0.82, reflectance: 0.3, ..default() });
    let steel = materials.add(StandardMaterial { perceptual_roughness: 0.34, metallic: 0.55, ..default() });
    let bones = files.model.bones.len();
    let still = binds.add(SkinnedMeshInverseBindposes::from(vec![Mat4::IDENTITY; bones]));
    let drawn = |mesh: Handle<Mesh>, material: &Handle<StandardMaterial>| (Mesh3d(mesh), MeshMaterial3d(material.clone()), RenderLayers::layer(VIEWMODEL_LAYER), NoFrustumCulling, NotShadowCaster, Transform::default(), ArmPart);
    let joints = [false, true].map(|left| {
        let joints: Vec<Entity> = (0..bones).map(|_| commands.spawn(GlobalTransform::IDENTITY).id()).collect();
        commands.spawn((drawn(meshes.add(files.arms[left as usize].clone()), &cloth), SkinnedMesh { inverse_bindposes: still.clone(), joints: joints.clone() }));
        joints
    });
    let paint = materials.add(StandardMaterial { perceptual_roughness: 0.6, reflectance: 0.4, ..default() });
    let fire = materials.add(StandardMaterial { unlit: true, cull_mode: None, ..default() });
    for (name, parts) in &files.items {
        for (part, metal, mesh) in parts {
            let material = if matches!(part, Part::Flash | Part::Glow) { &fire } else if *metal { &steel } else { &paint };
            commands.spawn((drawn(meshes.add(mesh.clone()), material), Held(name, *part)));
        }
    }
    commands.insert_resource(Rig {
        joints,
        shares: HashMap::from([("idle", 1.0)]),
        clock: 0.0,
        way: 0.0,
        once: vec![("draw", 0.0, None)],
        hold: 0.0,
        ledge: None,
        sway: Spring::default(),
        dip: Spring::default(),
        angles: pose.0.angles,
        now: sim.view_now,
        left_ground: 0.0,
        attack: false,
        cuts: 0,
        held: None,
        kick: Spring::default(),
        gun: Gunplay::default(),
    });
}

/// The item of `arms.model` that stands for what is held.
fn item(cfg: &Config) -> Option<&'static str> {
    cfg.heirloom.map(|h| match h.name {
        "flatline" => "rifle",
        "peacekeeper" => "shotgun",
        _ => "knife",
    })
}

/// The clip in place of `name` with a gun in the hands.
fn armed(name: &'static str) -> &'static str {
    match name {
        "idle" | "crouch" => "gunidle",
        "run" => "gunrun",
        "sprint" => "gunsprint",
        "slide" => "gunslide",
        "air" => "gunair",
        other => other,
    }
}

/// The clip that goes on for a player like this.
fn going(sim: &Sim, mantling: bool, climbing: bool, off_ground: f32) -> &'static str {
    let p = &sim.pilot.player;
    let [x, y, _] = sim.pilot.velocity;
    if mantling {
        "mantle"
    } else if climbing {
        "climb"
    } else if p.zipline_state >= ZIPLINE_MOUNTING {
        "zipline"
    } else if p.sliding && p.ground.is_some() {
        "slide"
    } else if off_ground > OFF_GROUND {
        "air"
    } else if x.hypot(y) < STILL {
        "idle"
    } else if p.ducked() {
        "crouch"
    } else if p.sprinting {
        "sprint"
    } else {
        "run"
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where a hand is to be, from the eye, as a right hand: a left one is reflected before and after.
#[derive(Clone, Copy)]
pub struct Reach {
    pub at: Vec3,
    pub turn: Quat,
    pub curl: Curl,
}

/// Fingers closed by a share, and the thumb. A loose hand closes more toward its little finger.
fn curl(fingers: f32, thumb: f32) -> Curl {
    let mut c = [0.0; 17];
    for (f, more) in [-0.1, 0.0, 0.07, 0.13].into_iter().enumerate() {
        let share = (fingers + more * (1.0 - fingers) * 2.0).clamp(0.0, 1.0);
        c[f * 3..f * 3 + 3].copy_from_slice(&FINGER.map(|a| a * share));
    }
    c[12..15].copy_from_slice(&(THUMB_AXIS.normalize() * THUMB[0] * thumb).to_array());
    (c[15], c[16]) = (THUMB[1] * thumb, THUMB[2] * thumb);
    c
}

fn between(a: Curl, b: Curl, k: f32) -> Curl {
    std::array::from_fn(|i| a[i].lerp(b[i], k))
}

impl Reach {
    pub fn of(h: Hand) -> Reach {
        let turn = Quat::from_rotation_y(h[4].to_radians()) * Quat::from_rotation_x(h[3].to_radians()) * Quat::from_rotation_z(-h[5].to_radians());
        Reach { at: Vec3::new(h[0], h[1], -h[2]) * CM, turn, curl: curl(h[6], h[7]) }
    }
}

impl Reach {
    fn toward(&self, to: &Reach, k: f32) -> Reach {
        Reach { at: self.at.lerp(to.at, k), turn: self.turn.slerp(to.turn, k), curl: between(self.curl, to.curl, k) }
    }
}

fn mirrored(q: Quat) -> Quat {
    Quat::from_xyzw(q.x, -q.y, -q.z, q.w)
}

/// Where each bone goes from its place in the resting arm, for a hand at `r`: the elbow is bent
/// for the hand to get there, and the shoulder follows a hand out of reach.
pub fn solve(m: &Model, r: &Reach) -> Vec<Affine3A> {
    let bone = |n: &str| m.bone(n).map(|i| m.bones[i].at).unwrap_or_default();
    let (shoulder, elbow, wrist) = (bone("upper"), bone("fore"), bone("hand"));
    let (upper, fore) = (shoulder.distance(elbow), elbow.distance(wrist));
    let away = r.at - SHOULDER;
    let far = away.length().max(1e-4);
    let way = away / far;
    let reach = far.clamp((upper - fore).abs() + 0.02, (upper + fore) * 0.995);
    let from = r.at - way * reach;
    let along = (upper * upper - fore * fore + reach * reach) / (2.0 * reach);
    let bend = ELBOW.reject_from_normalized(way).normalize_or(Vec3::NEG_Y);
    let mid = from + way * along + bend * (upper * upper - along * along).max(0.0).sqrt();
    let looking = |to: Vec3, up: Vec3| Transform::default().looking_to(to, up).rotation;
    let put = |at: Vec3, turn: Quat, rest: Vec3| Affine3A::from_rotation_translation(turn, at - turn * rest);
    let mut out: Vec<Affine3A> = Vec::with_capacity(m.bones.len());
    for b in &m.bones {
        let digit = b.name.as_bytes().last().filter(|c| c.is_ascii_digit()).map(|c| (c - b'1') as usize % 3);
        let place = match (b.name.as_str(), digit) {
            ("upper", _) => put(from, looking(mid - from, r.turn * Vec3::Y * 0.6 - bend * 0.4), shoulder),
            // A forearm turns with its hand, though not all the way.
            ("fore", _) => put(mid, looking(r.at - mid, r.turn * Vec3::Y * 0.88 - bend * 0.12), elbow),
            ("hand", _) => put(r.at, r.turn, wrist),
            (name, Some(d)) => {
                let first = ["index", "middle", "ring", "little"].iter().position(|f| name.starts_with(f));
                let turn = if let Some(f) = first {
                    // A closing finger comes in line with the others.
                    let along = bone(&format!("{}2", &name[..name.len() - 1])) - bone(&format!("{}1", &name[..name.len() - 1]));
                    let splay = along.x.atan2(-along.z);
                    let axis = Quat::from_rotation_y(-splay) * Vec3::X;
                    let ease = if d == 0 { (r.curl[f * 3] / 60.0).clamp(0.0, 1.0) } else { 0.0 };
                    let straight = Quat::from_rotation_z(-GATHER[f].to_radians() * ease) * Quat::from_rotation_y(splay * ease);
                    straight * Quat::from_axis_angle(axis, -r.curl[f * 3 + d].to_radians())
                } else if d == 0 {
                    Quat::from_scaled_axis(Vec3::new(r.curl[12], r.curl[13], r.curl[14]) * std::f32::consts::PI / 180.0)
                } else {
                    Quat::from_axis_angle(THUMB_AXIS.normalize(), r.curl[14 + d].to_radians())
                };
                let up = b.parent.map_or(Affine3A::IDENTITY, |p| out[p]);
                up * put(b.at, turn, b.at)
            }
            _ => b.parent.map_or(Affine3A::IDENTITY, |p| out[p]),
        };
        out.push(place);
    }
    out
}

/// A hand flat on the ledge of a mantle, from the eye, as a right hand. The world and the arms are
/// drawn with different fields of view: `wide` moves the hand to where the ledge is seen.
fn on_ledge(t: &Traversal, eye: &Transform, left: bool, wide: f32) -> Reach {
    let ahead = pos(t.forward).normalize_or(Vec3::NEG_Z);
    let side = ahead.cross(Vec3::Y) * if left { -1.0 } else { 1.0 };
    let at = pos(t.ledge) + side * (9.5 * INCH) - ahead * (1.0 * INCH) + Vec3::Y * (1.1 * INCH);
    let back = eye.rotation.inverse();
    let mut at = back * (at - eye.translation);
    at *= Vec3::new(wide, wide, 1.0);
    let mut turn = back * Transform::default().looking_to(ahead - side * 0.25, Vec3::Y).rotation;
    if left {
        at.x = -at.x;
        turn = mirrored(turn);
    }
    Reach { at, turn, curl: curl(0.12, 0.1) }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)] // Bevy's system parameters
fn animate(
    mut rig: ResMut<Rig>,
    files: Res<Files>,
    (sim, cues, history, eye, cfg): (Res<Sim>, Res<FrameCues>, Option<Res<History>>, Res<EyePose>, Res<Config>),
    (tp, free, mut inspect, gun, mut asked): (Option<Res<ThirdPerson>>, Option<Res<FreeCamera>>, ResMut<InspectRequest>, Option<Res<Gun>>, ResMut<GunRequests>),
    mut respawns: MessageReader<Respawn>,
    mut shown: Query<(&mut Visibility, Option<&Held>), With<ArmPart>>,
    mut items: Query<(&mut Transform, &Held)>,
    mut joints: Query<&mut GlobalTransform, Without<ArmPart>>,
    cams: Query<(&Projection, Has<MainCamera>)>,
) {
    let rig = &mut *rig;
    let moves = &files.moves;
    let mut dt = sim.view_now - rig.now;
    rig.now = sim.view_now;
    let [x, y, z] = sim.pilot.velocity;
    let mut turned = [eye.0.angles[0] - rig.angles[0], eye.0.angles[1] - rig.angles[1]].map(|a| (a + 180.0).rem_euclid(360.0) - 180.0);
    rig.angles = eye.0.angles;
    if respawns.read().count() > 0 || dt.abs() > 0.25 {
        (dt, turned) = (0.0, [0.0; 2]);
        rig.once.retain(|o| o.0.ends_with("draw"));
        rig.kick = Spring::default();
        rig.gun = Gunplay::default();
        (rig.sway, rig.dip, rig.hold, rig.ledge) = (Spring::default(), Spring::default(), 0.0, None);
    }

    let (mut mantling, mut climbing) = (None, false);
    for s in &cues.0 {
        mantling = s.traversal;
        climbing = s.climb.is_some();
        for c in &s.cues {
            match *c {
                Cue::Jump { wall, .. } => {
                    rig.once.retain(|o| !matches!(o.0, "jump" | "walljump"));
                    rig.once.push((if wall { "walljump" } else { "jump" }, 0.0, None));
                }
                Cue::Land { speed, .. } => rig.dip.speed.y -= (speed.abs() * 0.0021).min(1.1),
                Cue::SlideBoost => rig.dip.speed.y -= 0.35,
                _ => {}
            }
        }
    }
    if cues.0.is_empty() && rig.hold > 0.0 && dt == 0.0 {
        mantling = rig.ledge;
    }
    let attack = history.and_then(|h| h.0.back().map(|s| s.cmd.buttons & IN_ATTACK != 0)).unwrap_or(false);
    let gun = gun.filter(|g| g.holding());
    if attack && !rig.attack && gun.is_none() && mantling.is_none() && !rig.once.iter().any(|o| o.0.starts_with("cut") && o.1 < 0.3) {
        rig.once.retain(|o| !o.0.starts_with("cut") && o.0 != "inspect");
        rig.once.push((["cut1", "cut2"][rig.cuts as usize % 2], 0.0, None));
        rig.cuts += 1;
    }
    rig.attack = attack;
    let held = item(&cfg);
    if held != rig.held {
        rig.held = held;
        rig.gun = Gunplay::default();
        rig.once.clear();
        rig.once.push((if gun.is_some() { "gundraw" } else { "draw" }, 0.0, None));
    }
    let mut moves_asked = std::mem::take(&mut asked.moves);
    asked.delayed.retain(|(at, a)| {
        let due = *at <= sim.view_now;
        if due {
            moves_asked.push(*a);
        }
        !due
    });
    asked.ads = None;
    rig.gun.tick(dt);
    for a in moves_asked {
        match a {
            Activity::VM_PRIMARYATTACK => {
                rig.once.retain(|o| o.0 != "guninspect");
                rig.gun.fired();
                rig.kick.speed += if held == Some("shotgun") { Vec2::new(1.5, 5.5) } else { Vec2::new(0.55, 0.9) };
            }
            Activity::VM_RELOAD | Activity::VM_RELOADEMPTY => {
                let long = gun.as_ref().and_then(|g| g.body_state().1).map(|end| (end - sim.view_now).max(0.3));
                rig.once.retain(|o| !matches!(o.0, "guninspect" | "gunreload" | "gunreloadbehind" | "gunlever"));
                rig.gun.empty = a == Activity::VM_RELOADEMPTY;
                rig.once.push((if held == Some("shotgun") { "gunreload" } else { "gunreloadbehind" }, 0.0, long));
            }
            Activity::VM_RECHAMBER => rig.once.push(("gunlever", 0.0, None)),
            _ => {}
        }
    }
    if std::mem::take(&mut inspect.0) {
        let name = if gun.is_some() { "guninspect" } else { "inspect" };
        if !rig.once.iter().any(|o| o.0 == name || o.0.starts_with("gunreload")) {
            rig.once.push((name, 0.0, None));
        }
    }

    let ground = sim.pilot.player.ground.is_some();
    rig.left_ground = if ground { 0.0 } else { rig.left_ground + dt.max(0.0) };
    let jumped = rig.once.iter().any(|o| o.0.ends_with("jump"));
    let on = {
        let on = going(&sim, mantling.is_some(), climbing, if jumped && !ground { 1.0 } else { rig.left_ground });
        if gun.is_some() { armed(on) } else { on }
    };
    rig.clock += dt;
    rig.way += x.hypot(y) * dt;
    let fade = moves.get(on).map_or(0.15, |c| c.fade.0);
    rig.shares.entry(on).or_insert(0.0);
    for (name, share) in &mut rig.shares {
        let to = (*name == on) as u32 as f32;
        *share += (to - *share) * (1.0 - (-dt.abs() * 2.6 / fade).exp());
    }
    rig.shares.retain(|name, s| *s > 1e-3 || *name == on);
    let whole: f32 = rig.shares.values().sum();

    let mantle = mantling.or(rig.ledge).map_or(1.0, |t| t.cycle);
    let mut hands = [None::<Hand>; 2];
    let mut had = [0.0; 2];
    // How much of what goes on leaves the left hand to the gun.
    let mut on_it = 0.0;
    let mut shares: Vec<_> = rig.shares.iter().collect();
    shares.sort_by_key(|s| *s.0);
    for (name, share) in shares {
        let Some(c) = moves.get(name) else { continue };
        let t = match c.pace {
            Pace::Loop(s) | Pace::Once(s) => rig.clock / s,
            Pace::Stride(u) => rig.way / u,
            Pace::Mantle => mantle,
        };
        let new = c.at(t);
        if new[1].is_none() {
            on_it += share / whole;
        }
        for ((h, new), had) in hands.iter_mut().zip(new).zip(&mut had) {
            let Some(new) = new else { continue };
            *had += share;
            *h = Some(h.map_or(new, |old| mix(old, new, share / *had)));
        }
    }
    let aim = gun.as_ref().and_then(|g| g.crosshair(sim.view_now)).map_or(0.0, |c| smooth(c.1));
    if let (Some(h), Some(c)) = (hands[0], moves.get("gunaim")) {
        hands[0] = c.at(rig.clock / 3.2)[0].map(|to| mix(h, to, aim));
    }
    let mut play = rig.gun.still(held == Some("shotgun"));
    rig.once.retain_mut(|(name, t, own)| {
        let Some(c) = moves.get(name) else { return false };
        let Pace::Once(long) = c.pace else { return false };
        let long = own.unwrap_or(long);
        *t += dt.max(0.0);
        // Landed: a jump has nothing left to show. Going back in time, neither has anything.
        if *t >= long || dt < 0.0 || name.ends_with("jump") && ground && *t > 0.08 {
            return false;
        }
        let share = smooth(*t / c.fade.0).min(smooth((long - *t) / c.fade.1)) * if mantling.is_some() { 0.0 } else { 1.0 };
        // Aiming, a jump or the next shell does not take the sights off the eye.
        let share = share * if name.starts_with("gun") && *name != "gunlever" { 1.0 } else { 1.0 - aim };
        if gun.is_some() && name.ends_with("jump") {
            return true;
        }
        let new = c.at(*t / long);
        play.over(name, *t / long, rig.gun.empty);
        for (h, new) in hands.iter_mut().zip(new) {
            if let (Some(a), Some(b)) = (*h, new) {
                *h = Some(mix(a, b, share));
            }
        }
        true
    });

    // The hands come after the view and after the body.
    if dt > 0.0 {
        let lag = Vec2::new(turned[1] / dt, turned[0] / dt) * 0.00007;
        rig.sway.step(lag.clamp(Vec2::splat(-0.028), Vec2::splat(0.028)), 260.0, 26.0, dt);
        let fall = if ground { 0.0 } else { (-z * 0.00005).clamp(-0.02, 0.03) };
        rig.dip.step(Vec2::new(0.0, fall), 190.0, 20.0, dt);
        rig.kick.step(Vec2::ZERO, 320.0, 24.0, dt);
    }
    let fov = |main: bool| cams.iter().find(|c| c.1 == main).and_then(|c| if let Projection::Perspective(p) = c.0 { Some((p.fov * 0.5).tan()) } else { None });
    let wide = fov(false).unwrap_or((vfov(DEFAULT_VIEWMODEL_FOV) * 0.5).tan()) / fov(true).unwrap_or(1.0);
    let root = Transform::from_translation(pos(eye.0.origin)).with_rotation(rot(eye.0.angles));
    if mantling.is_some() {
        rig.ledge = mantling;
    }
    // They let go as the body comes over the ledge.
    let hold = if mantling.is_some() && mantle < 0.62 { 1.0 } else { 0.0 };
    rig.hold += (hold - rig.hold) * (1.0 - (-dt.abs() * 22.0).exp());
    if rig.hold < 1e-3 && mantling.is_none() {
        rig.ledge = None;
    }

    let hidden = tp.is_some_and(|t| t.0) || free.is_some_and(|f| f.0);
    // Both hands are taken: what they hold is put away.
    let away = matches!(on, "mantle" | "climb" | "zipline");
    for (mut v, item) in &mut shown {
        let off = item.is_some_and(|i| away || Some(i.0) != held && i.1 != Part::Flash);
        v.set_if_neq(if hidden || off { Visibility::Hidden } else { Visibility::Inherited });
    }
    let holding = held.and_then(|h| files.model.items.iter().find(|i| i.name == h)).filter(|_| !away);
    let mut under = None;
    for (side, hand) in hands.into_iter().enumerate() {
        let left = side == 1;
        let Some(hand) = hand.or(under.map(|_| [0.0; 8]).filter(|_| left)) else { continue };
        let mut r = Reach::of(hand);
        let sway = rig.sway.at * Vec2::new(if left { -1.0 } else { 1.0 }, 1.0);
        r.at += Vec3::new(sway.x, sway.y + rig.dip.at.y, 0.0);
        r.turn = Quat::from_rotation_x(rig.dip.at.y * 4.0 + sway.y * 3.0) * Quat::from_rotation_y(-sway.x * 4.0) * r.turn;
        if !left {
            if let Some(hold) = holding.and_then(|i| i.hold[0]) {
                r.curl = hold;
            }
            // Sights stay before the eye: only the throw back is left while aiming.
            let k = rig.kick.at * (1.0 - 0.55 * aim);
            r.at += Vec3::new(0.0, k.x * 0.35, k.y);
            r.turn = Quat::from_rotation_x(k.x * 2.2 * (1.0 - 0.8 * aim)) * r.turn;
        } else if let Some(g) = under {
            r = r.toward(&g, on_it.clamp(0.0, 1.0));
        }
        if let Some(t) = rig.ledge.filter(|_| rig.hold > 1e-3) {
            let l = on_ledge(&t, &root, left, wide);
            // Behind the eye there is no hand to see.
            let k = smooth(rig.hold) * smooth((-l.at.z - 0.08) / 0.12);
            r = r.toward(&l, k);
        }
        let flip = Affine3A::from_scale(Vec3::new(if left { -1.0 } else { 1.0 }, 1.0, 1.0));
        let bones = solve(&files.model, &r);
        for (&e, b) in rig.joints[side].iter().zip(&bones) {
            if let Ok(mut g) = joints.get_mut(e) {
                *g = GlobalTransform::from(root.compute_affine() * flip * *b * flip);
            }
        }
        if !left && let Some(b) = files.model.bone("hand") {
            for (mut t, held) in &mut items {
                let place = files.model.items.iter().find(|i| i.name == held.0).map_or(Affine3A::IDENTITY, |i| i.place);
                *t = Transform::from_matrix(Mat4::from(root.compute_affine() * bones[b] * place * play.moved(held.1)));
                // Never hidden but shrunk to nothing: a browser would stop at the first shot to
                // prepare its material.
                if held.1 == Part::Flash && (away || rig.held != Some(held.0) || !rig.gun.flashes()) {
                    t.scale = Vec3::ZERO;
                }
            }
            under = holding.and_then(|i| {
                let below = left_on(i, BELOW, &Affine3A::IDENTITY, &bones[b], r.turn)?;
                let beside = left_on(i, MAGAZINE, &play.moved(Part::Magazine), &bones[b], r.turn)?;
                Some(below.toward(&beside, play.grab))
            });
        }
    }
}
