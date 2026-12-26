//! Third person: the legend's body model (`bodyModel` in its player settings) read from the
//! install, animated by `lurch::anim::body` with the model's own sequences, the held weapon's
//! world model in its hand, and a key that puts the camera behind the player.
//!
//! The main sequence fades from the one it left by the game's own transitioner
//! (`lurch::anim::transition`), without the restart parity, so a sequence that restarts
//! itself snaps.
//!
//! Ours, for watching the movement: the camera's place; the held weapon's class and `ads` as
//! sequence modifiers; firing, reloading and punching played as a layer over the movement;
//! the zipline and the wall climb played in place of the movement, since
//! `lurch::anim::body` does not port them. Not modelled: the game's own choice of those
//! sequences, their blends, and the weapon's own animation on the body.

use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::prelude::*;
use lurch::anim::body::{Body, BodySettings, Frame as BodyFrame};
use lurch::anim::bones::{self, BoneList, Mat, Pose as BonePose};
use lurch::anim::model::ModelAnims;
use lurch::anim::transition::Transitioner;
use lurch::anim::{Activity, AnimSet, PlayerEvent, PoseParam, Playback, Sequence};
use lurch::assets::model::{Attachment, Bone, Model};
use lurch::assets::settings::Settings;
use lurch::assets::Install;
use lurch::sim::cue::Cue;
use lurch::sim::math::angle_vectors;
use lurch::sim::pilot::Pilot;
use lurch::sim::{HullQuery, Tracer};

use crate::data::Data;
use crate::sim::{FrameCues, Map, Pose as EyePose, Sim};
use crate::viewmodel::{commit, prepare_meshes, skin_meshes, Joint, PreparedMesh, Skinned, ViewmodelMaterial, ViewmodelMesh};
use crate::{Config, Frame};

/// How far behind the eye the camera sits, and how far above it.
const BACK: f32 = 110.0;
/// Watching a recorded run, from further off.
const WATCH_BACK: f32 = 210.0;
const UP: f32 = 12.0;
const MASK_SOLID: u32 = 0x1;
/// The zipline's mount plays this long at most before the ride.
const ZIPLINE_MOUNT: f32 = 0.6;

pub struct ThirdPersonPlugin;

impl Plugin for ThirdPersonPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ThirdPerson>().init_resource::<FreeCamera>().add_systems(
            Update,
            (toggle, start_loading, finish_loading, animate.after(crate::viewmodel::Animate), place_camera.after(crate::viewmodel::Animate).before(crate::view::sync_camera)).in_set(Frame::View),
        );
    }
}

/// The camera behind the player, and the body drawn.
#[derive(Resource, Default)]
pub struct ThirdPerson(pub bool);

/// The camera stays where it was put, not behind the player.
#[derive(Resource, Default)]
pub struct FreeCamera(pub bool);

/// A second pilot drawn beside the player's body, and how much time a recording being played
/// back moved on this frame.
#[derive(Resource, Default)]
pub struct GhostRun {
    pub pilot: Option<Pilot>,
    pub now: f32,
    pub frametime: f32,
    pub playback: Option<f32>,
}

/// A model as loaded on the reading thread: its meshes, bones and sequences, and its
/// meshes and textures made ready to hand over.
struct Part {
    meshes: Vec<lurch::assets::model::Mesh>,
    bones: Vec<Bone>,
    anims: ModelAnims,
    defaults: BonePose,
    attachments: Vec<Attachment>,
    prepared: Mutex<Option<Vec<PreparedMesh>>>,
}

/// A weapon's world model, and for each of its bones the body's bone of the same name it
/// follows, as the engine's bone merge places a weapon in the hand.
struct Held {
    class: &'static str,
    merge: Vec<Option<usize>>,
    /// A first-person blade: all its bones held at the body's `KNIFE` attachment.
    knife: bool,
    part: Part,
}

struct BodyData {
    body: Part,
    settings: BodySettings,
    weapons: Vec<Held>,
}

#[derive(Resource)]
struct BodyLoading(Mutex<Receiver<Result<BodyData, String>>>);

/// A drawn model: its joints and which weapon class it is, for a weapon.
struct Drawn {
    skinned: Skinned,
    class: Option<&'static str>,
}

/// The player's body, and the one of the recorded run raced against (`GhostRun`).
#[derive(Resource)]
pub(crate) struct Bodies {
    player: BodyModel,
    ghost: BodyModel,
}

struct BodyModel {
    data: Arc<BodyData>,
    body_drawn: Drawn,
    weapons_drawn: Vec<Drawn>,
    body: Body,
    /// Played in place of the movement's sequence.
    over: Option<(Activity, Playback)>,
    /// Played over the movement.
    gesture: Option<Playback>,
    last_shot: f32,
    last_reload: Option<f32>,
    last_held: Option<&'static str>,
    last_now: f32,
    /// The sequences the main one left, fading out over it as the game's client fades them.
    transitions: Transitioner,
}

/// A joint of the body or its weapon, which the arms' rebuild leaves alone.
#[derive(Component)]
pub(crate) struct BodyJoint;

/// The mesh entities of a drawn model: whose, and `None` for the body, the weapon's class
/// otherwise.
#[derive(Component)]
struct ModelMesh {
    ghost: bool,
    class: Option<&'static str>,
}

/// What a body is animated from this frame.
struct BodyInput<'a> {
    pilot: &'a Pilot,
    settings: &'a lurch::sim::Settings,
    now: f32,
    frametime: f32,
    cues: Vec<&'a Cue>,
    held: Option<&'static str>,
    shot: f32,
    reload_end: Option<f32>,
    ads: bool,
    melee: bool,
    shown: bool,
}

fn toggle(keys: Res<ButtonInput<KeyCode>>, paused: Res<crate::Paused>, mut tp: ResMut<ThirdPerson>) {
    if !paused.0 && keys.just_pressed(KeyCode::KeyV) {
        tp.0 = !tp.0;
        info!("third person {}", if tp.0 { "on" } else { "off" });
    }
}

fn body_settings(legend: &Settings) -> BodySettings {
    let f = |k: &str, d: f32| legend.float(k).unwrap_or(d);
    BodySettings {
        quad_move_anims: legend.bool("quadMoveAnims").unwrap_or(false),
        sprint_orients_to_move: legend.bool("sprintAnimOrientToMoveDir").unwrap_or(false),
        force_aim_yaw_to_eye: legend.bool("forceAimYawToEye").unwrap_or(false),
        aim_angles: [f("aimAngleBackwardEnd", -120.0), f("aimAngleForwardStart", -60.0), f("aimAngleForwardEnd", 60.0), f("aimAngleBackwardStart", 120.0)],
        class_modifier: legend.str("classActivityModifier").unwrap_or("").to_string(),
    }
}

fn part(pak: &lurch::assets::rpak::Pak, common: &lurch::assets::rpak::Pak, install: &std::path::Path, mut model: Model) -> Part {
    let textures = lurch::assets::mesh_textures(pak, common, install, &model);
    let constants = lurch::assets::mesh_constants(pak, &model);
    let bones = model.studio.bones();
    let mut defaults = BonePose::new(bones.len());
    for (i, b) in bones.iter().enumerate() {
        (defaults.pos[i], defaults.q[i], defaults.scale[i], defaults.rot[i]) = (b.pos, b.quat, b.scale, b.rot);
    }
    let anims = ModelAnims::new(&model);
    let attachments = model.studio.attachments();
    let prepared = prepare_meshes(&model.meshes, &textures, &constants);
    let meshes = std::mem::take(&mut model.meshes);
    Part { meshes, bones, anims, defaults, attachments, prepared: Mutex::new(Some(prepared)) }
}

/// Keeps the meshes of the bodygroups the weapon script picks, and the first of the others.
fn pick_bodygroups(model: &mut Model, script: &std::collections::HashMap<String, String>) {
    let parts = model.studio.bodyparts();
    let chosen: std::collections::HashMap<String, usize> = (1..=16)
        .filter_map(|n| Some((script.get(&format!("bodygroup{n}_name"))?.to_string(), script.get(&format!("bodygroup{n}_set"))?.parse().ok()?)))
        .collect();
    model.meshes.retain(|m| m.model == parts.get(m.part).and_then(|n| chosen.get(n)).copied().unwrap_or(0));
}

/// The world model of a weapon the binds switch to; an heirloom melee weapon, whose world
/// model is the empty hands, holds its first-person model, whose bones share the body's names.
fn load_weapon(inst: &Install, install: &std::path::Path, common: &lurch::assets::rpak::Pak, h: &'static lurch::assets::Heirloom) -> Result<Held, String> {
    let script = lurch::assets::script::weapon(install, h.weapon).map_err(|e| e.to_string())?;
    let world = script.get("playermodel").cloned().unwrap_or_default();
    if !world.is_empty() && !world.contains("empty_handed") {
        let mut model = lurch::assets::model::load(common, install, &world).map_err(|e| format!("{world}: {e}"))?;
        pick_bodygroups(&mut model, &script);
        return Ok(Held { class: h.weapon, merge: Vec::new(), knife: false, part: part(common, common, install, model) });
    }
    let other = (h.pak != "common.rpak").then(|| inst.pak(h.pak)).transpose().map_err(|e| e.to_string())?;
    let pak = other.as_ref().unwrap_or(common);
    let mut model = lurch::assets::model::load(pak, install, h.viewmodel).map_err(|e| format!("{}: {e}", h.viewmodel))?;
    pick_bodygroups(&mut model, &script);
    Ok(Held { class: h.weapon, merge: Vec::new(), knife: true, part: part(pak, common, install, model) })
}

fn load_body(install: &std::path::Path, legend: &Settings, slots: Vec<&'static lurch::assets::Heirloom>) -> Result<BodyData, String> {
    let name = legend.str("bodyModel").ok_or("the legend has no bodyModel")?.to_string();
    let inst = Install::open(install).map_err(|e| e.to_string())?;
    let common = inst.pak("common.rpak").map_err(|e| e.to_string())?;
    let mut model = lurch::assets::model::load(&common, install, &name).map_err(|e| format!("{name}: {e}"))?;
    model.meshes.retain(|m| m.model == 0);
    let body = part(&common, &common, install, model);
    info!("body {name}: {} meshes, {} bones, {} sequences", body.meshes.len(), body.bones.len(), body.anims.seqs.len());
    let mut weapons = Vec::new();
    for h in slots {
        match load_weapon(&inst, install, &common, h) {
            Ok(mut w) => {
                w.merge = w.part.bones.iter().map(|b| body.bones.iter().position(|o| o.name.eq_ignore_ascii_case(&b.name))).collect();
                weapons.push(w);
            }
            Err(e) => warn!("{}'s world model: {e}", h.name),
        }
    }
    Ok(BodyData { body, settings: body_settings(legend), weapons })
}

fn start_loading(mut commands: Commands, cfg: Res<Config>, data: Option<Res<Data>>, mut started: Local<bool>) {
    let (Some(data), Some(install)) = (data, cfg.r5r.clone()) else { return };
    if *started {
        return;
    }
    *started = true;
    let legend = data.0.legend.clone();
    let mut slots: Vec<&'static lurch::assets::Heirloom> = Vec::new();
    for (_, a) in &cfg.binds.0 {
        if let crate::binds::Action::Slot(name) = a
            && let Some(h) = lurch::assets::HEIRLOOMS.iter().find(|h| h.name == *name)
            && !slots.iter().any(|s| s.name == h.name)
        {
            slots.push(h);
        }
    }
    if let Some(h) = cfg.heirloom.filter(|h| !slots.iter().any(|s| s.name == h.name)) {
        slots.push(h);
    }
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = tx.send(load_body(&install, &legend, slots));
    });
    commands.insert_resource(BodyLoading(Mutex::new(rx)));
}

#[allow(clippy::too_many_arguments)] // Bevy's system parameters
fn spawn_part(
    commands: &mut Commands,
    p: &Part,
    tag: Option<&'static str>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ViewmodelMaterial>,
    images: &mut Assets<Image>,
    bindposes: &mut Assets<SkinnedMeshInverseBindposes>,
) -> [Drawn; 2] {
    let prepared = p.prepared.lock().unwrap().take().unwrap_or_default();
    let built = commit(prepared, meshes, materials, images, &mut Vec::new());
    [false, true].map(|ghost| {
        let joints: Vec<Entity> = (0..p.bones.len()).map(|_| commands.spawn((Joint, BodyJoint, GlobalTransform::IDENTITY)).id()).collect();
        let skin = SkinnedMesh { inverse_bindposes: bindposes.add(SkinnedMeshInverseBindposes::from(vec![Mat4::IDENTITY; joints.len()])), joints: joints.clone() };
        for b in &built {
            commands.spawn((Mesh3d(b.mesh.clone()), MeshMaterial3d(b.material.clone()), skin.clone(), RenderLayers::layer(0), NoFrustumCulling, ModelMesh { ghost, class: tag }, Visibility::Hidden, Transform::default()));
        }
        Drawn { skinned: Skinned { joints, cpu: Vec::new() }, class: tag }
    })
}

#[allow(clippy::too_many_arguments)] // Bevy's system parameters
fn finish_loading(
    mut commands: Commands,
    loading: Option<Res<BodyLoading>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ViewmodelMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>,
) {
    let Some(loading) = loading else { return };
    let Ok(result) = loading.0.lock().unwrap().try_recv() else { return };
    commands.remove_resource::<BodyLoading>();
    let data = match result {
        Ok(d) => Arc::new(d),
        Err(e) => {
            warn!("the body model: {e}");
            return;
        }
    };
    let [body_drawn, ghost_drawn] = spawn_part(&mut commands, &data.body, None, &mut meshes, &mut materials, &mut images, &mut bindposes);
    let (weapons_drawn, ghost_weapons) = data.weapons.iter().map(|w| spawn_part(&mut commands, &w.part, Some(w.class), &mut meshes, &mut materials, &mut images, &mut bindposes)).map(|[a, b]| (a, b)).unzip();
    let model = |body_drawn: Drawn, weapons_drawn: Vec<Drawn>| {
        let body = Body::new(data.settings.clone());
        BodyModel { data: data.clone(), body_drawn, weapons_drawn, body, over: None, gesture: None, last_shot: 0.0, last_reload: None, last_held: None, last_now: 0.0, transitions: Transitioner::default() }
    };
    commands.insert_resource(Bodies { player: model(body_drawn, weapons_drawn), ghost: model(ghost_drawn, ghost_weapons) });
}

fn play(set: &ModelAnims, act: Activity, mods: &[&str], current: Option<Sequence>) -> Option<Playback> {
    let seq = set.select(act, mods, current)?;
    let mut pb = Playback::default();
    pb.play(Some(seq));
    pb.rate = 1.0;
    Some(pb)
}

/// The player's body, and the raced run's; the arms hidden while the player's body shows.
#[allow(clippy::too_many_arguments)] // Bevy's system parameters
fn animate(
    tp: Res<ThirdPerson>,
    sim: Res<Sim>,
    cues: Res<FrameCues>,
    (data, ghost_of): (Option<Res<Data>>, Option<Res<GhostRun>>),
    gun: Option<Res<crate::gun::Gun>>,
    bodies: Option<ResMut<Bodies>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut joints: Query<&mut GlobalTransform, With<Joint>>,
    mut shown: Query<(&mut Visibility, &ModelMesh), Without<ViewmodelMesh>>,
    mut arms: Query<&mut Visibility, (With<ViewmodelMesh>, Without<ModelMesh>)>,
) {
    let Some(mut bodies) = bodies else { return };
    let bodies = &mut *bodies;
    let held = data.as_ref().map(|d| d.0.weapon_class);
    let (shot, reload_end, ads) = gun.as_ref().map_or((0.0, None, false), |g| g.body_state());
    let player = BodyInput {
        pilot: &sim.pilot,
        settings: &sim.settings,
        now: sim.view_now,
        frametime: ghost_of.as_ref().and_then(|g| g.playback).unwrap_or_else(|| cues.0.iter().map(|s| s.frametime).sum()),
        cues: cues.0.iter().flat_map(|s| &s.cues).collect(),
        held,
        shot,
        reload_end,
        ads,
        melee: cues.0.iter().any(|s| s.melee),
        shown: tp.0,
    };
    let knife = bodies.ghost.data.weapons.iter().find(|w| w.knife).map(|w| w.class);
    let ghost = ghost_of.as_ref().and_then(|g| g.pilot.as_ref().map(|p| (p, g))).map(|(p, g)| BodyInput { pilot: p, settings: &sim.settings, now: g.now, frametime: g.frametime, cues: p.cues.iter().collect(), held: knife, shot: 0.0, reload_end: None, ads: false, melee: false, shown: true });
    for (mut v, m) in &mut shown {
        let of = if m.ghost { ghost.as_ref() } else { Some(&player) };
        let on = of.is_some_and(|b| b.shown && m.class.is_none_or(|c| Some(c) == b.held));
        v.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    }
    if tp.0 {
        for mut v in &mut arms {
            *v = Visibility::Hidden;
        }
    }
    if player.shown {
        drive_body(&mut bodies.player, &player, &mut meshes, &mut joints);
    }
    if let Some(g) = &ghost {
        drive_body(&mut bodies.ghost, g, &mut meshes, &mut joints);
    }
}

/// A body's animation for this frame's commands, its pose, its skin and the held weapon's.
fn drive_body(model: &mut BodyModel, input: &BodyInput, meshes: &mut Assets<Mesh>, joints: &mut Query<&mut GlobalTransform, With<Joint>>) {
    let BodyInput { now, frametime, held, shot, reload_end, ads, .. } = *input;
    let p = &input.pilot.player;
    if now < model.last_now {
        model.body = Body::new(model.data.settings.clone());
        model.transitions = Transitioner::default();
        (model.over, model.gesture, model.last_shot, model.last_reload) = (None, None, shot, reload_end);
    }
    model.last_now = now;
    model.body.extra_modifiers = held.into_iter().map(str::to_string).chain(ads.then(|| "ads".to_string())).collect();
    for cue in &input.cues {
        if let Some(ev) = PlayerEvent::of(cue) {
            model.body.event(ev, now);
        }
    }
    let d = model.data.clone();
    let set = &d.body.anims;
    if frametime > 0.0 {
        let f = BodyFrame { p, s: input.settings, velocity: input.pilot.velocity, eye: p.view_angles, curtime: now, frametime, traversal_type: p.traversal_type.max(0) as u32 };
        model.body.update(&f, set);
    }
    let mods: Vec<&str> = model.body.modifiers.iter().map(String::as_str).collect();

    let want = if p.zipline.is_some() {
        let mounting = model.over.as_ref().is_none_or(|(a, pb)| *a == Activity::ZIPLINE_MOUNT && !pb.finished && now - p.zipline_mount_time < ZIPLINE_MOUNT);
        Some(if mounting { Activity::ZIPLINE_MOUNT } else { Activity::ZIPLINING })
    } else if p.climb_arms {
        Some(Activity::MP_WALLRUN_UP)
    } else {
        None
    };
    match want {
        Some(act) if model.over.as_ref().is_none_or(|(a, _)| *a != act) => model.over = play(set, act, &mods, None).map(|pb| (act, pb)),
        None => model.over = None,
        _ => {}
    }
    if let Some((_, pb)) = model.over.as_mut() {
        pb.advance(set, frametime);
    }

    if held != model.last_held {
        model.last_held = held;
        model.gesture = None;
    }
    let crouched = p.ducked();
    let mut start = None;
    if shot > model.last_shot {
        model.last_shot = shot;
        start = Some((if crouched { Activity::MP_ATTACK_CROUCH_PRIMARYFIRE } else { Activity::MP_ATTACK_STAND_PRIMARYFIRE }, Activity::MP_ATTACK_STAND_PRIMARYFIRE, None));
    }
    if reload_end.is_some() && reload_end != model.last_reload {
        start = Some((if crouched { Activity::MP_RELOAD_CROUCH } else { Activity::MP_RELOAD_STAND }, Activity::MP_RELOAD_STAND, reload_end.map(|e| e - now)));
    }
    model.last_reload = reload_end;
    if input.melee {
        start = Some((Activity::MP_MELEE, Activity::MP_MELEE, None));
    }
    if let Some((act, fallback, length)) = start
        && let Some(mut pb) = play(set, act, &mods, None).or_else(|| play(set, fallback, &mods, None))
    {
        if let (Some(len), Some(seq)) = (length, pb.seq) {
            pb.rate = (set.duration(seq) / len.max(0.1)).max(0.1);
        }
        model.gesture = Some(pb);
    }
    if let Some(pb) = model.gesture.as_mut() {
        pb.advance(set, frametime);
        if pb.finished {
            model.gesture = None;
        }
    }

    let main = model.over.as_ref().map(|(_, pb)| pb).unwrap_or(&model.body.playback).clone();
    let mut faded = Vec::new();
    if let Some(seq) = main.seq {
        model.transitions.check_for_sequence_change(&set.seqs, seq.0 as i32, 0);
        model.transitions.update_current(now, seq.0 as i32, main.cycle, main.rate, 0);
        faded = model.transitions.maintain(&set.seqs, now);
    }

    if !input.shown {
        return;
    }
    let sk = &set.sk;
    let mut poses = sk.default_poses();
    let b = &model.body;
    for (param, value) in [(PoseParam::AimPitch, b.aim_pitch), (PoseParam::AimYaw, b.aim_yaw), (PoseParam::MoveYaw, b.move_yaw), (PoseParam::MoveYawBackward, b.move_yaw_backward), (PoseParam::CrouchFraction, b.crouch_fraction)] {
        if let Some(i) = sk.pose_param(param.name()) {
            poses[i] = sk.set_pose_parameter(i, value);
        }
    }
    let all = BoneList::all(sk.names.len());
    let mut pose = d.body.defaults.clone();
    if let Some(seq) = main.seq {
        bones::accumulate_pose(sk, &mut pose, seq.0 as usize, main.cycle, 1.0, &poses, &all);
    }
    for (seq, cycle, weight) in faded {
        bones::accumulate_pose(sk, &mut pose, seq, cycle, weight, &poses, &all);
    }
    if let Some(g) = model.gesture.as_ref()
        && let Some(seq) = g.seq
    {
        let info = &set.seqs[seq.0 as usize];
        let length = set.duration(seq) / g.rate.max(0.01);
        let (into, left) = (g.cycle * length, (1.0 - g.cycle) * length);
        let ease = |t: f32, over: f32| if over <= 0.0 { 1.0 } else { smoothstep((t / over).clamp(0.0, 1.0)) };
        let weight = ease(into, info.fade_in) * ease(left, info.fade_out);
        bones::accumulate_pose(sk, &mut pose, seq.0 as usize, g.cycle, weight, &poses, &all);
    }
    let o = input.pilot.origin;
    let (s, c) = b.yaw.to_radians().sin_cos();
    let root: Mat = [[c, -s, 0.0, o[0]], [s, c, 0.0, o[1]], [0.0, 0.0, 1.0, o[2]]];
    let placed = bones::build_transforms(sk, &pose, &root);
    let skin: Vec<Mat> = d.body.bones.iter().zip(&placed).map(|(bone, m)| bones::concat(m, &bone.pose_to_bone)).collect();
    skin_meshes(&d.body.meshes, &model.body_drawn.skinned, &skin, &Transform::IDENTITY, meshes, joints);

    for (w, drawn) in d.weapons.iter().zip(&model.weapons_drawn) {
        if Some(w.class) != held || drawn.class != Some(w.class) {
            continue;
        }
        let mut wplaced: Vec<Mat> = Vec::with_capacity(w.part.bones.len());
        if w.knife {
            let Some(att) = d.body.attachments.iter().find(|a| a.name.eq_ignore_ascii_case("KNIFE")) else { continue };
            let Some(bone) = placed.get(att.bone as usize) else { continue };
            wplaced = vec![bones::concat(bone, &att.local); w.part.bones.len()];
        }
        for (i, bone) in w.part.bones.iter().enumerate().skip(wplaced.len()) {
            let m = match w.merge[i].and_then(|j| placed.get(j)) {
                Some(m) => *m,
                None => {
                    let local = bones::quat_matrix(bone.quat, bone.pos);
                    if bone.parent < 0 { bones::concat(&root, &local) } else { bones::concat(&wplaced[bone.parent as usize], &local) }
                }
            };
            wplaced.push(m);
        }
        let wskin: Vec<Mat> = w.part.bones.iter().zip(&wplaced).map(|(bone, m)| bones::concat(m, &bone.pose_to_bone)).collect();
        skin_meshes(&w.part.meshes, &drawn.skinned, &wskin, &Transform::IDENTITY, meshes, joints);
    }
}

fn smoothstep(s: f32) -> f32 {
    (3.0 - (s + s)) * (s * s)
}

/// Behind the eye along the view, pulled in where the world is in the way.
pub(crate) fn place_camera(tp: Res<ThirdPerson>, free: Res<FreeCamera>, watching: Res<crate::Watching>, mut pose: ResMut<EyePose>, mut map: ResMut<Map>) {
    if !tp.0 || free.0 {
        return;
    }
    let eye = pose.0.origin;
    let (fwd, _, _) = angle_vectors(pose.0.angles);
    let back = if watching.0 { WATCH_BACK } else { BACK };
    let want = [eye[0] - fwd[0] * back, eye[1] - fwd[1] * back, eye[2] - fwd[2] * back + UP];
    let t = map.0.hull(&HullQuery { start: eye, end: want, mins: [-4.0; 3], maxs: [4.0; 3], mask: MASK_SOLID });
    pose.0.origin = t.endpos;
}
