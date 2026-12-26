//! The trainer's own settings and best scores, as text for whatever keeps them (`Store`). The first run takes the sensitivity
//! and the key binds of the settings lurch already had.

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::prelude::*;
use lurch::sim::buttons::*;
use lurch::keys::KEY_NAMES;
use lurch_trainer::ports::Store;
use lurch_trainer::session::{Mode, Rules};

use crate::binds::{button_code, input_of, Action, Input};
use crate::Config;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Hot {
    Reset,
    Slower,
    Faster,
    Pause,
    Step,
    Replay,
    Prev,
    Next,
    View,
}

pub const HOTS: [(Hot, &str, KeyCode); 9] = [
    (Hot::Reset, "Reset the sim", KeyCode::KeyP),
    (Hot::Slower, "Time slower", KeyCode::F5),
    (Hot::Faster, "Time faster", KeyCode::F6),
    (Hot::Pause, "Stop / resume time", KeyCode::F7),
    (Hot::Step, "One frame forward", KeyCode::F8),
    (Hot::Replay, "Rewind", KeyCode::KeyB),
    (Hot::Prev, "Previous lesson", KeyCode::BracketLeft),
    (Hot::Next, "Next lesson", KeyCode::BracketRight),
    (Hot::View, "First / third person", KeyCode::KeyV),
];

/// What can be bound to a key, a mouse button or the wheel.
pub const MOVES: [(&str, u32); 10] = [
    ("Forward", IN_FORWARD),
    ("Back", IN_BACK),
    ("Left", IN_MOVELEFT),
    ("Right", IN_MOVERIGHT),
    ("Jump", IN_JUMP),
    ("Crouch (hold)", IN_DUCK),
    ("Crouch (toggle)", IN_TOGGLE_DUCK),
    ("Sprint", IN_SPEED),
    ("Use / zipline", IN_USE),
    ("Attack", IN_ATTACK),
];

/// Wraith's heirloom, her kunai.
const BLADE: &str = "wraith_kunai";

/// Where the settings are kept, if anywhere.
#[derive(Clone, Default)]
pub struct Keeper(pub Option<Arc<dyn Store>>);

impl std::fmt::Debug for Keeper {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(if self.0.is_some() { "kept" } else { "not kept" })
    }
}

/// Two settings are the same wherever they are kept.
impl PartialEq for Keeper {
    fn eq(&self, _: &Keeper) -> bool {
        true
    }
}

#[derive(Resource, Clone, Debug, PartialEq, Deref, DerefMut)]
pub struct Prefs {
    #[deref]
    pub rules: Rules,
    pub ghost: bool,
    pub trail: bool,
    /// The heirloom is held, not the bare fists.
    pub knife: bool,
    pub keep: f32,
    /// What is printed on the letter keys (`layout`), asked anew at each start.
    pub labels: super::layout::Labels,
    pub hot: Vec<(Hot, Input)>,
    /// Best score by lesson, `NAME/L` or `NAME/R`.
    pub best: BTreeMap<String, f32>,
    pub keeper: Keeper,
    /// What went wrong with the player's own files, to be told.
    pub notice: String,
    /// The heirloom to hold: the one asked for at the start, or Wraith's.
    pub blade: Option<&'static lurch::assets::Heirloom>,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            rules: Rules::default(),
            ghost: false,
            trail: true,
            knife: true,
            keep: lurch_trainer::recorder::LONGEST,
            labels: super::layout::Labels::new(),
            hot: HOTS.iter().map(|h| (h.0, Input::Key(h.2))).collect(),
            best: BTreeMap::new(),
            keeper: Keeper::default(),
            notice: String::new(),
            blade: None,
        }
    }
}

fn key_name(i: Input) -> Option<&'static str> {
    button_code(i).and_then(|c| KEY_NAMES.get(c as usize - 1).copied())
}

fn key_of(name: &str) -> Option<Input> {
    KEY_NAMES.iter().position(|n| *n == name).and_then(|i| input_of(i as u16 + 1))
}

impl Prefs {
    /// The saved settings, written over `cfg`; without a file, `cfg` keeps what it has.
    pub fn load(store: Option<Arc<dyn Store>>, labels: super::layout::Labels, cfg: &mut Config) -> Prefs {
        let mut p = Prefs { keeper: Keeper(store), labels, ..Prefs::default() };
        if let Some(text) = p.keeper.0.as_ref().and_then(|s| s.load()) {
            p.read(&text, cfg);
        } else {
            cfg.autosprint = true;
        }
        p.blade = cfg.heirloom.or_else(|| lurch::assets::HEIRLOOMS.iter().find(|h| h.name == BLADE));
        p.apply(cfg);
        p
    }

    pub fn apply(&self, cfg: &mut Config) {
        cfg.fps_max = self.fps;
        cfg.fps_max_setting = None;
        cfg.heirloom = self.blade.filter(|_| self.knife);
    }

    pub fn read(&mut self, text: &str, cfg: &mut Config) {
        let mut binds = Vec::new();
        for line in text.lines() {
            let Some((k, v)) = line.split_once(' ') else { continue };
            let v = v.trim();
            let (f, on) = (v.parse::<f32>().ok().filter(|f| f.is_finite()), v == "1");
            match k {
                "fps" => self.fps = f.map_or(self.fps, |f| (f as u32).clamp(30, 300)),
                "sensitivity" => cfg.sens = f.unwrap_or(cfg.sens).clamp(0.01, 20.0),
                "fov_scale" => cfg.fov_scale = f.unwrap_or(cfg.fov_scale).clamp(1.0, 1.7),
                "invert" => cfg.invert_pitch = on,
                "autosprint" => cfg.autosprint = on,
                "mode" => self.mode = match v { "free" => Mode::Free, "freeze" => Mode::Freeze, _ => Mode::Check },
                "fail_fast" => self.fail_fast = on,
                "auto_retry" => self.auto_retry = on,
                "mirror" => self.mirror = on,
                "ghost" => self.ghost = on,
                "trail" => self.trail = on,
                "knife" => self.knife = on,
                "leeway" => self.leeway = f.unwrap_or(1.0).clamp(0.25, 4.0),
                "keep" => self.keep = f.unwrap_or(120.0).clamp(10.0, lurch_trainer::recorder::LONGEST),
                "tempo" => self.tempo = f.unwrap_or(0.5).clamp(0.1, 1.0),
                "bind" => {
                    if let Some((key, bits)) = v.split_once(' ')
                        && let Some(m) = bits.parse::<u32>().ok().filter(|b| MOVES.iter().any(|m| m.1 == *b))
                    {
                        binds.push((key.to_string(), m));
                    }
                }
                "hot" => {
                    if let Some((n, key)) = v.split_once(' ')
                        && let (Some(slot), Some(key)) = (n.parse::<usize>().ok().and_then(|n| self.hot.get_mut(n)), key_of(key))
                    {
                        slot.1 = key;
                    }
                }
                "best" => {
                    if let Some((score, name)) = v.split_once(' ')
                        && let Ok(score) = score.parse()
                    {
                        self.best.insert(name.into(), score);
                    }
                }
                _ => {}
            }
        }
        if !binds.is_empty() {
            cfg.binds.0.retain(|(_, a)| !matches!(a, Action::Bits(b) if MOVES.iter().any(|m| m.1 == *b)));
            (cfg.wheel_up, cfg.wheel_down) = (None, None);
            for (key, bits) in binds {
                match key.as_str() {
                    "WHEELUP" => cfg.wheel_up = Some(bits),
                    "WHEELDOWN" => cfg.wheel_down = Some(bits),
                    k => {
                        if let Some(input) = key_of(k) {
                            cfg.binds.set(input, Action::Bits(bits));
                        }
                    }
                }
            }
        }
    }

    pub fn text(&self, cfg: &Config) -> String {
        let on = |b: bool| b as u8;
        let mode = match self.mode { Mode::Free => "free", Mode::Check => "check", Mode::Freeze => "freeze" };
        let mut out = format!(
            "fps {}\nsensitivity {}\nfov_scale {}\ninvert {}\nautosprint {}\nmode {mode}\nfail_fast {}\nauto_retry {}\nmirror {}\nghost {}\ntrail {}\nknife {}\nleeway {}\nkeep {}\ntempo {}\n",
            self.fps, cfg.sens, cfg.fov_scale, on(cfg.invert_pitch), on(cfg.autosprint), on(self.fail_fast), on(self.auto_retry), on(self.mirror), on(self.ghost), on(self.trail), on(self.knife), self.leeway, self.keep, self.tempo
        );
        for (input, a) in &cfg.binds.0 {
            if let (Some(code), Action::Bits(b)) = (button_code(*input), a)
                && MOVES.iter().any(|m| m.1 == *b)
            {
                out += &format!("bind {} {b}\n", KEY_NAMES[code as usize - 1]);
            }
        }
        for (name, bits) in [("WHEELUP", cfg.wheel_up), ("WHEELDOWN", cfg.wheel_down)] {
            if let Some(b) = bits {
                out += &format!("bind {name} {b}\n");
            }
        }
        for (i, (_, key)) in self.hot.iter().enumerate() {
            if let Some(k) = key_name(*key) {
                out += &format!("hot {i} {k}\n");
            }
        }
        for (name, score) in &self.best {
            out += &format!("best {score:.1} {name}\n");
        }
        out
    }

    pub fn save(&self, cfg: &Config) {
        if let Some(Err(e)) = self.keeper.0.as_ref().map(|s| s.save(&self.text(cfg))) {
            warn!("the settings are not saved: {e}");
        }
    }

    pub fn hot(&self, h: Hot) -> Input {
        self.hot.iter().find(|x| x.0 == h).map_or(Input::Key(KeyCode::F12), |x| x.1)
    }

    pub fn best_of(&self, name: &str, mirror: bool) -> Option<f32> {
        self.best.get(&best_key(name, mirror)).copied()
    }

    /// What is printed on the key, on the user's keyboard.
    pub fn label(&self, input: Input) -> String {
        match input {
            Input::Mouse(b) => match b {
                MouseButton::Left => "Mouse 1".into(),
                MouseButton::Right => "Mouse 2".into(),
                MouseButton::Middle => "Mouse 3".into(),
                MouseButton::Back => "Mouse 4".into(),
                MouseButton::Forward => "Mouse 5".into(),
                MouseButton::Other(n) => format!("Mouse {n}"),
            },
            Input::Key(k) => {
                if let Some(l) = self.labels.get(&k) {
                    return l.clone();
                }
                let us = match k {
                    KeyCode::BracketLeft => "[",
                    KeyCode::BracketRight => "]",
                    KeyCode::Space => "Space",
                    KeyCode::ShiftLeft => "Shift",
                    KeyCode::ControlLeft => "Ctrl",
                    KeyCode::AltLeft => "Alt",
                    _ => "",
                };
                if !us.is_empty() {
                    return us.into();
                }
                let s = format!("{k:?}");
                s.strip_prefix("Key").or_else(|| s.strip_prefix("Digit")).unwrap_or(&s).to_string()
            }
        }
    }

    /// Every input bound to `bits`, as printed.
    pub fn bound(&self, cfg: &Config, bits: u32) -> Vec<String> {
        let mut v: Vec<String> = cfg.binds.0.iter().filter(|(i, a)| *a == Action::Bits(bits) && cfg.binds.get(*i) == Some(*a)).map(|(i, _)| self.label(*i)).collect();
        if cfg.wheel_up == Some(bits) {
            v.push("Wheel up".into());
        }
        if cfg.wheel_down == Some(bits) {
            v.push("Wheel down".into());
        }
        v
    }
}

pub fn best_key(name: &str, mirror: bool) -> String {
    format!("{name}/{}", if mirror { "R" } else { "L" })
}
