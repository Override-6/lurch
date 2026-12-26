//! The trainer's menus, the keys to press, the remarks and the rewind's controls. A panel is
//! built again whenever what it shows changes; what moves every frame is written in place.

use bevy::ecs::relationship::Relationship;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use bevy::window::PrimaryWindow;
use lurch::sim::input::DOWN;

use lurch_trainer::coach::{hspeed, Verdict};
use lurch_trainer::drill::STREAK;
use lurch_trainer::lesson::{strafed, Goal, Step, A, D, DUCK, JUMP, S, USE, W};
use lurch_trainer::recorder::Recorder;
use lurch_trainer::remarks::{Kind, Touch};
use lurch_trainer::session::Mode;

use super::draw::{speed_color, touch_color};
use super::icons::Icon;
use super::play::{About, Act, Bindable, Do, Flag, Knob, Screen, Tab, Tape, Trainer, View};
use super::prefs::{Prefs, HOTS, MOVES};
use crate::binds::Input;
use crate::cmd::CmdBuilder;
use crate::hud::{FpsMeter, HudText};
use crate::sim::Sim;
use crate::{Config, Frame};

mod widgets;
mod keys;
mod menus;
mod screens;
use widgets::*;
use keys::*;
use menus::*;
use screens::*;

type P<'a> = ChildSpawnerCommands<'a>;

const BG: Color = Color::srgba(0.04, 0.05, 0.08, 0.93);
const PANEL: Color = Color::srgba(0.09, 0.11, 0.16, 0.96);
const CLEAR: Color = Color::srgba(0.03, 0.04, 0.06, 0.72);
const IDLE: Color = Color::srgb(0.16, 0.19, 0.27);
const HOVER: Color = Color::srgb(0.25, 0.30, 0.42);
const ON: Color = Color::srgb(0.85, 0.33, 0.18);
const TEXT: Color = Color::srgb(0.92, 0.93, 0.96);
const DIM: Color = Color::srgb(0.60, 0.64, 0.72);
const GOOD: Color = Color::srgb(0.35, 0.88, 0.48);
const BAD: Color = Color::srgb(1.0, 0.36, 0.32);
/// What comes after the input to give now.
const THEN: Color = Color::srgb(0.30, 0.62, 1.0);
const WARN: Color = Color::srgb(1.0, 0.78, 0.28);

#[derive(Component)]
struct Root;
#[derive(Component)]
struct Click(Act, bool);
#[derive(Component, Clone, Copy)]
enum Live {
    Speed,
    Status,
    Load,
    Backend,
}
#[derive(Component)]
struct Cursor;
#[derive(Component)]
struct Bar(f32, f32);
#[derive(Component)]
struct Slide(Knob);
/// A key of the on-screen keyboard, or the wheel turned one way.
#[derive(Component)]
struct KeyLit {
    bits: u32,
    wheel: bool,
    /// The last time a turn of the wheel was seen: it is over in a frame, too short to see.
    flash: f32,
    /// It belongs to the input to give now, the one after, or both.
    now: bool,
    then: bool,
}

/// The number in a key's corner: 1 for the input to give now, 2 for the one after.
#[derive(Component)]
struct Badge;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, super::icons::draw_all).init_resource::<Scrolled>().init_resource::<Slid>().init_resource::<Dragged>().add_systems(PreUpdate, (click, seek, drag).before(Frame::Pause).after(bevy::ui::UiSystems::Focus))
            .add_systems(Update, (fit, build, scroll, slide, live, lit, badges, hover, plain).chain().in_set(Frame::View));
    }
}

/// Drawn at full size in a window this big; smaller ones shrink the text no further than it
/// stays readable, and the panels wrap, stack and scroll for the rest.
const MADE_FOR: Vec2 = Vec2::new(1100.0, 900.0);
const LEAST: f32 = 0.66;

fn fit(windows: Query<&Window, With<PrimaryWindow>>, mut scale: ResMut<UiScale>) {
    let Ok(w) = windows.single() else { return };
    // In the screen's own pixels: a display that enlarges everything has no fewer of them.
    let size = Vec2::new(w.physical_width() as f32, w.physical_height() as f32) / MADE_FOR;
    let k = size.min_element().clamp(LEAST, 3.0) / w.scale_factor();
    if (scale.0 - k).abs() > 0.005 {
        scale.0 = k;
    }
}

/// A part of the screen that scrolls when it does not fit.
#[derive(Component)]
struct Page;

/// How far the page is scrolled, kept when the panel is built again.
#[derive(Resource, Default)]
struct Scrolled(f32);

fn scroll(mut wheel: MessageReader<bevy::input::mouse::MouseWheel>, t: Res<Trainer>, mut pages: Query<(&mut ScrollPosition, &ComputedNode), With<Page>>, mut at: ResMut<Scrolled>, mut tab: Local<Option<Screen>>) {
    let turned: f32 = wheel.read().map(|w| if w.unit == bevy::input::mouse::MouseScrollUnit::Line { w.y * 60.0 } else { w.y }).sum();
    if *tab != Some(t.screen) {
        *tab = Some(t.screen);
        at.0 = 0.0;
    }
    if t.capture.is_none() {
        at.0 -= turned;
    }
    for (mut pos, node) in &mut pages {
        // Just built again, it has no size yet to scroll within.
        if node.size().y == 0.0 {
            pos.0.y = at.0;
            continue;
        }
        let most = (node.content_size().y - node.size().y).max(0.0) * node.inverse_scale_factor();
        at.0 = at.0.clamp(0.0, most);
        if pos.0.y != at.0 {
            pos.0.y = at.0;
        }
    }
}

fn click(rows: Query<(&Interaction, &Click), Changed<Interaction>>, t: Res<Trainer>, mut b: ResMut<CmdBuilder>, mut out: MessageWriter<Do>) {
    if t.capture.is_some() {
        return;
    }
    for (_, c) in rows.iter().filter(|(i, _)| **i == Interaction::Pressed) {
        // What is under the button once it is gone is not hit too.
        b.clicked = true;
        out.write(Do(c.0.clone()));
    }
}

fn seek(bars: Query<(&Interaction, &RelativeCursorPosition, &Bar)>, mut out: MessageWriter<Do>) {
    for (i, at, b) in &bars {
        if let (Interaction::Pressed, Some(p)) = (i, at.normalized) {
            out.write(Do(Act::Seek(b.0 + (p.x + 0.5).clamp(0.0, 1.0) * (b.1 - b.0))));
        }
    }
}

#[allow(clippy::type_complexity)] // Bevy's query filters
fn hover(mut rows: Query<(&Interaction, &Click, &mut BackgroundColor), Or<(Changed<Interaction>, Added<Click>)>>) {
    for (i, c, mut bg) in &mut rows {
        bg.0 = match (c.1, i) {
            (true, _) => ON,
            (_, Interaction::None) => IDLE,
            _ => HOVER,
        };
    }
}

/// The plain shell's text gives way to the trainer's.
fn plain(mut old: Query<&mut Node, With<HudText>>) {
    for mut n in &mut old {
        if n.display != Display::None {
            n.display = Display::None;
        }
    }
}

#[allow(clippy::too_many_arguments)] // Bevy's system parameters
fn build(mut commands: Commands, roots: Query<Entity, With<Root>>, t: Res<Trainer>, prefs: Res<Prefs>, cfg: Res<Config>, rec: Res<Tape>, mut was: Local<String>) {
    let now = shown(&t, &prefs, &cfg, &rec);
    if *was == now {
        return;
    }
    *was = now;
    for e in &roots {
        commands.entity(e).despawn();
    }
    let menu = matches!(t.screen, Screen::Menu(_));
    let node = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), flex_direction: FlexDirection::Column, ..default() };
    let mut root = commands.spawn((Root, node, GlobalZIndex(50), BackgroundColor(if menu { BG } else { Color::NONE })));
    root.with_children(|p| match t.screen {
        Screen::Menu(tab) => menu_screen(p, tab, &t, &prefs, &cfg),
        Screen::Play => play_screen(p, &t, &prefs, &cfg, &rec),
        Screen::Drill => drill_screen(p, &t, &prefs, &cfg),
        Screen::Replay => replay_screen(p, &t, &prefs, &cfg, &rec),
    });
}

#[allow(clippy::too_many_arguments)] // Bevy's system parameters
fn live(
    mut texts: Query<(&Live, &mut Text, &mut TextColor)>,
    mut cursors: Query<(&mut Node, &ChildOf), With<Cursor>>,
    bars: Query<&Bar>,
    (sim, t, prefs, cfg): (Res<Sim>, Res<Trainer>, Res<Prefs>, Res<Config>),
    fps: Option<Res<FpsMeter>>,
    cache: Option<Res<crate::data::DataCache>>,
    loading: Option<Res<crate::data::Loading>>,
    display: Option<Res<crate::view::DisplayInfo>>,
) {
    let v = hspeed(&sim.pilot);
    for (l, mut text, mut color) in &mut texts {
        let new = match l {
            Live::Speed => {
                color.0 = speed_color(v);
                format!("{v:.0} u/s")
            }
            Live::Status => {
                let with = display.as_ref().map_or(String::new(), |d| format!("   {}{}", d.backend, if d.software { " on the CPU: slow" } else { "" }));
                format!("{:.0} fps, cap {}{with}   height {:.0}", fps.as_ref().map_or(0.0, |f| f.fps), prefs.fps, sim.pilot.origin[2])
            }
            Live::Backend => {
                if let Some(d) = &display {
                    color.set_if_neq(TextColor(if d.software { BAD } else { TEXT }));
                }
                display.as_ref().map_or(String::new(), |d| d.words())
            }
            Live::Load if !prefs.notice.is_empty() => prefs.notice.clone(),
            Live::Load => match (&cache, loading.is_some()) {
                _ if cfg.r5r.is_none() => "no R5Reloaded install: playing without arms, guns and sound".into(),
                (_, true) => "loading models and textures...".into(),
                (Some(c), _) if c.waiting() > 0 => format!("loading models and textures... {} left", c.waiting()),
                _ => String::new(),
            },
        };
        if text.0 != new {
            text.0 = new;
        }
    }
    for (mut n, parent) in &mut cursors {
        if let Ok(b) = bars.get(parent.get()) {
            n.left = percent((t.replay.t - b.0) / (b.1 - b.0).max(1e-3) * 100.0);
        }
    }
}
