//! The pieces every screen is made of: text, buttons, switches, sliders and explanations.

use super::*;

pub(super) fn text(p: &mut P, s: impl Into<String>, size: f32, color: Color) {
    p.spawn((Text::new(s.into()), TextFont::from_font_size(size), TextColor(color)));
}

/// A button's words, on one line.
fn label(p: &mut P, s: impl Into<String>) {
    p.spawn((Text::new(s.into()), TextFont::from_font_size(15.0), TextColor(TEXT), TextLayout::no_wrap()));
}

pub(super) fn button(p: &mut P, s: impl Into<String>, act: Act, on: bool) {
    p.spawn((Button, Click(act, on), Node { padding: UiRect::axes(px(12), px(6)), border_radius: BorderRadius::all(px(5)), justify_content: JustifyContent::Center, ..default() }, BackgroundColor(if on { ON } else { IDLE })))
        .with_children(|p| label(p, s));
}

pub(super) fn icon(p: &mut P, i: Icon, size: f32, color: Color) {
    p.spawn((ImageNode { image: i.image(), color, ..default() }, Node { width: px(size), height: px(size), flex_shrink: 0.0, ..default() }));
}

/// A button with an icon before its words, or alone.
pub(super) fn tool(p: &mut P, i: Icon, s: impl Into<String>, act: Act, on: bool) {
    let s = s.into();
    p.spawn((Button, Click(act, on), Node { padding: UiRect::axes(px(12), px(6)), column_gap: px(8), min_height: px(34), border_radius: BorderRadius::all(px(6)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, BackgroundColor(if on { ON } else { IDLE }))).with_children(|p| {
        icon(p, i, 18.0, TEXT);
        if !s.is_empty() {
            label(p, s);
        }
    });
}

/// The (i) button beside what it explains.
pub(super) fn info(p: &mut P, t: &Trainer, a: About) {
    p.spawn((Button, Click(Act::Explain(a), t.about == Some(a)), Node { padding: UiRect::all(px(4)), border_radius: BorderRadius::MAX, flex_shrink: 0.0, ..default() }, BackgroundColor(if t.about == Some(a) { ON } else { IDLE })))
        .with_children(|p| icon(p, Icon::Info, 18.0, TEXT));
}

/// The explanation, while it is open.
pub(super) fn explained(p: &mut P, t: &Trainer, a: About) {
    if t.about != Some(a) {
        return;
    }
    p.spawn((Node { padding: UiRect::all(px(12)), row_gap: px(8), border: UiRect::left(px(4)), flex_shrink: 0.0, ..column() }, BorderColor::all(WARN), BackgroundColor(CLEAR))).with_children(|p| {
        for (name, what) in a.words() {
            p.spawn(Node { row_gap: px(1), ..column() }).with_children(|p| {
                text(p, *name, 14.0, WARN);
                text(p, *what, 13.0, TEXT);
            });
        }
    });
}

impl About {
    pub(super) fn words(self) -> &'static [(&'static str, &'static str)] {
        match self {
            About::Modes => &[
                ("Step by step", "Time stops when a key is due and waits for you, so you learn the order of the keys without rushing. Runs are marked, but never count as your best score."),
                ("Timed", "Nothing waits. Each key is timed against its right moment. This is the only mode that sets a best score, and only at time speed 1.00x."),
                ("Free", "No keys to follow and no marks. The remarks still tell you how your slides, lurches and bounces went."),
                ("The score, out of 100", "70 points are for your keys and their timing, 30 for the result (speed, turn, height or staying in place) next to the ideal run's. To pass: 75 points, no key missed, and a result at least 80% as good as the ideal. Loops also need the laps in a row they ask for."),
            ],
            About::Strict => &[
                ("What it changes", "How late a key may be and still be good. It changes the marking only: the movement stays the same."),
                ("For a key with a 100 ms window", "Easy: 250 ms late at most. Normal: 150 ms. Strict: 100 ms. Expert: 50 ms. Each key has its own window, and they all grow or shrink the same way."),
                ("In the window or not", "In it, you lose a few points the later you are; 12 ms or less is perfect. After it, the key is \"late\" and costs at least half its points."),
                ("What it does not change", "A key pressed too early is early at every level. Step by step waits for you and Free marks nothing, so there it makes no real difference."),
                ("In the key drill", "It is how far the gap between two keys may be off, too short or too long. A key due on the very next frame always has to be on that frame."),
            ],
            About::Options => &[
                ("Reset on error", "Timed: a wrong, missed or late key, or one clearly too early, puts you back at the start. Step by step: so does any key or wheel notch that was not asked for. Off: you play on and see the mistakes at the end."),
                ("Restart when done", "The next try starts by itself after the score. Off: you start it with the start over key."),
                ("Ideal ghost", "A second runner does the move perfectly at the same time as you, at your FPS cap."),
                ("Last run's path", "A line on the ground shows where your last try went, to compare with this one."),
            ],
            About::Time => &[
                ("Time speed", "Slows the whole game down, to see and feel each key. The keys and their order stay the same, but you get more real time for each: at 0.50x, twice as much. At 0 everything stands still."),
                ("Scores", "Only runs at 1.00x can set a best score."),
            ],
            About::Fps => &[
                ("FPS cap", "The game moves you once per frame, so the frame rate changes the movement itself. Practise at the FPS you play at."),
                ("An example", "A superglide wants two keys one frame apart. A frame lasts 17 ms at 60 FPS, 7 ms at 144 and 3 ms at 300, so it gets harder as the FPS go up. The ideal run is worked out again for each cap."),
            ],
            About::Tempo => &[("Tempo", "How fast the drill is played. 1x has the real gaps between keys, 0.5x makes them twice as long. Start slow and speed up once your rounds are clean.")],
            About::Backend => &[
                ("Render backend", "What the game asks to draw its picture. WebGPU and WebGL2 in a browser; Vulkan, DirectX 12, Metal or OpenGL on a computer. They look the same, but WebGPU and the last ones usually leave more time for a high frame rate."),
                ("GPU or CPU", "The graphics card (GPU) should do the drawing. If it says processor (CPU), the browser or the driver is not using your card: the frame rate will be low, and the movement with it. In a browser, turn on hardware acceleration in its settings."),
            ],
            About::Keep => &[("Rewind keeps", "How far back the rewind can go. Anything older is forgotten.")],
        }
    }
}

/// Something on or off, and what it does. Its width is a basis, so it goes in a row.
pub(super) fn switch(p: &mut P, i: Icon, name: &str, what: &str, f: Flag, on: bool) {
    p.spawn((Button, Click(Act::Toggle(f), false), Node { padding: UiRect::axes(px(12), px(8)), column_gap: px(12), align_items: AlignItems::Center, border_radius: BorderRadius::all(px(6)), flex_basis: px(250), flex_grow: 1.0, ..default() }, BackgroundColor(IDLE))).with_children(|p| {
        icon(p, i, 22.0, if on { GOOD } else { DIM });
        p.spawn(Node { flex_grow: 1.0, flex_basis: px(0), row_gap: px(1), ..column() }).with_children(|p| {
            text(p, name, 15.0, TEXT);
            text(p, what, 12.0, DIM);
        });
        let side = if on { JustifyContent::FlexEnd } else { JustifyContent::FlexStart };
        p.spawn((Node { width: px(36), height: px(20), padding: UiRect::all(px(3)), justify_content: side, border_radius: BorderRadius::MAX, flex_shrink: 0.0, ..default() }, BackgroundColor(if on { GOOD.with_luminance(0.4) } else { HOVER })))
            .with_child((Node { width: px(14), height: px(14), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(TEXT)));
    });
}

/// A section's name, with what explains it.
pub(super) fn title_about(p: &mut P, i: Icon, s: &str, t: &Trainer, a: About) {
    row(p, |p| {
        title(p, i, s);
        info(p, t, a);
    });
    explained(p, t, a);
}

/// A section's name.
pub(super) fn title(p: &mut P, i: Icon, s: &str) {
    p.spawn(Node { column_gap: px(9), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }).with_children(|p| {
        icon(p, i, 20.0, WARN);
        text(p, s, 18.0, TEXT);
    });
}

pub(super) fn panel() -> (Node, BackgroundColor) {
    (Node { padding: UiRect::all(px(16)), row_gap: px(10), border_radius: BorderRadius::all(px(8)), ..column() }, BackgroundColor(PANEL))
}

pub(super) fn row(p: &mut P, f: impl FnOnce(&mut P)) {
    p.spawn(Node { max_width: percent(100), flex_shrink: 0.0, column_gap: px(8), row_gap: px(6), align_items: AlignItems::Center, flex_wrap: FlexWrap::Wrap, ..default() }).with_children(f);
}

pub(super) fn column() -> Node {
    Node { flex_direction: FlexDirection::Column, row_gap: px(8), ..default() }
}

/// A named number: drag the bar, or click the value and type it.
pub(super) fn slider(p: &mut P, name: &str, k: Knob, t: &Trainer, prefs: &Prefs, cfg: &Config) {
    let (lo, hi, _) = k.range();
    let x = k.get(t, prefs, cfg);
    p.spawn(Node { width: percent(100), max_width: px(620), column_gap: px(12), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }).with_children(|p| {
        p.spawn(Node { width: px(150), flex_shrink: 0.0, ..default() }).with_children(|p| text(p, name, 15.0, DIM));
        // Taller than it looks, to be easy to grab.
        p.spawn((Button, Slide(k), Node { flex_grow: 1.0, min_width: px(120), height: px(30), align_items: AlignItems::Center, ..default() })).with_children(|p| {
            p.spawn((Node { width: percent(100), height: px(8), border_radius: BorderRadius::all(px(4)), ..default() }, BackgroundColor(IDLE))).with_children(|p| {
                let at = ((x - lo) / (hi - lo)).clamp(0.0, 1.0) * 100.0;
                p.spawn((Node { width: percent(at), height: percent(100), border_radius: BorderRadius::all(px(4)), ..default() }, BackgroundColor(ON)));
                p.spawn((Node { position_type: PositionType::Absolute, left: percent(at), top: px(-6), margin: UiRect::left(px(-10)), width: px(20), height: px(20), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(TEXT)));
            });
        });
        let typed = t.typing.as_ref().filter(|y| y.0 == k).map(|y| format!("{}_", y.1));
        let on = typed.is_some();
        button(p, typed.unwrap_or_else(|| k.show(x)), Act::Type(k), on);
    });
}

pub(super) fn fps(p: &mut P, t: &Trainer, prefs: &Prefs, cfg: &Config) {
    slider(p, "FPS cap", Knob::Fps, t, prefs, cfg);
    row(p, |p| {
        info(p, t, About::Fps);
        for n in [30, 60, 120, 144, 165, 180, 200, 240, 300] {
            button(p, format!("{n}"), Act::Set(Knob::Fps, n as f32), prefs.fps == n);
        }
    });
    explained(p, t, About::Fps);
    text(p, "The game's physics change with it, as in Apex.", 13.0, DIM);
}

/// The slider being dragged, and where its bar begins and how long it is, in the window's
/// pixels: the panel is built again under the mouse at every new value.
#[derive(Resource, Default)]
pub(super) struct Dragged(Option<(Knob, f32, f32)>);

pub(super) fn drag(mouse: Res<ButtonInput<MouseButton>>, windows: Query<&Window, With<PrimaryWindow>>, bars: Query<(&Interaction, &Slide, &ComputedNode, &UiGlobalTransform)>, mut held: ResMut<Dragged>, (t, prefs, cfg): (Res<Trainer>, Res<Prefs>, Res<Config>), mut out: MessageWriter<Do>) {
    if mouse.just_pressed(MouseButton::Left) {
        held.0 = bars.iter().find(|b| *b.0 == Interaction::Pressed).map(|(_, s, n, at)| (s.0, at.translation.x - n.size().x * 0.5, n.size().x));
    }
    if !mouse.pressed(MouseButton::Left) {
        held.0 = None;
    }
    let (Some((k, from, long)), Some(x)) = (held.0, windows.single().ok().and_then(|w| w.physical_cursor_position()).map(|c| c.x)) else { return };
    let (lo, hi, step) = k.range();
    let v = lo + ((x - from) / long.max(1.0)).clamp(0.0, 1.0) * (hi - lo);
    let v = (v / step).round() * step;
    if (v - k.get(&t, &prefs, &cfg)).abs() > step * 0.25 {
        out.write(Do(Act::Set(k, v)));
    }
}
