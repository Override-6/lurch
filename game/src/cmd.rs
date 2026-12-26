use std::collections::VecDeque;

use bevy::input::keyboard::{KeyboardFocusLost, KeyboardInput};
use bevy::input::mouse::{AccumulatedMouseMotion, MouseButtonInput, MouseWheel};
use bevy::input::ButtonState;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowFocused};
use lurch::sim::input::Keys;
use lurch::sim::setup::{command_seed, UserCmd};

use crate::binds::{by_letter, Action, Held, Input, Wheel};
use crate::look::Look;
use crate::sim::Sim;
use crate::{common, config, Config, DevMenu, Frame, FrameIndex, HudVisible, KeyTrap, LookReset, MenuOpen, Paused, Respawn, Watching};

/// The retail `usercmd_frametime_min`/`_max` ConVars. The oracle's own clamp lives in
/// R5Reloaded's SDK, outside the image (docs/oracle.md), and these bound every recording.
pub const RETAIL_USERCMD_FRAMETIME_MIN: f32 = 0.002857;
pub const RETAIL_USERCMD_FRAMETIME_MAX: f32 = 0.1;

/// Never 0 (the sprint tilt divides by it) and never NaN, which `f32::clamp` would pass on.
#[allow(clippy::manual_clamp)]
pub fn clamp_frametime(dt: f64) -> f32 {
    (dt as f32).max(RETAIL_USERCMD_FRAMETIME_MIN).min(RETAIL_USERCMD_FRAMETIME_MAX)
}

#[derive(Resource, Clone, Debug)]
pub struct CmdBuilder {
    pub keys: Keys,
    pub held: Held,
    pub look: Look,
    pub wheel: Wheel,
    pub next_number: u32,
    /// The last command made, which the pilot has run by the time the next is made.
    pub last: UserCmd,
    /// The mouse button pressed this frame went to a button on the screen, not to the game.
    pub clicked: bool,
}

impl CmdBuilder {
    pub fn new(sens: f32) -> Self {
        CmdBuilder { keys: Keys::default(), held: Held::default(), look: Look::new(sens), wheel: Wheel::default(), next_number: 1, last: UserCmd::default(), clicked: false }
    }

    pub fn release_all(&mut self) {
        self.held.clear();
        self.keys.release_all();
        self.wheel.reset();
    }

    fn tap(&mut self, bits: u32) {
        self.keys.press(bits);
        self.keys.release(bits & !self.held.bits());
    }
}

/// Commands waiting for the simulation: whatever pushes here drives the pilot.
#[derive(Resource, Clone, Debug, Default)]
pub struct CmdQueue(pub VecDeque<UserCmd>);

/// Every command made, with the frame that made it. Only tests, scripts and headless runs
/// insert it, so play does not grow it without bound.
#[derive(Resource, Clone, Debug, Default)]
pub struct CmdLog(pub Vec<(u64, UserCmd)>);

/// The exact frametime a script asked for; Bevy's Duration would round it.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct ScriptFrametime(pub f32);

/// How simulation time runs against real time. At full speed a command lasts its rendered
/// frame, as in the game; slowed, commands keep the capped frame's length and come less often,
/// since a longer command moves the player differently.
#[derive(Resource, Clone, Debug)]
pub struct Pace {
    pub scale: f32,
    /// A slowed command's length.
    pub frametime: f32,
    /// Time stands still whatever the scale.
    pub hold: bool,
    /// Single commands asked for while time stands still.
    pub steps: u32,
    /// Commands are only handed over in `diverted`: nothing moves.
    pub divert: bool,
    pub diverted: Vec<UserCmd>,
    owed: f32,
}

impl Default for Pace {
    fn default() -> Self {
        Pace { scale: 1.0, frametime: 1.0 / 144.0, hold: false, steps: 0, divert: false, diverted: Vec::new(), owed: 0.0 }
    }
}

impl Pace {
    pub fn slowed(&self) -> bool {
        self.hold || self.scale < 1.0
    }

    /// How far time is from the last command to the next, from 0 to 1.
    pub fn between(&self) -> f32 {
        (self.owed / self.frametime).clamp(0.0, 1.0)
    }

    /// The lengths of the commands this frame of `dt` real seconds makes.
    pub fn take(&mut self, dt: f32) -> Vec<f32> {
        if self.steps > 0 {
            self.steps -= 1;
            return vec![self.frametime];
        }
        if self.hold {
            return Vec::new();
        }
        if !self.slowed() {
            self.owed = 0.0;
            return vec![dt];
        }
        self.owed += dt * self.scale;
        let n = (self.owed / self.frametime) as usize;
        self.owed -= n as f32 * self.frametime;
        vec![self.frametime; n.min(16)]
    }
}

pub struct CmdPlugin;

impl Plugin for CmdPlugin {
    fn build(&self, app: &mut App) {
        common(app);
        let cfg = config(app);
        app.insert_resource(CmdBuilder::new(cfg.sens))
            .init_resource::<CmdQueue>()
            .add_systems(PreUpdate, (look_settings, read_input).chain().in_set(Frame::Read))
            .add_systems(Update, (apply_look_reset, make_cmd.run_if(resource_equals(Watching(false)))).chain().in_set(Frame::Make));
        if !cfg.scripted {
            app.add_systems(PreUpdate, pause_input.run_if(not(resource_exists::<crate::trainer::Trainer>)).in_set(Frame::Pause));
        }
    }
}

/// Escape opens the in-match menu (`MenuOpen::toggle`), which pauses, and closes whichever menu
/// is open, but while the key bind list captures a key. Opening puts the cursor at the
/// screen's centre (`UpdateSystemPanel`). Losing the focus pauses without the menu, and a click
/// then resumes, unless the dev menu is open.
#[allow(clippy::too_many_arguments)] // Bevy's system parameters
pub fn pause_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut focus: MessageReader<WindowFocused>,
    mut paused: ResMut<Paused>,
    mut menu: ResMut<MenuOpen>,
    mut b: ResMut<CmdBuilder>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    trap: Res<KeyTrap>,
    (dev, watching): (Res<DevMenu>, Res<Watching>),
) {
    let lost = focus.read().fold(false, |lost, f| lost | !f.focused) && !watching.0;
    if keys.just_pressed(KeyCode::Escape) && !trap.0 {
        menu.toggle();
        paused.set_if_neq(Paused(menu.0.is_some()));
        if menu.0.is_some() {
            b.release_all();
            for mut w in &mut windows {
                let centre = Vec2::new(w.width(), w.height()) * 0.5;
                w.set_cursor_position(Some(centre));
            }
        }
    } else if lost {
        paused.set_if_neq(Paused(true));
        b.release_all();
    } else if paused.0 && menu.0.is_none() && !dev.0 && mouse.just_pressed(MouseButton::Left) {
        paused.0 = false;
    }
}

#[allow(clippy::too_many_arguments)]
fn read_input(
    mut keys: MessageReader<KeyboardInput>,
    mut buttons: MessageReader<MouseButtonInput>,
    mut wheel: MessageReader<MouseWheel>,
    mut lost: MessageReader<KeyboardFocusLost>,
    (motion, mouse, watching): (Res<AccumulatedMouseMotion>, Res<ButtonInput<MouseButton>>, Res<Watching>),
    mut cfg: ResMut<Config>,
    paused: Res<Paused>,
    mut b: ResMut<CmdBuilder>,
    mut respawn: MessageWriter<Respawn>,
    mut hud: ResMut<HudVisible>,
    mut inspect: Option<ResMut<crate::viewmodel::InspectRequest>>,
) {
    let ours = |window: Entity| !cfg.scripted || window == Entity::PLACEHOLDER;
    let mut actions = Vec::new();
    for k in keys.read().filter(|k| ours(k.window) && !k.repeat) {
        let code = if cfg.letters { by_letter(k) } else { k.key_code };
        actions.extend(on_input(&mut b, &cfg, paused.0, Input::Key(code), k.state));
    }
    let clicked = std::mem::take(&mut b.clicked);
    for m in buttons.read().filter(|m| ours(m.window) && !watching.0 && !(clicked && m.state.is_pressed())) {
        actions.extend(on_input(&mut b, &cfg, paused.0, Input::Mouse(m.button), m.state));
    }
    for w in wheel.read().filter(|w| ours(w.window)) {
        let taps = b.wheel.taps(cfg.wheel_mode, w.unit, w.y);
        let bits = if taps < 0 { cfg.wheel_down } else if taps > 0 { cfg.wheel_up } else { None };
        if let (Some(bits), false) = (bits, paused.0) {
            b.tap(bits);
        }
    }
    if lost.read().count() > 0 && !cfg.scripted {
        b.release_all();
    }
    let orbits = !watching.0 || mouse.pressed(MouseButton::Left);
    if !paused.0 && orbits {
        b.look.apply(motion.delta.x, motion.delta.y);
    }
    for action in actions {
        match action {
            Action::Respawn => drop(respawn.write(Respawn::Spot(0))),
            Action::PrevSpot => drop(respawn.write(Respawn::Spot(-1))),
            Action::NextSpot => drop(respawn.write(Respawn::Spot(1))),
            Action::ToggleHud => hud.0 = !hud.0,
            Action::Slot(name) => {
                let h = lurch::assets::HEIRLOOMS.iter().find(|h| h.name == name);
                if h.is_some() && h != cfg.heirloom {
                    cfg.heirloom = h;
                }
            }
            Action::Inspect => {
                if let Some(i) = inspect.as_deref_mut() {
                    i.0 = true;
                }
            }
            Action::Bits(_) | Action::Ping | Action::Ultimate | Action::DevMenu => {}
        }
    }
}

/// The mouse settings, taken again when they change.
fn look_settings(cfg: Res<Config>, mut b: ResMut<CmdBuilder>) {
    if cfg.is_changed() {
        (b.look.sens, b.look.invert) = (cfg.sens, cfg.invert_pitch);
    }
}

/// Applies a press or release to the held set and the keys; returns an action to perform.
fn on_input(b: &mut CmdBuilder, cfg: &Config, paused: bool, input: Input, state: ButtonState) -> Option<Action> {
    match state {
        ButtonState::Pressed => {
            let action = cfg.binds.get(input).filter(|_| !paused)?;
            let bits = if let Action::Bits(bits) = action { bits } else { 0 };
            if !b.held.press(input, bits) {
                return None;
            }
            b.keys.press(bits);
            Some(action)
        }
        ButtonState::Released => {
            let bits = b.held.release(input)?;
            b.keys.release(bits & !b.held.bits());
            None
        }
    }
}

fn apply_look_reset(mut resets: MessageReader<LookReset>, mut b: ResMut<CmdBuilder>) {
    if let Some(r) = resets.read().last() {
        b.look.reset(r.yaw);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn make_cmd(time: Res<Time<Real>>, script: Option<Res<ScriptFrametime>>, paused: Res<Paused>, frame: Res<FrameIndex>, cfg: Res<Config>, sim: Option<Res<Sim>>, mut b: ResMut<CmdBuilder>, mut queue: ResMut<CmdQueue>, mut log: Option<ResMut<CmdLog>>, gun: Option<Res<crate::gun::Gun>>, mut pace: Option<ResMut<Pace>>) {
    if let Some(p) = pace.as_deref_mut() {
        p.diverted.clear();
    }
    if paused.0 || time.delta().is_zero() {
        return;
    }
    let frametime = match script {
        Some(f) => f.0,
        None => clamp_frametime(time.delta_secs_f64()),
    };
    let lengths = pace.as_deref_mut().map_or_else(|| vec![frametime], |p| p.take(frametime));
    for frametime in lengths {
        let n = b.next_number;
        b.next_number += 1;
        let mut cmd = UserCmd { command_number: n, angles: b.look.angles(), frametime, random_seed: command_seed(n), ..default() };
        let last = b.last;
        b.keys.fill(&mut cmd, sim.as_ref().filter(|_| cfg.autosprint).map(|s| (&s.pilot.player, &last)));
        if gun.as_ref().is_some_and(|g| g.stops_sprint(cmd.buttons)) {
            cmd.buttons &= !(lurch::sim::buttons::IN_SPEED | lurch::sim::buttons::IN_SPEED_PRESSED);
        }
        b.last = cmd;
        if let Some(log) = log.as_deref_mut() {
            log.0.push((frame.0, cmd));
        }
        match pace.as_deref_mut().filter(|p| p.divert) {
            Some(p) => p.diverted.push(cmd),
            None => queue.0.push_back(cmd),
        }
    }
}
