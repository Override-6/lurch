//! The Flatline and the Peacekeeper: aiming, firing, reloading and recoil, from the weapon
//! scripts in the install (`platform/scripts/weapons`). Ours, not recovered from the oracle:
//! the script values are the game's, how they combine is a reconstruction.
//!
//! Recoil per shot: the pattern's bullet (`viewkick_patterns.txt`) times `viewkick_*_base`,
//! plus a random part within the bullet's range times `viewkick_*_random`, scaled from
//! `viewkick_scale_min` to `_max` between `viewkick_scale_*_valueLerpStart` and `End` shots.
//! The `hardScale` share moves the aim for good; the `softScale` share kicks the camera,
//! which the weapon's spring (`springs.txt`: x'' = -k x - d x') pulls back.
//!
//! Not modelled: damage and targets, attachments, the hot spring, sounds, the shot's
//! effects beyond a mark where it lands.

use std::collections::HashMap;
use std::path::Path;

use bevy::prelude::*;
use lurch::anim::Activity;
use lurch::sim::math::angle_vectors;
use lurch::sim::{HullQuery, Tracer};

use crate::cmd::CmdBuilder;
use crate::convert::{pos, INCH};
use crate::sim::{Map, Pose, Sim};
use crate::viewmodel::GunRequests;
use crate::{Config, Frame};

/// `+zoom` (Source's IN_ZOOM): aim down the sights while held.
pub const IN_ZOOM: u32 = 0x8_0000;
/// `+reload` (Source's IN_RELOAD).
pub const IN_RELOAD: u32 = 0x2000;
const IN_ATTACK: u32 = lurch::sim::buttons::IN_ATTACK;
const MASK_SHOT: u32 = 0x4600_400b;
const MAX_MARKS: usize = 300;
const BULLET_LIFE: f32 = 3.0;

pub struct GunPlugin;

impl Plugin for GunPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Gun>()
            .add_systems(Startup, spawn_ammo_text)
            .add_systems(Update, think.in_set(Frame::Run).after(crate::sim::run_cmds))
            .add_systems(Update, (kick_view, ammo_text).in_set(Frame::Pose).after(crate::sim::pose_system));
    }
}

#[derive(Clone, Copy, Default)]
struct Spring {
    k: f32,
    d: f32,
}

#[derive(Clone, Default)]
struct Spec {
    auto: bool,
    interval: f32,
    clip: u32,
    reload: f32,
    reload_empty: f32,
    rechamber: f32,
    zoom_fov: f32,
    deploy: f32,
    zoom_in: f32,
    zoom_out: f32,
    ads_speed: f32,
    move_speed: f32,
    speed: f32,
    gravity: f32,
    pattern: Vec<[f32; 4]>,
    pellets: Vec<[f32; 2]>,
    blast_scale: f32,
    blast_zero: f32,
    base: [f32; 2],
    random: [f32; 2],
    yaw_exclude: f32,
    hard: [f32; 2],
    soft: [f32; 2],
    scale_hip: [f32; 3],
    scale_ads: [f32; 3],
    lerp: [f32; 2],
    spring_hip: [Spring; 2],
    spring_ads: [Spring; 2],
    spread_hip: f32,
    spread_run: f32,
    spread_air: f32,
    spread_crouch: f32,
    spread_ads: f32,
}

struct Bullet {
    at: [f32; 3],
    vel: [f32; 3],
    age: f32,
}

#[derive(Resource, Default)]
pub struct Gun {
    specs: HashMap<&'static str, Option<Spec>>,
    ammo: HashMap<&'static str, u32>,
    held: Option<&'static str>,
    next_shot: f32,
    reload_end: Option<f32>,
    ads: bool,
    ads_frac: f32,
    shots: u32,
    last_buttons: u32,
    punch: [f32; 2],
    punch_vel: [f32; 2],
    rng: u64,
    bullets: Vec<Bullet>,
    marks: Vec<Entity>,
    mark_mesh: Option<(Handle<Mesh>, Handle<StandardMaterial>)>,
    last_now: f32,
    spread: f32,
    fired_at: f32,
    /// The view's horizontal FOV before the aim's zoom, as `kick_view` last saw it.
    hip_fov: f32,
}

impl Gun {
    /// A gun is in the hands: fire, aim and reload belong to it, not to a punch.
    pub fn holding(&self) -> bool {
        self.held.is_some_and(|w| self.specs.get(w).is_some_and(Option::is_some))
    }

    /// What the crosshair shows: the spread now, how far in the aim is, whether a shot went
    /// off within the last tenth of a second, and whether a reload runs.
    pub fn crosshair(&self, now: f32) -> Option<(f32, f32, bool, bool)> {
        self.holding().then(|| (self.spread, self.ads_frac, now - self.fired_at < 0.1, self.reload_end.is_some()))
    }

    /// For the third-person body: when the last shot went off, when the reload under way
    /// ends, and whether the aim is up.
    pub fn body_state(&self) -> (f32, Option<f32>, bool) {
        (self.fired_at, self.reload_end.filter(|_| self.holding()), self.holding() && self.ads)
    }

    /// Aiming or firing: no sprint.
    pub fn stops_sprint(&self, buttons: u32) -> bool {
        self.holding() && (self.ads || buttons & IN_ATTACK != 0)
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
    }
}

fn num(s: &HashMap<String, String>, k: &str, d: f32) -> f32 {
    s.get(k).and_then(|v| v.trim().parse().ok()).unwrap_or(d)
}

/// A `"name" { "key" "value" ... }` block of a script file, as key-value pairs.
fn block(text: &str, name: &str) -> Vec<(String, String)> {
    let want = |l: &str| l.trim().trim_matches('"') == name;
    let mut lines = text.lines().skip_while(|l| !want(l)).skip(1);
    let mut out = Vec::new();
    let mut depth = 0;
    for l in lines.by_ref() {
        let l = l.split("//").next().unwrap_or("").trim();
        if l.starts_with('{') {
            depth += 1;
            continue;
        }
        if l.starts_with('}') {
            break;
        }
        if depth == 1 {
            let words: Vec<&str> = l.split('"').map(str::trim).filter(|w| !w.is_empty()).collect();
            if let [k, v] = words.as_slice() {
                out.push((k.to_string(), v.to_string()));
            }
        }
    }
    out
}

fn bullets(text: &str, name: &str) -> Vec<[f32; 4]> {
    let mut rows: Vec<(usize, [f32; 4])> = block(text, name)
        .into_iter()
        .filter_map(|(k, v)| {
            let i = k.strip_prefix("bullet_")?.parse().ok()?;
            let f: Vec<f32> = v.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            Some((i, [*f.first()?, *f.get(1)?, f.get(2).copied().unwrap_or(0.0), f.get(3).copied().unwrap_or(0.0)]))
        })
        .collect();
    rows.sort_by_key(|r| r.0);
    rows.into_iter().map(|r| r.1).collect()
}

fn springs(text: &str, name: &str) -> ([Spring; 2], [Spring; 2]) {
    let kv: HashMap<String, String> = block(text, name).into_iter().collect();
    let s = |p: &str, a: &str| Spring { k: num(&kv, &format!("{p}_{a}_springConstant"), 60.0), d: num(&kv, &format!("{p}_{a}_damping"), 15.0) };
    ([s("hipfire", "pitch"), s("hipfire", "yaw")], [s("ADS", "pitch"), s("ADS", "yaw")])
}

fn load_spec(install: &Path, weapon: &str) -> Option<Spec> {
    let s = lurch::assets::script::weapon(install, weapon).ok()?;
    if !s.contains_key("fire_mode") || num(&s, "ammo_clip_size", 0.0) < 1.0 || s.get("weapon_class").is_some_and(|c| c.contains("melee")) || weapon.contains("melee") {
        return None;
    }
    let dir = install.join("platform/scripts/weapons");
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap_or_default();
    let pattern = s.get("viewkick_pattern").map(|p| bullets(&read("viewkick_patterns.txt"), p)).unwrap_or_default();
    let pellets = s.get("blast_pattern").map(|p| bullets(&read("blast_patterns.txt"), p).into_iter().map(|b| [b[0], b[1]]).collect()).unwrap_or_default();
    let (spring_hip, spring_ads) = springs(&read("springs.txt"), s.get("viewkick_spring").map_or("", String::as_str));
    let rate = num(&s, "fire_rate", 10.0).max(0.1);
    let spec = Spec {
        auto: s.get("fire_mode").is_some_and(|m| m.contains("auto")),
        interval: 1.0 / rate,
        clip: num(&s, "ammo_clip_size", 20.0) as u32,
        reload: num(&s, "reload_time", 2.0),
        reload_empty: num(&s, "reloadempty_time", 2.5),
        rechamber: num(&s, "rechamber_time", 0.0),
        zoom_fov: num(&s, "zoom_fov", 70.0),
        deploy: num(&s, "deploy_time", 0.5),
        zoom_in: num(&s, "zoom_time_in", 0.25).max(0.01),
        zoom_out: num(&s, "zoom_time_out", 0.2).max(0.01),
        ads_speed: num(&s, "ads_move_speed_scale", 0.5),
        move_speed: num(&s, "move_speed_modifier", 1.0),
        speed: num(&s, "projectile_launch_speed", 20000.0),
        gravity: num(&s, "projectile_gravity_scale", 1.0) * (s.get("bolt_gravity_enabled").is_some_and(|v| v.trim() == "1") as u8 as f32),
        pattern,
        pellets,
        blast_scale: num(&s, "blast_pattern_default_scale", 1.0),
        blast_zero: num(&s, "blast_pattern_zero_distance", 512.0),
        base: [num(&s, "viewkick_pitch_base", 0.0), num(&s, "viewkick_yaw_base", 0.0)],
        random: [num(&s, "viewkick_pitch_random", 0.0), num(&s, "viewkick_yaw_random", 0.0)],
        yaw_exclude: num(&s, "viewkick_yaw_random_innerexclude", 0.0),
        hard: [num(&s, "viewkick_pitch_hardScale", 1.0), num(&s, "viewkick_yaw_hardScale", 1.0)],
        soft: [num(&s, "viewkick_pitch_softScale", 0.0), num(&s, "viewkick_yaw_softScale", 0.0)],
        scale_hip: [num(&s, "viewkick_scale_firstshot_hipfire", 1.0), num(&s, "viewkick_scale_min_hipfire", 1.0), num(&s, "viewkick_scale_max_hipfire", 1.0)],
        scale_ads: [num(&s, "viewkick_scale_firstshot_ads", 1.0), num(&s, "viewkick_scale_min_ads", 1.0), num(&s, "viewkick_scale_max_ads", 1.0)],
        lerp: [num(&s, "viewkick_scale_pitch_valueLerpStart", 0.0), num(&s, "viewkick_scale_pitch_valueLerpEnd", 1.0)],
        spring_hip,
        spring_ads,
        spread_hip: num(&s, "spread_stand_hip", 0.0),
        spread_run: num(&s, "spread_stand_hip_run", 0.0),
        spread_air: num(&s, "spread_air_hip", 0.0),
        spread_crouch: num(&s, "spread_crouch_hip", 0.0),
        spread_ads: num(&s, "spread_stand_ads", 0.0),
    };
    info!(
        "{weapon}: clip {} rate {:.1}/s reload {}/{} s zoom {} pattern {} bullets, {} pellets",
        spec.clip,
        rate,
        spec.reload,
        spec.reload_empty,
        spec.zoom_fov,
        spec.pattern.len(),
        spec.pellets.len()
    );
    Some(spec)
}

fn rotate(fwd: [f32; 3], right: [f32; 3], up: [f32; 3], yaw_deg: f32, pitch_deg: f32) -> [f32; 3] {
    let (x, y) = (yaw_deg.to_radians().tan(), pitch_deg.to_radians().tan());
    let d = [fwd[0] + right[0] * x + up[0] * y, fwd[1] + right[1] * x + up[1] * y, fwd[2] + right[2] * x + up[2] * y];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    [d[0] / l, d[1] / l, d[2] / l]
}

#[allow(clippy::too_many_arguments)] // Bevy's system parameters
fn think(
    cfg: Res<Config>,
    mut b: ResMut<CmdBuilder>,
    mut sim: ResMut<Sim>,
    mut map: ResMut<Map>,
    mut gun: ResMut<Gun>,
    mut req: Option<ResMut<GunRequests>>,
    pose: Res<Pose>,
    mut commands: Commands,
    mut assets: (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
) {
    let gun = &mut *gun;
    if gun.rng == 0 {
        gun.rng = 0x9e37_79b9_7f4a_7c15;
    }
    let now = sim.view_now;
    let dt = (now - gun.last_now).clamp(0.0, 0.1);
    gun.last_now = now;
    if gun.specs.is_empty()
        && let Some(install) = cfg.r5r.as_deref()
    {
        for (_, a) in &cfg.binds.0 {
            if let crate::binds::Action::Slot(name) = a
                && let Some(h) = lurch::assets::HEIRLOOMS.iter().find(|h| h.name == *name)
            {
                gun.specs.entry(h.weapon).or_insert_with(|| load_spec(install, h.weapon));
            }
        }
    }
    let held = cfg.heirloom.map(|h| h.weapon);
    if held != gun.held {
        gun.held = held;
        gun.reload_end = None;
        gun.ads = false;
        gun.shots = 0;
        gun.next_shot = now + held.and_then(|w| gun.specs.get(w)).and_then(Option::as_ref).map_or(0.0, |s| s.deploy);
        if let Some(r) = req.as_deref_mut() {
            r.ads = Some(false);
        }
    }
    let spec = match (held, cfg.r5r.as_deref()) {
        (Some(w), Some(install)) => gun.specs.entry(w).or_insert_with(|| load_spec(install, w)).clone(),
        _ => None,
    };
    let hspeed = sim.pilot.velocity[0].hypot(sim.pilot.velocity[1]);
    let player = &mut sim.pilot.player;
    let Some(spec) = spec else {
        player.speed_scale = 1.15;
        b.look.sens = cfg.sens;
        gun.ads_frac = 0.0;
        step_spring(gun, dt, None);
        return;
    };
    let w = held.unwrap_or_default();
    let buttons = b.last.buttons;
    let pressed = buttons & !gun.last_buttons;
    gun.last_buttons = buttons;
    let ammo = *gun.ammo.entry(w).or_insert(spec.clip);

    if gun.reload_end.is_some_and(|end| now >= end) {
        gun.reload_end = None;
        gun.ammo.insert(w, spec.clip);
    }
    let reloading = gun.reload_end.is_some();
    let wants_reload = (pressed & IN_RELOAD != 0 && ammo < spec.clip) || (ammo == 0 && buttons & IN_ATTACK != 0);
    if wants_reload && !reloading && now >= gun.next_shot.min(now) {
        let empty = ammo == 0;
        gun.reload_end = Some(now + if empty { spec.reload_empty } else { spec.reload });
        gun.shots = 0;
        if let Some(r) = req.as_deref_mut() {
            r.moves.push(if empty { Activity::VM_RELOADEMPTY } else { Activity::VM_RELOAD });
        }
    }
    let reloading = gun.reload_end.is_some();

    let ads = buttons & IN_ZOOM != 0 && !reloading;
    if ads != gun.ads {
        gun.ads = ads;
        if let Some(r) = req.as_deref_mut() {
            r.ads = Some(ads);
        }
    }
    let rate = if ads { 1.0 / spec.zoom_in } else { -1.0 / spec.zoom_out };
    gun.ads_frac = (gun.ads_frac + rate * dt).clamp(0.0, 1.0);
    let half = |hfov: f32| (hfov.to_radians() * 0.5).tan();
    let zoom = half(spec.zoom_fov * cfg.fov_scale) / half(gun.hip_fov.max(1.0));
    b.look.sens = cfg.sens * if gun.ads { cfg.zoom_sens * zoom } else { 1.0 };
    player.speed_scale = spec.move_speed * (1.0 + (spec.ads_speed - 1.0) * gun.ads_frac);

    let hip = if player.ground.is_none() {
        spec.spread_air
    } else if player.sprinting || hspeed > 50.0 {
        spec.spread_run
    } else if player.duck_state != 0 {
        spec.spread_crouch
    } else {
        spec.spread_hip
    };
    gun.spread = hip + (spec.spread_ads - hip) * gun.ads_frac;
    let trigger = if spec.auto { buttons & IN_ATTACK != 0 } else { pressed & IN_ATTACK != 0 };
    if buttons & IN_ATTACK == 0 && now >= gun.next_shot {
        gun.shots = 0;
    }
    let ammo = gun.ammo[w];
    if trigger && !reloading && ammo > 0 && now >= gun.next_shot {
        gun.ammo.insert(w, ammo - 1);
        gun.next_shot = now + spec.interval + spec.rechamber;
        let eye = pose.0;
        let (fwd, right, up) = angle_vectors(eye.angles);
        gun.fired_at = now;
        let spread = gun.spread;
        let pellets: Vec<[f32; 2]> = if spec.pellets.is_empty() {
            let (r, a) = (gun.rand().abs().sqrt() * spread * 0.5, gun.rand() * std::f32::consts::PI);
            vec![[r * a.cos(), r * a.sin()]]
        } else {
            let k = spec.blast_scale / spec.blast_zero;
            spec.pellets.iter().map(|p| [(p[0] * k).atan().to_degrees(), (p[1] * k).atan().to_degrees()]).collect()
        };
        for p in pellets {
            let d = rotate(fwd, right, up, p[0], p[1]);
            gun.bullets.push(Bullet { at: eye.origin, vel: [d[0] * spec.speed, d[1] * spec.speed, d[2] * spec.speed], age: 0.0 });
        }
        let i = gun.shots as usize;
        gun.shots += 1;
        let bullet = if spec.pattern.is_empty() { [0.0, 1.0, 0.0, 1.0] } else { spec.pattern[i.min(spec.pattern.len() - 1)] };
        let scale = if gun.ads_frac > 0.5 { spec.scale_ads } else { spec.scale_hip };
        let f = ((i as f32 - spec.lerp[0]) / (spec.lerp[1] - spec.lerp[0]).max(1.0)).clamp(0.0, 1.0);
        let s = if i == 0 { scale[0] } else { scale[1] + (scale[2] - scale[1]) * f };
        let (yaw_pat, pitch_pat) = if spec.pattern.is_empty() { (1.0, 1.0) } else { (bullet[0], bullet[1]) };
        let mut ry = gun.rand();
        if ry.abs() < spec.yaw_exclude {
            ry = spec.yaw_exclude.copysign(ry);
        }
        let rp = gun.rand();
        let pitch = (pitch_pat * spec.base[0] + rp * bullet[3] * spec.random[0].abs()) * s;
        let yaw = (yaw_pat * spec.base[1] + ry * bullet[2] * spec.random[1].abs()) * s;
        b.look.pitch = (b.look.pitch + pitch * spec.hard[0]).clamp(-89.0, 89.0);
        b.look.yaw = lurch_trainer::wrap(b.look.yaw - yaw * spec.hard[1]);
        gun.punch[0] += pitch * spec.soft[0];
        gun.punch[1] -= yaw * spec.soft[1];
        if let Some(r) = req.as_deref_mut() {
            r.moves.push(Activity::VM_PRIMARYATTACK);
            if spec.rechamber > 0.0 && ammo > 1 {
                r.delayed.push((now + spec.interval, Activity::VM_RECHAMBER));
            }
        }
    }
    let springs = if gun.ads_frac > 0.5 { spec.spring_ads } else { spec.spring_hip };
    step_spring(gun, dt, Some(springs));
    fly_bullets(gun, &mut map, dt, &spec, &mut commands, &mut assets);
}

fn step_spring(gun: &mut Gun, dt: f32, springs: Option<[Spring; 2]>) {
    let springs = springs.unwrap_or([Spring { k: 80.0, d: 20.0 }; 2]);
    let n = (dt / 0.002).ceil().max(1.0) as usize;
    let h = dt / n as f32;
    for _ in 0..n {
        for (a, sp) in springs.iter().enumerate() {
            let acc = -sp.k * gun.punch[a] - sp.d * gun.punch_vel[a];
            gun.punch_vel[a] += acc * h;
            gun.punch[a] += gun.punch_vel[a] * h;
        }
    }
}

fn fly_bullets(gun: &mut Gun, map: &mut Map, dt: f32, spec: &Spec, commands: &mut Commands, assets: &mut (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>)) {
    let g = 750.0 * spec.gravity;
    let mut hits = Vec::new();
    gun.bullets.retain_mut(|bl| {
        let end = [bl.at[0] + bl.vel[0] * dt, bl.at[1] + bl.vel[1] * dt, bl.at[2] + bl.vel[2] * dt - 0.5 * g * dt * dt];
        let t = map.0.hull(&HullQuery { start: bl.at, end, mins: [0.0; 3], maxs: [0.0; 3], mask: MASK_SHOT });
        bl.vel[2] -= g * dt;
        bl.age += dt;
        if t.fraction < 1.0 && !t.startsolid {
            hits.push((t.endpos, t.normal));
            return false;
        }
        bl.at = end;
        bl.age < BULLET_LIFE
    });
    if hits.is_empty() {
        return;
    }
    let (mesh, mat) = gun
        .mark_mesh
        .get_or_insert_with(|| {
            let m = assets.0.add(Sphere::new(1.2 * INCH));
            let s = assets.1.add(StandardMaterial { base_color: Color::srgb(0.05, 0.05, 0.05), emissive: LinearRgba::rgb(2.0, 0.6, 0.1), unlit: true, ..default() });
            (m, s)
        })
        .clone();
    for (p, n) in hits {
        let at = [p[0] + n[0] * 0.3, p[1] + n[1] * 0.3, p[2] + n[2] * 0.3];
        let e = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), Transform::from_translation(pos(at)))).id();
        gun.marks.push(e);
        if gun.marks.len() > MAX_MARKS {
            let old = gun.marks.remove(0);
            commands.entity(old).despawn();
        }
    }
}

/// The camera's share of the kick and the aim's zoom, over the pose the sim gave.
fn kick_view(cfg: Res<Config>, mut gun: ResMut<Gun>, mut pose: ResMut<Pose>) {
    gun.hip_fov = pose.0.fov;
    pose.0.angles[0] += gun.punch[0];
    pose.0.angles[1] += gun.punch[1];
    if let Some(spec) = gun.held.and_then(|w| gun.specs.get(w)).and_then(Option::as_ref) {
        let ads_fov = spec.zoom_fov * cfg.fov_scale;
        let f = gun.ads_frac * gun.ads_frac * (3.0 - 2.0 * gun.ads_frac);
        pose.0.fov += (ads_fov - pose.0.fov) * f;
    }
}

#[derive(Component)]
struct AmmoText;

fn spawn_ammo_text(mut commands: Commands) {
    commands.spawn((AmmoText, Text::new(""), TextFont::from_font_size(28.0), Node { position_type: PositionType::Absolute, bottom: px(24), right: px(32), ..default() }));
}

fn ammo_text(gun: Res<Gun>, mut q: Query<&mut Text, With<AmmoText>>) {
    let line = match gun.held.filter(|_| gun.holding()) {
        Some(w) => {
            let clip = gun.specs.get(w).and_then(Option::as_ref).map_or(0, |s| s.clip);
            let ammo = gun.ammo.get(w).copied().unwrap_or(clip);
            if gun.reload_end.is_some() { format!("RELOADING  {ammo} / {clip}") } else { format!("{ammo} / {clip}") }
        }
        None => String::new(),
    };
    for mut t in &mut q {
        if t.0 != line {
            t.0 = line.clone();
        }
    }
}
