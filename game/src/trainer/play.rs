//! The trainer in the shell: keys and clicks into `lurch_trainer::session`, what comes of them
//! into the simulation, the views and the settings.

use std::sync::Arc;

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowFocused};
use lurch::sim::pilot::Clock;
use lurch::sim::setup::UserCmd;
use lurch_trainer::recorder::Recorder;
use lurch_trainer::session::{next_speed, Mode, Session};

use super::prefs::{best_key, Hot, Prefs};
use crate::binds::Input;
use crate::cmd::{CmdBuilder, Pace};
use crate::sim::{FrameCues, Ground, History, Map, Pose, Sim, Spots};
use crate::thirdperson::{FreeCamera, GhostRun, ThirdPerson};
use crate::{common, config, Config, Frame, LookReset, Paused, Respawn, Watching};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Practice,
    Drill,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Menu(Tab),
    Play,
    Drill,
    Replay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    First,
    Third,
    Free,
}

/// The recorder, as the systems share it.
#[derive(Resource, Default, Deref, DerefMut)]
pub struct Tape(pub Recorder);

/// What a click or a key asks for.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Tab(Tab),
    Pick(usize),
    Start,
    Demo,
    Drill,
    Menu,
    Quit,
    Reset,
    Mode(Mode),
    Toggle(Flag),
    Speed(f32),
    Time(i32),
    StepTime,
    Set(Knob, f32),
    /// Type the value in.
    Type(Knob),
    Leeway(f32),
    Keep(f32),
    Tempo(f32),
    Bind(Bindable),
    Rewind,
    Source(bool),
    All(bool),
    Play,
    Frame(i32),
    Seek(f32),
    View(View),
    TakeOver,
    /// Open or close the explanation of something.
    Explain(About),
}

/// What an (i) button explains.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum About {
    Modes,
    Strict,
    Options,
    Time,
    Fps,
    Tempo,
    Keep,
    Backend,
}

/// A number set by a slider or typed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knob {
    Fps,
    Sens,
    Fov,
    Time,
}

/// Bevy's horizontal field of view for a `cl_fovScale` of 1.
const FOV: f32 = 70.0;

impl Knob {
    /// The least, the most, and the step the slider goes by.
    pub fn range(self) -> (f32, f32, f32) {
        match self {
            Knob::Fps => (30.0, 300.0, 1.0),
            Knob::Sens => (0.1, 5.0, 0.01),
            Knob::Fov => (70.0, 120.0, 1.0),
            Knob::Time => (0.0, 1.0, 0.05),
        }
    }

    pub fn get(self, t: &Trainer, prefs: &Prefs, cfg: &Config) -> f32 {
        match self {
            Knob::Fps => prefs.fps as f32,
            Knob::Sens => cfg.sens,
            Knob::Fov => cfg.fov_scale * FOV,
            Knob::Time => t.scale,
        }
    }

    pub fn show(self, x: f32) -> String {
        match self {
            Knob::Fps | Knob::Fov => format!("{x:.0}"),
            Knob::Sens => format!("{x:.3}"),
            Knob::Time => format!("{x:.2}x"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flag {
    FailFast,
    AutoRetry,
    Mirror,
    Ghost,
    Trail,
    Autosprint,
    Invert,
    Knife,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bindable {
    Move(u32),
    Hot(Hot),
}

#[derive(Message, Clone, Debug)]
pub struct Do(pub Act);

/// The practice under way and what of it is on the screen.
#[derive(Resource, Deref, DerefMut)]
pub struct Trainer {
    #[deref]
    pub practice: Session,
    pub screen: Screen,
    /// The rewind's camera, and where the free one is.
    pub view: View,
    at: Vec3,
    pub capture: Option<Bindable>,
    /// The number being typed.
    pub typing: Option<(Knob, String)>,
    /// The explanation that is open.
    pub about: Option<About>,
    /// A single command was asked for while time stands still.
    step: bool,
    seen: u32,
    /// The lesson whose map is laid out.
    ground: usize,
}

pub struct TrainerPlugin(pub Prefs);

impl Plugin for TrainerPlugin {
    fn build(&self, app: &mut App) {
        common(app);
        let cfg = config(app);
        let course = cfg.course.clone().unwrap_or_else(|| Arc::new(lurch_trainer::Course::built_in()));
        let mut screen = Screen::Menu(Tab::Practice);
        let mut lesson = 0;
        let mut first = None;
        match cfg.open.as_deref() {
            Some("settings") => screen = Screen::Menu(Tab::Settings),
            Some("drills") => screen = Screen::Menu(Tab::Drill),
            Some("drill") => first = Some(Act::Drill),
            Some(s) => {
                let (demo, name) = s.strip_prefix("demo:").map_or((false, s), |n| (true, n));
                match course.find(name) {
                    Some(i) => (lesson, first) = (i, Some(if demo { Act::Demo } else { Act::Start })),
                    None => warn!("--open {s:?}: no such lesson"),
                }
            }
            None => {}
        }
        let name = course.lessons[lesson].name.clone();
        #[cfg(not(target_arch = "wasm32"))]
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        #[cfg(target_arch = "wasm32")]
        let seed = js_sys::Date::now() as u64;
        let practice = Session::new(course, lesson, &self.0.rules, seed);
        app.insert_resource(Trainer { practice, screen, view: View::Third, at: Vec3::ZERO, capture: None, typing: None, about: None, step: false, seen: 0, ground: usize::MAX })
        .insert_resource(self.0.clone())
        .init_resource::<Pace>()
        .init_resource::<Tape>()
        .init_resource::<GhostRun>()
        .init_resource::<ThirdPerson>()
        .init_resource::<FreeCamera>()
        .insert_resource(Paused(true))
        .add_message::<Do>()
        .add_systems(PreUpdate, (learn, typing, capture, keys, act).chain().in_set(Frame::Pause))
        .add_systems(Update, (begin.after(crate::sim::apply_respawn), wake).chain().in_set(Frame::Respawn))
        .add_systems(Update, pace.in_set(Frame::Make).before(crate::cmd::make_cmd))
        .add_systems(Update, (follow, drill, play_back).chain().in_set(Frame::Run).after(crate::sim::run_cmds))
        .add_systems(Update, camera.in_set(Frame::Pose).after(crate::sim::pose_system));
        if !cfg.headless {
            app.add_plugins((super::ui::UiPlugin, super::draw::DrawPlugin));
        }
        app.world_mut().write_message(Respawn::Named(name));
        if let Some(a) = first {
            app.world_mut().write_message(Do(a));
        }
    }
}

/// A letter typed shows what is printed on its key.
fn learn(mut typed: MessageReader<bevy::input::keyboard::KeyboardInput>, mut prefs: ResMut<Prefs>) {
    for k in typed.read().filter(|k| k.state.is_pressed()) {
        if let Some(l) = super::layout::of_press(k)
            && prefs.labels.get(&k.key_code) != Some(&l)
        {
            prefs.labels.insert(k.key_code, l);
        }
    }
}

/// A number typed in: digits and a point, Enter or a click elsewhere takes it, Escape does not.
fn typing(mut typed: MessageReader<bevy::input::keyboard::KeyboardInput>, mut keys: ResMut<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, mut t: ResMut<Trainer>, mut out: MessageWriter<Do>) {
    use bevy::input::keyboard::Key;
    let Some((knob, mut text)) = t.typing.clone() else {
        typed.clear();
        return;
    };
    let mut done = mouse.just_pressed(MouseButton::Left).then_some(true);
    for k in typed.read().filter(|k| k.state.is_pressed()) {
        match (&k.logical_key, k.key_code) {
            (Key::Enter, _) => done = Some(true),
            (Key::Escape, _) => done = Some(false),
            (Key::Backspace, _) => drop(text.pop()),
            (Key::Character(c), code) => {
                // The digit row types its digits without Shift too, on a layout that wants it.
                const ROW: [KeyCode; 10] = [KeyCode::Digit0, KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9];
                match ROW.iter().position(|d| *d == code) {
                    Some(d) => text.push(char::from(b'0' + d as u8)),
                    None => text.extend(c.chars().map(|c| if c == ',' || c == ';' { '.' } else { c }).filter(|c| c.is_ascii_digit() || *c == '.')),
                }
            }
            _ => {}
        }
    }
    keys.reset_all();
    match done {
        None => {
            if t.typing.as_ref().is_some_and(|x| x.1 != text) {
                t.typing = Some((knob, text));
            }
        }
        Some(take) => {
            if let (true, Ok(x)) = (take, text.parse()) {
                out.write(Do(Act::Set(knob, x)));
            }
            t.typing = None;
        }
    }
}

/// The next key, button or wheel turn is what was asked to be bound; Escape leaves it as it
/// was, Delete unbinds it.
#[allow(clippy::too_many_arguments)] // Bevy's system parameters
fn capture(mut keys: ResMut<ButtonInput<KeyCode>>, mut mouse: ResMut<ButtonInput<MouseButton>>, mut wheel: MessageReader<bevy::input::mouse::MouseWheel>, mut t: ResMut<Trainer>, mut prefs: ResMut<Prefs>, mut cfg: ResMut<Config>) {
    let turned: f32 = wheel.read().map(|w| w.y).sum();
    let Some(what) = t.capture else { return };
    let key = keys.get_just_pressed().next().copied();
    let button = mouse.get_just_pressed().next().copied();
    let input = key.map(Input::Key).or(button.map(Input::Mouse));
    if input.is_none() && turned == 0.0 {
        return;
    }
    // A trainer key can be any key or button, but not the wheel.
    if input.is_none() && matches!(what, Bindable::Hot(_)) {
        return;
    }
    keys.reset_all();
    mouse.reset_all();
    t.capture = None;
    if key == Some(KeyCode::Escape) {
        return;
    }
    match what {
        Bindable::Hot(h) => {
            let Some(k) = input else { return };
            if let Some(slot) = prefs.hot.iter_mut().find(|x| x.0 == h) {
                slot.1 = k;
            }
        }
        Bindable::Move(bits) => {
            let action = crate::binds::Action::Bits(bits);
            if key == Some(KeyCode::Delete) {
                cfg.binds.0.retain(|(_, a)| *a != action);
                for w in [cfg.wheel_up, cfg.wheel_down].iter().enumerate().filter(|(_, w)| **w == Some(bits)).map(|(i, _)| i).collect::<Vec<_>>() {
                    if w == 0 { cfg.wheel_up = None } else { cfg.wheel_down = None }
                }
            } else if let Some(input) = input {
                cfg.binds.set(input, action);
            } else if turned > 0.0 {
                cfg.wheel_up = Some(bits);
            } else {
                cfg.wheel_down = Some(bits);
            }
        }
    }
    prefs.save(&cfg);
}

fn keys((keys, mouse): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<MouseButton>>), prefs: Res<Prefs>, t: Res<Trainer>, mut focus: MessageReader<WindowFocused>, cfg: Res<Config>, mut out: MessageWriter<Do>) {
    let lost = focus.read().fold(false, |lost, f| lost | !f.focused);
    if t.capture.is_some() {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) || lost && cfg.shot.is_none() && matches!(t.screen, Screen::Play | Screen::Drill) {
        out.write(Do(Act::Menu));
        return;
    }
    if t.screen == Screen::Menu(Tab::Practice) {
        for (k, d) in [(KeyCode::ArrowUp, -1), (KeyCode::ArrowDown, 1)] {
            if keys.just_pressed(k) {
                out.write(Do(Act::Pick(t.neighbour(d))));
            }
        }
    }
    if keys.just_pressed(KeyCode::Enter) {
        match t.screen {
            Screen::Menu(Tab::Practice) => drop(out.write(Do(Act::Start))),
            Screen::Menu(Tab::Drill) => drop(out.write(Do(Act::Drill))),
            _ => {}
        }
    }
    let hot = |h: Hot| match prefs.hot(h) {
        Input::Key(k) => keys.just_pressed(k),
        Input::Mouse(b) => mouse.just_pressed(b),
    };
    let replay = t.screen == Screen::Replay;
    if t.screen == Screen::Play || replay {
        if hot(Hot::Reset) {
            out.write(Do(Act::Reset));
        }
        if hot(Hot::Slower) {
            out.write(Do(Act::Time(-1)));
        }
        if hot(Hot::Faster) {
            out.write(Do(Act::Time(1)));
        }
        if hot(Hot::Pause) {
            out.write(Do(if replay { Act::Play } else { Act::Speed(if t.scale == 0.0 { 1.0 } else { 0.0 }) }));
        }
        if hot(Hot::Step) {
            out.write(Do(if replay { Act::Frame(1) } else { Act::StepTime }));
        }
        if hot(Hot::Replay) {
            out.write(Do(if replay { Act::Start } else { Act::Rewind }));
        }
        for (h, d) in [(Hot::Prev, -1), (Hot::Next, 1)] {
            if hot(h) {
                out.write(Do(Act::Pick(t.neighbour(d))));
                out.write(Do(Act::Start));
            }
        }
    }
    if replay {
        if keys.just_pressed(KeyCode::Space) {
            out.write(Do(Act::Play));
        }
        if keys.just_pressed(KeyCode::ArrowLeft) {
            out.write(Do(Act::Frame(-1)));
        }
        if keys.just_pressed(KeyCode::ArrowRight) {
            out.write(Do(Act::Frame(1)));
        }
        for (k, v) in [(KeyCode::Digit1, View::First), (KeyCode::Digit2, View::Third), (KeyCode::Digit3, View::Free)] {
            if keys.just_pressed(k) {
                out.write(Do(Act::View(v)));
            }
        }
    }
    if t.screen == Screen::Drill && keys.just_pressed(KeyCode::Enter) {
        out.write(Do(Act::Drill));
    }
}

#[allow(clippy::too_many_arguments)] // Bevy's system parameters
fn act(
    mut todo: MessageReader<Do>,
    mut t: ResMut<Trainer>,
    mut prefs: ResMut<Prefs>,
    mut cfg: ResMut<Config>,
    mut sim: ResMut<Sim>,
    mut rec: ResMut<Tape>,
    (mut paused, mut watching, mut tp, mut free): (ResMut<Paused>, ResMut<Watching>, ResMut<ThirdPerson>, ResMut<FreeCamera>),
    mut b: ResMut<CmdBuilder>,
    (mut respawn, mut look, mut exit): (MessageWriter<Respawn>, MessageWriter<LookReset>, MessageWriter<AppExit>),
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    for Do(a) in todo.read() {
        let before = (prefs.clone(), cfg.sens, cfg.fov_scale, cfg.autosprint, cfg.invert_pitch);
        let was = t.screen;
        match a.clone() {
            Act::Tab(tab) => (t.screen, t.about) = (Screen::Menu(tab), None),
            Act::Explain(a) => t.about = (t.about != Some(a)).then_some(a),
            Act::Pick(i) => {
                t.lesson = i;
                respawn.write(Respawn::Named(t.lesson().name.clone()));
            }
            Act::Start => {
                t.screen = Screen::Play;
                respawn.write(Respawn::Named(t.lesson().name.clone()));
            }
            Act::Demo => {
                t.refresh(&prefs.rules, &sim.settings);
                if t.demo() {
                    t.screen = Screen::Replay;
                }
            }
            Act::Drill => {
                if t.screen == Screen::Drill {
                    t.deal(&prefs.rules, &sim.settings, true);
                } else {
                    t.drill_start(&prefs.rules, &sim.settings);
                }
                t.screen = Screen::Drill;
            }
            Act::Menu => {
                t.screen = match t.screen {
                    Screen::Menu(_) => Screen::Play,
                    Screen::Drill => Screen::Menu(Tab::Drill),
                    _ => Screen::Menu(Tab::Practice),
                }
            }
            Act::Quit => {
                exit.write(AppExit::Success);
            }
            Act::Reset => {
                if t.screen == Screen::Replay {
                    t.screen = Screen::Play;
                }
                respawn.write(Respawn::Spot(0));
            }
            Act::Mode(m) => {
                prefs.mode = m;
                respawn.write(Respawn::Spot(0));
            }
            Act::Toggle(f) => {
                let flag = match f {
                    Flag::FailFast => &mut prefs.fail_fast,
                    Flag::AutoRetry => &mut prefs.auto_retry,
                    Flag::Mirror => &mut prefs.mirror,
                    Flag::Ghost => &mut prefs.ghost,
                    Flag::Trail => &mut prefs.trail,
                    Flag::Autosprint => &mut cfg.autosprint,
                    Flag::Invert => &mut cfg.invert_pitch,
                    Flag::Knife => &mut prefs.knife,
                };
                *flag = !*flag;
                if f == Flag::Mirror {
                    respawn.write(Respawn::Spot(0));
                }
            }
            Act::Speed(s) => t.scale = s,
            Act::Time(by) => {
                if t.screen == Screen::Replay {
                    t.replay_speed(by);
                } else if t.scale == 0.0 && by < 0 && t.screen == Screen::Play && t.back(&rec) {
                    // Slower than stopped: back the way it came.
                    t.screen = Screen::Replay;
                } else {
                    t.scale = next_speed(t.scale, by).max(0.0);
                }
            }
            Act::StepTime => t.step = true,
            Act::Type(k) => t.typing = Some((k, String::new())),
            Act::Set(k, x) => {
                let (lo, hi, _) = k.range();
                match k {
                    Knob::Fps => prefs.fps = x.clamp(lo, hi).round() as u32,
                    // Typed, a sensitivity may be any the game takes.
                    Knob::Sens => cfg.sens = x.clamp(0.01, 20.0),
                    Knob::Fov => cfg.fov_scale = x.clamp(lo, hi) / FOV,
                    Knob::Time => t.scale = x.clamp(lo, hi),
                }
            }
            Act::Leeway(x) => prefs.leeway = x,
            Act::Keep(x) => prefs.keep = x,
            Act::Tempo(x) => prefs.tempo = x,
            Act::Bind(x) => t.capture = Some(x),
            Act::Rewind => {
                if t.rewind(&rec) {
                    t.screen = Screen::Replay;
                }
            }
            Act::Source(ideal) => {
                t.refresh(&prefs.rules, &sim.settings);
                t.source(ideal, &rec);
            }
            Act::All(all) => t.replay.all = all,
            Act::Play => t.play(&rec),
            Act::Frame(by) => t.step_frame(by, &rec),
            Act::Seek(x) => t.seek(x),
            Act::View(v) => t.view = v,
            Act::TakeOver => {
                let Some((cmd, pilot, now)) = t.take_over(&mut rec) else { continue };
                look.write(LookReset { yaw: cmd.angles[1] });
                (sim.view_now, sim.clock, sim.pilot) = (now, Clock::from_secs(now as f64), pilot);
                t.screen = Screen::Play;
            }
        }
        if was != t.screen {
            b.release_all();
            t.release();
            if was == Screen::Replay && !matches!(a, Act::TakeOver) {
                respawn.write(Respawn::Spot(0));
            }
            paused.set_if_neq(Paused(matches!(t.screen, Screen::Menu(_))));
            watching.set_if_neq(Watching(t.screen == Screen::Replay));
            if t.screen != Screen::Replay {
                tp.0 = false;
                free.0 = false;
            }
            if matches!(t.screen, Screen::Menu(_) | Screen::Replay) {
                for mut w in &mut windows {
                    let centre = Vec2::new(w.width(), w.height()) * 0.5;
                    w.set_cursor_position(Some(centre));
                }
            }
        }
        if before != (prefs.clone(), cfg.sens, cfg.fov_scale, cfg.autosprint, cfg.invert_pitch) {
            prefs.apply(&mut cfg);
            prefs.save(&cfg);
        }
        rec.keep = prefs.keep;
    }
}

/// A respawn is a new attempt.
#[allow(clippy::too_many_arguments)] // Bevy's system parameters
fn begin(mut respawns: MessageReader<Respawn>, mut t: ResMut<Trainer>, prefs: Res<Prefs>, sim: Res<Sim>, (mut map, mut ground): (ResMut<Map>, ResMut<Ground>), spots: Res<Spots>, mut rec: ResMut<Tape>, mut b: ResMut<CmdBuilder>) {
    if respawns.read().count() == 0 {
        return;
    }
    let now = sim.clock.now();
    if t.ground != spots.current {
        t.ground = spots.current;
        ground.0 = t.course.map(t.ground);
        map.0 = ground.0.world();
    }
    t.begin(spots.current, &sim.pilot, now, &prefs.rules, &sim.settings, &mut rec);
    // What was tapped before the reset is not the new attempt's.
    b.keys.fill(&mut UserCmd::default(), None);
}

/// The attempt starts over when its time has come.
fn wake(time: Res<Time<Real>>, mut t: ResMut<Trainer>, mut respawn: MessageWriter<Respawn>) {
    if t.screen == Screen::Play && t.again(time.elapsed_secs()) {
        respawn.write(Respawn::Spot(0));
    }
}

/// How simulation time runs this frame, and whether it waits for a key.
#[allow(clippy::too_many_arguments)] // Bevy's system parameters
fn pace(mut t: ResMut<Trainer>, prefs: Res<Prefs>, mut pace: ResMut<Pace>, mut b: ResMut<CmdBuilder>, mut rec: ResMut<Tape>, sim: Res<Sim>, time: Res<Time<Real>>) {
    let t = &mut *t;
    pace.frametime = 1.0 / prefs.fps as f32;
    pace.scale = t.scale;
    pace.divert = t.screen == Screen::Drill;
    if pace.divert {
        (pace.scale, pace.hold) = (1.0, false);
        return;
    }
    if std::mem::take(&mut t.step) {
        pace.steps = 1;
    }
    let last = b.last.buttons;
    pace.hold = t.practice.hold(&mut b.keys, last, time.elapsed_secs(), &prefs.rules, &sim.pilot, sim.clock.now(), &mut rec);
}

/// Every command run since the last frame goes by the coach, the watcher and the recorder.
#[allow(clippy::too_many_arguments)] // Bevy's system parameters
fn follow(mut t: ResMut<Trainer>, mut prefs: ResMut<Prefs>, history: Res<History>, sim: Res<Sim>, mut map: ResMut<Map>, mut rec: ResMut<Tape>, time: Res<Time<Real>>, (cfg, mut ghost): (Res<Config>, ResMut<GhostRun>)) {
    if t.screen == Screen::Replay {
        return;
    }
    let t = &mut *t;
    let new: Vec<_> = history.0.iter().rev().take_while(|s| t.seen < s.cmd.command_number).collect();
    for s in new.into_iter().rev() {
        t.seen = s.cmd.command_number;
        let after = s.clock.now();
        if let Some(score) = t.command(&s.cmd, &s.pilot, after, time.elapsed_secs(), &prefs.rules, &sim.settings, &mut map.0, &mut rec) {
            let key = best_key(&t.lesson().name, prefs.mirror);
            if prefs.best.get(&key).is_none_or(|b| *b < score) {
                prefs.best.insert(key, score);
                prefs.save(&cfg);
            }
        }
    }
    (ghost.pilot, ghost.playback) = (None, None);
    if prefs.ghost && t.screen == Screen::Play && let Some(f) = t.ideal_at(sim.clock.now() - t.coach.began()) {
        haunt(&mut ghost, f);
    }
}

/// The ideal run's ghost, where that run was then.
fn haunt(ghost: &mut GhostRun, f: &lurch_trainer::ideal::Frame) {
    ghost.frametime = (f.now - ghost.now).clamp(0.0, 0.1);
    ghost.now = f.now;
    ghost.pilot = Some(f.pilot.clone());
}

fn drill(mut t: ResMut<Trainer>, prefs: Res<Prefs>, pace: Res<Pace>, sim: Res<Sim>, time: Res<Time<Real>>) {
    if t.screen != Screen::Drill {
        return;
    }
    t.drill_frame(pace.diverted.last().map(|c| c.buttons), time.elapsed_secs(), &prefs.rules, &sim.settings);
}

/// The rewind: the frame at the replay's time put in the simulation's place, with its cues for
/// the sound and the animation as time runs forward.
#[allow(clippy::too_many_arguments)] // Bevy's system parameters
fn play_back(mut t: ResMut<Trainer>, rec: Res<Tape>, mut sim: ResMut<Sim>, mut cues: ResMut<FrameCues>, time: Res<Time<Real>>, mut ghost: ResMut<GhostRun>, prefs: Res<Prefs>) {
    if t.screen != Screen::Replay {
        return;
    }
    let t = &mut *t;
    t.refresh(&prefs.rules, &sim.settings);
    let Some(new) = t.replay_frame(time.delta_secs(), &rec) else { return };
    let at = *new.end();
    for k in new {
        if let Some((cmd, p, now)) = t.shot(k, &rec) {
            let rising = k > 0 && t.shot(k - 1, &rec).is_some_and(|f| f.1.velocity[2] > 0.0);
            cues.0.push(crate::sim::step(p, now - cmd.frametime, rising, false, cmd.frametime));
        }
    }
    if let Some((_, pilot, now)) = t.shot(at, &rec) {
        (sim.pilot, sim.view_now) = (pilot.clone(), now);
    }
    (ghost.pilot, ghost.playback) = (None, None);
    if !t.replay.ideal && prefs.ghost
        && let Some(r) = rec.frames.get(at)
        && let Some(f) = t.ideal_at(r.t - rec.span(r.attempt).map_or(0.0, |s| s.0))
    {
        haunt(&mut ghost, f);
    }
}

/// Slowed time is drawn smoothly between two commands, with the view as the mouse has it now;
/// the rewind's three views.
#[allow(clippy::too_many_arguments)] // Bevy's system parameters
fn camera(mut t: ResMut<Trainer>, pace: Res<Pace>, b: Res<CmdBuilder>, keys: Res<ButtonInput<KeyCode>>, time: Res<Time<Real>>, (mut tp, mut free): (ResMut<ThirdPerson>, ResMut<FreeCamera>), mut pose: ResMut<Pose>, mut was: Local<Option<View>>) {
    let look = b.look.angles();
    if t.screen == Screen::Replay {
        let view = t.view;
        tp.0 = view != View::First;
        free.0 = view == View::Free;
        if view != View::First {
            pose.0.angles = [look[0], look[1], 0.0];
        }
        let (f, r, _) = lurch::sim::math::angle_vectors(pose.0.angles);
        if view == View::Free {
            if *was != Some(View::Free) {
                t.at = Vec3::from(pose.0.origin) - Vec3::from(f) * 220.0 + Vec3::Z * 40.0;
            }
            let axis = |a: KeyCode, b: KeyCode| keys.pressed(a) as i32 as f32 - keys.pressed(b) as i32 as f32;
            let go = Vec3::from(f) * axis(KeyCode::KeyW, KeyCode::KeyS) + Vec3::from(r) * axis(KeyCode::KeyD, KeyCode::KeyA) + Vec3::Z * axis(KeyCode::KeyE, KeyCode::KeyQ);
            let fast = if keys.pressed(KeyCode::ShiftLeft) { 1600.0 } else { 500.0 };
            t.at += go * fast * time.delta_secs();
            pose.0.origin = t.at.to_array();
        }
        *was = Some(view);
        return;
    }
    *was = None;
    if t.screen == Screen::Play && pace.slowed() {
        let k = if pace.scale > 0.0 { 1.0 - pace.between() } else { 0.0 };
        for i in 0..3 {
            pose.0.origin[i] -= (t.places[1][i] - t.places[0][i]) * k;
        }
        for (a, (now, then)) in pose.0.angles.iter_mut().zip(look.iter().zip(b.last.angles)).take(2) {
            *a += lurch_trainer::wrap(now - then);
        }
    }
}
