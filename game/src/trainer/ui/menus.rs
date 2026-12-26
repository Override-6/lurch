//! The menu's tabs: practice, key drill and settings.

use super::*;

pub(super) fn menu_screen(p: &mut P, tab: Tab, t: &Trainer, prefs: &Prefs, cfg: &Config) {
    p.spawn(Node { padding: UiRect::axes(px(28), px(14)), column_gap: px(10), row_gap: px(6), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, align_items: AlignItems::Center, ..default() }).with_children(|p| {
        icon(p, Icon::Run, 30.0, ON);
        text(p, "MOVEMENT TRAINER   ", 24.0, TEXT);
        for (x, i, name) in [(Tab::Practice, Icon::Target, "Practice"), (Tab::Drill, Icon::Keyboard, "Key drill"), (Tab::Settings, Icon::Sliders, "Settings")] {
            tool(p, i, name, Act::Tab(x), x == tab);
        }
        if !cfg!(target_arch = "wasm32") {
            tool(p, Icon::Exit, "Quit", Act::Quit, false);
        }
        p.spawn((Live::Load, Text::new(""), TextFont::from_font_size(14.0), TextColor(DIM)));
    });
    p.spawn((Page, ScrollPosition::default(), Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), min_height: px(0), width: percent(100), overflow: Overflow::scroll_y(), padding: UiRect::bottom(px(24)), ..default() })).with_children(|p| match tab {
        Tab::Practice => practice(p, t, prefs, cfg),
        Tab::Drill => drill_menu(p, t, prefs),
        Tab::Settings => settings(p, t, prefs, cfg),
    });
}

/// The inputs of a chain, one to a line: what to do, on which keys, and when.
pub(super) fn inputs(p: &mut P, prefs: &Prefs, cfg: &Config, steps: &[Step], all: &[Step], from: usize) {
    for (i, s) in steps.iter().enumerate() {
        p.spawn(Node { max_width: percent(100), flex_shrink: 0.0, column_gap: px(10), row_gap: px(4), align_items: AlignItems::Center, flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|p| {
            text(p, format!("{:>2}", from + i + 1), 13.0, DIM);
            p.spawn(Node { width: px(205), ..default() }).with_children(|p| keycaps(p, prefs, cfg, s, all, 14.0, WARN));
            p.spawn(Node { width: px(230), ..default() }).with_children(|p| text(p, s.say.to_string(), 15.0, TEXT));
            if from + i > 0 {
                icon(p, Icon::Clock, 13.0, DIM);
                text(p, s.when.words(), 13.0, DIM);
            }
        });
    }
}

pub(super) fn practice(p: &mut P, t: &Trainer, prefs: &Prefs, cfg: &Config) {
    p.spawn(Node { padding: UiRect::axes(px(28), px(0)), column_gap: px(20), row_gap: px(16), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, align_items: AlignItems::FlexStart, ..default() }).with_children(|p| {
        p.spawn(Node { flex_basis: px(270), flex_grow: 1.0, row_gap: px(4), ..column() }).with_children(|p| {
            let mut tier = "";
            for (i, l) in t.course.lessons.iter().enumerate() {
                if l.tier != tier {
                    tier = &l.tier;
                    // "2 Core tech": the number is how hard it is.
                    let (n, name) = tier.split_once(' ').unwrap_or(("", tier));
                    p.spawn(Node { margin: UiRect::top(px(8)), column_gap: px(4), align_items: AlignItems::Center, ..default() }).with_children(|p| {
                        for k in 0..4 {
                            icon(p, Icon::Star, 12.0, if k < n.parse().unwrap_or(0) { WARN } else { IDLE });
                        }
                        text(p, format!(" {name}"), 13.0, DIM);
                    });
                }
                let on = i == t.lesson;
                p.spawn((Button, Click(Act::Pick(i), on), Node { padding: UiRect::axes(px(10), px(6)), column_gap: px(8), align_items: AlignItems::Center, border_radius: BorderRadius::all(px(5)), ..default() }, BackgroundColor(if on { ON } else { IDLE }))).with_children(|p| {
                    icon(p, if l.loops() { Icon::Loop } else if l.free() { Icon::Run } else { Icon::Target }, 16.0, if on { TEXT } else { DIM });
                    p.spawn(Node { flex_grow: 1.0, ..default() }).with_children(|p| text(p, l.name.clone(), 15.0, TEXT));
                    if let Some(b) = prefs.best_of(&l.name, prefs.mirror) {
                        text(p, format!("{b:.0}"), 14.0, if on { TEXT } else if b >= 75.0 { GOOD } else { WARN });
                    }
                });
            }
        });
        let l = t.lesson();
        p.spawn(Node { flex_grow: 5.0, flex_basis: px(560), min_width: px(300), row_gap: px(14), ..column() }).with_children(|p| {
            p.spawn(panel()).with_children(|p| {
                text(p, l.name.clone(), 26.0, TEXT);
                text(p, l.about.clone(), 15.0, DIM);
                row(p, |p| {
                    p.spawn((Button, Click(Act::Start, true), Node { padding: UiRect::axes(px(24), px(11)), column_gap: px(10), align_items: AlignItems::Center, border_radius: BorderRadius::all(px(7)), ..default() }, BackgroundColor(ON))).with_children(|p| {
                        icon(p, Icon::Play, 22.0, TEXT);
                        text(p, "PRACTISE", 19.0, TEXT);
                        text(p, "Enter", 12.0, TEXT);
                    });
                    if !l.free() {
                        tool(p, Icon::Eye, "Watch it done", Act::Demo, false);
                        tool(p, Icon::Swap, if prefs.mirror { "Side: right" } else { "Side: left" }, Act::Toggle(Flag::Mirror), false);
                    }
                });
            });
            if !l.free() {
                p.spawn(panel()).with_children(|p| {
                    title(p, Icon::Keyboard, "What to press");
                    let (lead, lap) = (l.lead(prefs.mirror), l.lap(0, prefs.mirror));
                    let all: Vec<Step> = lead.iter().chain(&lap).cloned().collect();
                    inputs(p, prefs, cfg, &lead, &all, 0);
                    if l.loops() {
                        p.spawn((Node { padding: UiRect::all(px(12)), row_gap: px(8), border: UiRect::left(px(4)), ..column() }, BorderColor::all(THEN), BackgroundColor(CLEAR))).with_children(|p| {
                            p.spawn(Node { column_gap: px(8), align_items: AlignItems::Center, ..default() }).with_children(|p| {
                                icon(p, Icon::Loop, 18.0, THEN);
                                text(p, format!("Then over and over, without stopping{}. {} times in a row to pass.", if l.swaps { ", the other way round every time" } else { "" }, l.laps), 14.0, THEN);
                            });
                            inputs(p, prefs, cfg, &lap, &all, lead.len());
                        });
                    }
                });
            }
            p.spawn(panel()).with_children(|p| {
                title_about(p, Icon::Target, "How to practise", t, About::Modes);
                p.spawn(Node { column_gap: px(10), row_gap: px(10), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }).with_children(|p| {
                    for (m, i, n, what) in [
                        (Mode::Freeze, Icon::Hourglass, "Step by step", "Time stops at each input until you press the right key. Start here with a new move."),
                        (Mode::Check, Icon::Target, "Timed", "Runs at full pace. Every key is timed and scored against the ideal run."),
                        (Mode::Free, Icon::Run, "Free", "Move as you like. Slides, lurches and bounces are still measured."),
                    ] {
                        let on = prefs.mode == m;
                        p.spawn((Button, Click(Act::Mode(m), on), Node { flex_basis: px(190), flex_grow: 1.0, padding: UiRect::all(px(12)), row_gap: px(5), border_radius: BorderRadius::all(px(7)), ..column() }, BackgroundColor(if on { ON } else { IDLE }))).with_children(|p| {
                            icon(p, i, 26.0, TEXT);
                            text(p, n, 16.0, TEXT);
                            text(p, what, 12.0, if on { TEXT } else { DIM });
                        });
                    }
                });
                leeway(p, t, prefs);
                row(p, |p| {
                    text(p, "Options", 15.0, DIM);
                    info(p, t, About::Options);
                });
                explained(p, t, About::Options);
                p.spawn(Node { column_gap: px(10), row_gap: px(8), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }).with_children(|p| {
                    switch(p, Icon::Bolt, "Reset on error", "A wrong key starts the run over.", Flag::FailFast, prefs.fail_fast);
                    switch(p, Icon::Reset, "Restart when done", "The next run starts by itself.", Flag::AutoRetry, prefs.auto_retry);
                    switch(p, Icon::Ghost, "Ideal ghost", "Someone doing it right, beside you.", Flag::Ghost, prefs.ghost);
                    switch(p, Icon::Path, "Last run's path", "The way you went the time before.", Flag::Trail, prefs.trail);
                });
            });
            p.spawn(panel()).with_children(|p| {
                title_about(p, Icon::Gauge, "Pace", t, About::Time);
                slider(p, "Time speed", Knob::Time, t, prefs, cfg);
                fps(p, t, prefs, cfg);
            });
        });
    });
}

fn leeway(p: &mut P, t: &Trainer, prefs: &Prefs) {
    row(p, |p| {
        text(p, "How strict", 15.0, DIM);
        info(p, t, About::Strict);
        for (x, n) in [(2.5, "Easy"), (1.5, "Normal"), (1.0, "Strict"), (0.5, "Expert")] {
            button(p, n, Act::Leeway(x), prefs.leeway == x);
        }
    });
    explained(p, t, About::Strict);
}

fn drill_menu(p: &mut P, t: &Trainer, prefs: &Prefs) {
    p.spawn(Node { padding: UiRect::axes(px(28), px(0)), row_gap: px(14), max_width: px(900), ..column() }).with_children(|p| {
        p.spawn(panel()).with_children(|p| {
            title(p, Icon::Keyboard, "Key drill");
            text(p, "Only your fingers: play the inputs of the harder moves in rhythm, with nobody to steer. The gaps to hit are the ideal run's.", 15.0, DIM);
            text(p, format!("{STREAK} clean rounds in a row deal another move, on either side. Enter skips to another."), 15.0, DIM);
            row(p, |p| {
                text(p, "Tempo", 15.0, DIM);
                info(p, t, About::Tempo);
                for x in [0.25, 0.5, 0.75, 1.0] {
                    button(p, format!("{x}x"), Act::Tempo(x), prefs.tempo == x);
                }
            });
            explained(p, t, About::Tempo);
            leeway(p, t, prefs);
            row(p, |p| tool(p, Icon::Play, format!("START: {}   (Enter)", t.lesson().name), Act::Drill, true));
        });
    });
}

pub(super) fn settings(p: &mut P, t: &Trainer, prefs: &Prefs, cfg: &Config) {
    p.spawn(Node { padding: UiRect::axes(px(28), px(0)), column_gap: px(16), row_gap: px(16), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, align_items: AlignItems::FlexStart, ..default() }).with_children(|p| {
        p.spawn(Node { flex_basis: px(480), flex_grow: 1.0, max_width: percent(100), row_gap: px(16), ..column() }).with_children(|p| {
            p.spawn(panel()).with_children(|p| {
                title(p, Icon::Mouse, "Mouse and view");
                slider(p, "Mouse sensitivity", Knob::Sens, t, prefs, cfg);
                slider(p, "Field of view", Knob::Fov, t, prefs, cfg);
                row(p, |p| switch(p, Icon::Swap, "Invert look", "Mouse up looks down.", Flag::Invert, cfg.invert_pitch));
            });
            p.spawn(panel()).with_children(|p| {
                title(p, Icon::Gauge, "Frame rate");
                fps(p, t, prefs, cfg);
                row(p, |p| {
                    text(p, "Render backend", 15.0, DIM);
                    info(p, t, About::Backend);
                    p.spawn((Live::Backend, Text::new(""), TextFont::from_font_size(14.0), TextColor(TEXT)));
                });
                explained(p, t, About::Backend);
            });
            p.spawn(panel()).with_children(|p| {
                title(p, Icon::Run, "Play");
                row(p, |p| {
                    switch(p, Icon::Run, "Auto sprint", "Forward always sprints.", Flag::Autosprint, cfg.autosprint);
                    switch(p, Icon::Knife, "Heirloom", if cfg.r5r.is_some() { "Hold Wraith's kunai. Off: bare fists." } else { "Hold a knife. Off: bare fists." }, Flag::Knife, prefs.knife);
                    text(p, "In play, 1 takes the Flatline, 2 the Peacekeeper, 3 the heirloom.", 13.0, DIM);
                });
                row(p, |p| {
                    icon(p, Icon::Rewind, 18.0, DIM);
                    text(p, "Rewind keeps", 15.0, DIM);
                    info(p, t, About::Keep);
                    for s in [30.0, 60.0, 120.0] {
                        button(p, format!("{s:.0} s"), Act::Keep(s), prefs.keep == s);
                    }
                });
                explained(p, t, About::Keep);
                leeway(p, t, prefs);
            });
        });
        let bind = |p: &mut P, name: &str, keys: String, b: Bindable| {
            p.spawn(Node { column_gap: px(8), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }).with_children(|p| {
                p.spawn(Node { width: px(160), flex_shrink: 0.0, ..default() }).with_children(|p| text(p, name, 15.0, DIM));
                let on = t.capture == Some(b);
                button(p, if on { "press a key or button...".into() } else if keys.is_empty() { "unbound".into() } else { keys }, Act::Bind(b), on);
            });
        };
        let half = || Node { flex_basis: px(330), flex_grow: 1.0, max_width: percent(100), ..panel().0 };
        p.spawn((half(), BackgroundColor(PANEL))).with_children(|p| {
            title(p, Icon::Keyboard, "Movement keys");
            text(p, "Click one, then press a key, any mouse button, or turn the wheel. It is added to the others. Delete clears them, Escape cancels.", 13.0, DIM);
            for (name, bits) in MOVES {
                bind(p, name, prefs.bound(cfg, bits).join(", "), Bindable::Move(bits));
            }
        });
        p.spawn((half(), BackgroundColor(PANEL))).with_children(|p| {
            title(p, Icon::Sliders, "Trainer keys");
            text(p, "Click one, then press a key or any mouse button but the left. Escape cancels.", 13.0, DIM);
            for (h, name, _) in HOTS {
                bind(p, name, prefs.label(prefs.hot(h)), Bindable::Hot(h));
            }
        });
    });
}
