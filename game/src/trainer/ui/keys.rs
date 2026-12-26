//! Keys and the mouse as drawn on screen: keycaps, the keyboard, and the chain of inputs.

use super::*;

fn labels(prefs: &Prefs, cfg: &Config, bits: u32) -> Vec<String> {
    [W, A, S, D, JUMP, DUCK, USE].iter().filter(|b| bits & **b != 0).map(|b| {
        let all = prefs.bound(cfg, *b);
        // A tap of forward or a jump is the wheel's, where it is bound.
        match all.first() {
            Some(l) if l == "Space" => "Jump".into(),
            Some(l) => l.clone(),
            None => "unbound".into(),
        }
    }).collect()
}

/// One key to press, as it is on the user's own keyboard or mouse.
pub(super) enum Cap {
    Key(String),
    /// The wheel, turned up or down.
    Wheel(bool),
}

/// What an input holds, then what it taps and how often. A tap for strafing is the wheel's
/// alone, where the wheel does it.
fn caps(prefs: &Prefs, cfg: &Config, s: &Step, steps: &[Step]) -> (Vec<Cap>, Option<(Cap, u32)>) {
    let named = |bits| labels(prefs, cfg, bits).into_iter().map(|l| match l.as_str() {
        "Wheel up" => Cap::Wheel(true),
        "Wheel down" => Cap::Wheel(false),
        _ => Cap::Key(l),
    });
    let tap = (s.tap != 0).then(|| {
        let wheel = if strafed(s, steps) { turned(cfg, s.tap) } else { None };
        (wheel.map(Cap::Wheel).or_else(|| named(s.tap).next()).unwrap_or(Cap::Key("unbound".into())), s.count)
    });
    (named(s.keys & !s.tap).collect(), tap)
}

/// Which way the wheel gives `bits`, if it does: up is true.
pub(super) fn turned(cfg: &Config, bits: u32) -> Option<bool> {
    if cfg.wheel_up == Some(bits) { Some(true) } else if cfg.wheel_down == Some(bits) { Some(false) } else { None }
}

/// The corners of one half of a wheel `r` round.
fn half_wheel(up: bool, r: f32) -> BorderRadius {
    if up { BorderRadius::top(px(r)) } else { BorderRadius::bottom(px(r)) }
}

/// A small mouse, the half of its wheel that is turned lit.
pub(super) fn wheel(p: &mut P, turned: Option<bool>, tall: f32, color: Color) {
    let wide = tall * 0.68;
    p.spawn((Node { width: px(wide), height: px(tall), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::top(px(tall * 0.12)), row_gap: px(1.5), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(wide * 0.5)), flex_shrink: 0.0, ..default() }, BorderColor::all(if turned.is_some() { color } else { DIM.with_alpha(0.45) }))).with_children(|p| for up in [true, false] {
        p.spawn((Node { width: px(tall * 0.24), height: px(tall * 0.24), border_radius: half_wheel(up, tall * 0.12), ..default() }, BackgroundColor(if turned == Some(up) { color } else { HOVER })));
    });
}

/// The keyboard and the mouse in small, with what an input wants lit: filled to hold, edged in
/// white as well to tap.
fn mini(p: &mut P, prefs: &Prefs, cfg: &Config, s: &Step, steps: &[Step], color: Color) {
    let (_, tap) = caps(prefs, cfg, s, steps);
    let turned = tap.as_ref().and_then(|(c, _)| if let Cap::Wheel(up) = c { Some(*up) } else { None });
    let key = |p: &mut P, bits: u32, wide: f32| {
        let Some(name) = labels(prefs, cfg, bits).into_iter().find(|l| !l.starts_with("Wheel")) else { return };
        let taps = s.tap & bits != 0 && turned.is_none();
        let on = taps || s.keys & !s.tap & bits != 0;
        p.spawn((Node { min_width: px(wide), height: px(19), padding: UiRect::axes(px(3), px(0)), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(4)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, BackgroundColor(if on { color } else { IDLE }), BorderColor::all(if taps { TEXT } else { Color::NONE })))
            .with_children(|p| text(p, name, 10.0, if on { PANEL.with_alpha(1.0) } else { DIM.with_alpha(0.6) }));
    };
    let line = || Node { column_gap: px(2), justify_content: JustifyContent::Center, ..default() };
    p.spawn(Node { column_gap: px(8), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }).with_children(|p| {
        p.spawn(Node { row_gap: px(2), ..column() }).with_children(|p| {
            p.spawn(line()).with_children(|p| {
                key(p, W, 22.0);
                if steps.iter().any(|s| (s.keys | s.tap) & USE != 0) {
                    key(p, USE, 22.0);
                }
            });
            p.spawn(line()).with_children(|p| for b in [A, S, D] {
                key(p, b, 22.0);
            });
            p.spawn(line()).with_children(|p| {
                key(p, DUCK, 34.0);
                key(p, JUMP, 48.0);
            });
        });
        p.spawn(Node { align_items: AlignItems::Center, row_gap: px(1), ..column() }).with_children(|p| {
            wheel(p, turned, 48.0, color);
            if let Some((_, n)) = tap.filter(|t| t.1 > 1) {
                text(p, format!("x{n}"), 10.0, color);
            }
        });
    });
}

pub(super) fn cap(p: &mut P, c: &Cap, size: f32, color: Color) {
    if let Cap::Wheel(up) = c {
        wheel(p, Some(*up), size * 1.9, color);
        return;
    }
    p.spawn((Node { min_width: px(size * 1.7), height: px(size * 1.6), padding: UiRect::axes(px(size * 0.4), px(0)), column_gap: px(size * 0.1), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(size * 0.3)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }, BackgroundColor(IDLE), BorderColor::all(color.with_alpha(0.6)))).with_children(|p| if let Cap::Key(s) = c {
        text(p, s.clone(), size, color);
    });
}

/// An input's keys: those held, then the tap.
pub(super) fn keycaps(p: &mut P, prefs: &Prefs, cfg: &Config, s: &Step, steps: &[Step], size: f32, color: Color) {
    let (held, tap) = caps(prefs, cfg, s, steps);
    p.spawn(Node { column_gap: px(size * 0.3), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }).with_children(|p| {
        if held.is_empty() && tap.is_none() {
            text(p, "let go", size, DIM);
        }
        for c in &held {
            cap(p, c, size, color);
        }
        if let Some((c, n)) = tap {
            if !held.is_empty() {
                text(p, "+", size * 0.8, DIM);
            }
            cap(p, &c, size, color);
            text(p, if n > 1 { format!("x{n}") } else { "tap".into() }, size * 0.7, DIM);
        }
    });
}

/// A key the panel lights: `lit` colours it, `badges` numbers it.
fn lamp(p: &mut P, bits: u32, wheel: bool, node: Node, inside: impl FnOnce(&mut P)) {
    let node = Node { border: UiRect::all(px(3)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..node };
    p.spawn((KeyLit { bits, wheel, flash: -1.0, now: false, then: false }, node, BackgroundColor(IDLE), BorderColor::all(Color::NONE))).with_children(|p| {
        inside(p);
        p.spawn((Badge, Node { position_type: PositionType::Absolute, top: px(-9), right: px(-7), padding: UiRect::axes(px(5), px(0)), border_radius: BorderRadius::all(px(6)), ..default() }, BackgroundColor(ON), Visibility::Hidden))
            .with_children(|p| text(p, "1", 12.0, TEXT));
    });
}

/// The movement keys as they lie on the keyboard, and the mouse with its wheel.
pub(super) fn keyboard(p: &mut P, prefs: &Prefs, cfg: &Config) {
    let key = |p: &mut P, bits: u32, wide: f32| {
        let names: Vec<String> = prefs.bound(cfg, bits).into_iter().filter(|n| !n.starts_with("Wheel") && !n.starts_with("Mouse")).collect();
        if !names.is_empty() {
            lamp(p, bits, false, Node { min_width: px(wide), height: px(44), padding: UiRect::axes(px(8), px(0)), border_radius: BorderRadius::all(px(7)), ..default() }, |p| text(p, names.join(" / ").replace("Space", "Jump"), 15.0, TEXT));
        }
    };
    let line = || Node { column_gap: px(6), justify_content: JustifyContent::Center, ..default() };
    p.spawn(Node { column_gap: px(26), align_items: AlignItems::Center, padding: UiRect::all(px(12)), border_radius: BorderRadius::all(px(10)), ..default() }).insert(BackgroundColor(CLEAR)).with_children(|p| {
        p.spawn(Node { row_gap: px(8), ..column() }).with_children(|p| {
            p.spawn(line()).with_children(|p| {
                key(p, W, 48.0);
                key(p, USE, 48.0);
            });
            p.spawn(line()).with_children(|p| {
                for b in [A, S, D] {
                    key(p, b, 48.0);
                }
            });
            p.spawn(line()).with_children(|p| {
                key(p, DUCK, 90.0);
                key(p, JUMP, 150.0);
            });
        });
        mouse(p, prefs, cfg);
        p.spawn(Node { row_gap: px(6), ..column() }).with_children(|p| {
            for (n, color, what) in [("1", ON, "press now"), ("2", THEN, "press next")] {
                p.spawn(Node { column_gap: px(6), align_items: AlignItems::Center, ..default() }).with_children(|p| {
                    p.spawn((Node { padding: UiRect::axes(px(6), px(0)), border_radius: BorderRadius::all(px(6)), ..default() }, BackgroundColor(color))).with_children(|p| text(p, n, 12.0, TEXT));
                    text(p, what, 12.0, DIM);
                });
            }
        });
    });
}

/// The mouse: its buttons, the wheel up and down, and what each is bound to.
pub(super) fn mouse(p: &mut P, prefs: &Prefs, cfg: &Config) {
    use crate::binds::Action;
    let bound = |b: MouseButton| match cfg.binds.get(Input::Mouse(b)) {
        Some(Action::Bits(x)) => x,
        _ => 0,
    };
    let what = |bits: u32| MOVES.iter().find(|m| m.1 == bits).map_or(String::new(), |m| m.0.split(' ').next().unwrap_or("").to_lowercase());
    let sides: Vec<_> = [MouseButton::Forward, MouseButton::Back].into_iter().filter(|b| bound(*b) != 0).collect();
    p.spawn(Node { column_gap: px(8), align_items: AlignItems::Center, ..default() }).with_children(|p| {
        if !sides.is_empty() {
            p.spawn(Node { row_gap: px(8), ..column() }).with_children(|p| for b in sides {
                lamp(p, bound(b), false, Node { height: px(30), padding: UiRect::axes(px(6), px(0)), border_radius: BorderRadius::all(px(7)), ..default() }, |p| text(p, format!("{} {}", prefs.label(Input::Mouse(b)).replace("Mouse ", "M"), what(bound(b))), 12.0, TEXT));
            });
        }
        p.spawn((Node { width: px(156), height: px(188), padding: UiRect::all(px(10)), column_gap: px(5), border: UiRect::all(px(2)), border_radius: BorderRadius { top_left: px(50), top_right: px(50), bottom_left: px(60), bottom_right: px(60) }, ..default() }, BorderColor::all(DIM))).with_children(|p| {
            let button = |p: &mut P, b: MouseButton, corner: BorderRadius| lamp(p, bound(b), false, Node { width: px(42), height: px(76), border_radius: corner, ..default() }, |p| text(p, what(bound(b)).chars().take(6).collect::<String>(), 8.5, DIM));
            button(p, MouseButton::Left, BorderRadius { top_left: px(36), top_right: px(4), bottom_left: px(4), bottom_right: px(4) });
            p.spawn(Node { row_gap: px(3), ..column() }).with_children(|p| for (up, bits) in [(true, cfg.wheel_up), (false, cfg.wheel_down)] {
                lamp(p, bits.unwrap_or(0), true, Node { width: px(38), height: px(48), border_radius: half_wheel(up, 19.0), ..default() }, |_| ());
            });
            button(p, MouseButton::Right, BorderRadius { top_left: px(4), top_right: px(36), bottom_left: px(4), bottom_right: px(4) });
        });
        p.spawn(Node { row_gap: px(6), margin: UiRect::bottom(px(66)), ..column() }).with_children(|p| for (way, bits) in [("up", cfg.wheel_up), ("down", cfg.wheel_down)] {
            if let Some(b) = bits {
                p.spawn(Node { height: px(45), align_items: AlignItems::Center, ..default() }).with_children(|p| text(p, format!("{way}: {}", what(b)), 13.0, DIM));
            }
        });
    });
}

/// How tall the tape is.
const TAPE: f32 = 100.0;
/// How wide an input is on it.
const CELL: f32 = 176.0;

/// The tape of inputs, slid so that the one to give now is always in the same place.
#[derive(Component)]
pub(super) struct Strip(usize);

/// Where the tape is, on its way to where it should be.
#[derive(Resource, Default)]
pub(super) struct Slid(f32);

pub(super) fn slide(mut strips: Query<(&Strip, &mut Node)>, mut at: ResMut<Slid>, time: Res<Time<Real>>) {
    for (s, mut n) in &mut strips {
        let to = s.0 as f32;
        at.0 += (to - at.0) * (1.0 - (-14.0 * time.delta_secs()).exp());
        if (to - at.0).abs() < 0.002 {
            at.0 = to;
        }
        let left = UiRect::left(px(-at.0 * CELL));
        if n.margin != left {
            n.margin = left;
        }
    }
}

/// The chain as one tape: what was done and how well going off to the left, what comes on the
/// right, the next time round a loop included.
#[allow(clippy::too_many_arguments)] // the tape, and how it is bound and looks
pub(super) fn chain(p: &mut P, prefs: &Prefs, cfg: &Config, steps: &[Step], at: usize, laps: impl Fn(usize) -> bool, look: impl Fn(usize) -> Option<(Color, String)>) {
    p.spawn((Node { width: percent(96), height: px(TAPE), flex_shrink: 0.0, overflow: Overflow::clip(), border_radius: BorderRadius::all(px(8)), ..default() }, BackgroundColor(CLEAR))).with_children(|p| {
        p.spawn((Strip(at), Node { position_type: PositionType::Absolute, left: percent(33), top: px(0), height: percent(100), ..default() })).with_children(|p| {
            for (i, s) in steps.iter().enumerate().skip(at.saturating_sub(8)).take(24) {
                let done = look(i);
                let edge = done.as_ref().map_or(if i == at { ON } else if i == at + 1 { THEN } else { Color::NONE }, |d| d.0);
                if laps(i) {
                    p.spawn(Node { position_type: PositionType::Absolute, left: px(i as f32 * CELL - 8.0), top: px(TAPE * 0.5 - 8.0), ..default() }).with_children(|p| icon(p, Icon::Loop, 16.0, THEN));
                }
                p.spawn((Node { position_type: PositionType::Absolute, left: px(i as f32 * CELL + 8.0), top: px(5), width: px(CELL - 16.0), height: px(TAPE - 10.0), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(6)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, row_gap: px(3), ..column() }, BorderColor::all(edge))).with_children(|p| {
                    mini(p, prefs, cfg, s, steps, if i == at { ON } else if i == at + 1 { THEN } else { DIM });
                    if let Some((c, words)) = done {
                        text(p, words, 11.0, c);
                    }
                });
            }
        });
    });
}

/// Colours the keys: glowing to be pressed, green when rightly down, red when wrongly, edged
/// when they come next.
pub(super) fn lit(mut keys: Query<(&mut KeyLit, &mut BackgroundColor, &mut BorderColor)>, t: Res<Trainer>, prefs: Res<Prefs>, rec: Res<Tape>, b: Res<CmdBuilder>, cfg: Res<Config>, time: Res<Time<Real>>) {
    let now = time.elapsed_secs();
    let replayed = match t.screen {
        Screen::Replay if t.replay.ideal => t.ideal_at(t.replay.t).map(|f| f.cmd.buttons),
        Screen::Replay => rec.frames.get(rec.index(t.replay.t)).map(|f| f.cmd.buttons),
        _ => None,
    };
    // The chain, how far it is, and whether the next input is due.
    let chain: Option<(&[Step], usize, bool)> = match t.screen {
        Screen::Play if prefs.mode != Mode::Free && !t.coach.over() => Some((&t.coach.steps, t.coach.at, t.coach.ready)),
        Screen::Drill => t.drill.as_ref().and_then(|d| d.next(now).map(|(_, due)| (&d.steps[..], d.hits.len(), due))),
        _ => None,
    };
    let (mut asked, mut after, mut before, mut due) = (None, None, 0, false);
    if let Some((steps, at, ready)) = chain {
        (asked, after, due) = (steps.get(at), steps.get(at + 1), ready);
        before = at.checked_sub(1).map_or(0, |i| steps[i].keys);
    }
    let steps = chain.map_or(&[][..], |c| c.0);
    // Whether an input wants this key held, or tapped: on the wheel or not.
    let holds = |s: &Step, bits: u32, wheel: bool| !wheel && s.keys & !s.tap & bits != 0;
    let taps = |s: &Step, bits: u32, wheel: bool| s.tap & bits != 0 && (strafed(s, steps) && turned(&cfg, bits).is_some()) == wheel;
    let glow = 0.65 + 0.35 * (now * 14.0).sin();
    for (mut k, mut bg, mut edge) in &mut keys {
        let bits = k.bits;
        let held = b.keys.state(bits) & DOWN != 0;
        let down = match (replayed, k.wheel) {
            (Some(r), _) => r & bits != 0 && !k.wheel,
            (None, false) => held,
            (None, true) => {
                if b.last.buttons & bits != 0 && !held {
                    k.flash = now;
                }
                now - k.flash < 0.12
            }
        };
        let (mut fill, mut rim) = (if down { ON } else { IDLE }, Color::NONE);
        (k.now, k.then) = (asked.is_some_and(|s| holds(s, bits, k.wheel) || taps(s, bits, k.wheel)), after.is_some_and(|s| holds(s, bits, k.wheel) || taps(s, bits, k.wheel)));
        if let Some(s) = asked {
            let (tap, hold) = (taps(s, bits, k.wheel), holds(s, bits, k.wheel));
            let mine = if due { hold || tap } else { before & bits != 0 && !k.wheel };
            fill = match (down, mine) {
                (true, true) => GOOD.with_luminance(0.28),
                (true, false) if (hold || tap) && !due => WARN.with_luminance(0.3),
                (true, false) if bits != DUCK => BAD.with_luminance(0.25),
                (true, false) => HOVER,
                (false, true) if due => ON.with_luminance(0.12 + 0.2 * glow),
                (false, _) => IDLE,
            };
            rim = if k.now && !down { if due { TEXT } else { WARN } } else if k.then { THEN } else { Color::NONE };
            if k.then && !k.now && !down {
                fill = THEN.with_luminance(0.12);
            }
        }
        if bits == 0 {
            (fill, rim, k.now, k.then) = (IDLE.with_alpha(0.4), Color::NONE, false, false);
        }
        bg.set_if_neq(BackgroundColor(fill));
        edge.set_if_neq(BorderColor::all(rim));
    }
}

/// The numbers in the keys' corners.
pub(super) fn badges(keys: Query<&KeyLit>, mut all: Query<(&ChildOf, &Children, &mut Visibility, &mut BackgroundColor), With<Badge>>, mut texts: Query<&mut Text>) {
    for (parent, inside, mut shown, mut bg) in &mut all {
        let Ok(k) = keys.get(parent.get()) else { continue };
        let (n, color) = match (k.now, k.then) {
            (true, true) => ("1 2", ON),
            (true, false) => ("1", ON),
            (false, true) => ("2", THEN),
            _ => ("", Color::NONE),
        };
        shown.set_if_neq(if n.is_empty() { Visibility::Hidden } else { Visibility::Inherited });
        if n.is_empty() {
            continue;
        }
        bg.set_if_neq(BackgroundColor(color));
        if let Some(mut t) = inside.first().and_then(|e| texts.get_mut(*e).ok()).filter(|t| t.0 != n) {
            t.0 = n.into();
        }
    }
}
