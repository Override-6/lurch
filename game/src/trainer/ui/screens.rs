//! The screens while playing, drilling and rewinding.

use super::*;

fn kind_icon(k: Kind) -> Icon {
    match k {
        Kind::Good => Icon::Check,
        Kind::Lost | Kind::Late | Kind::Early => Icon::Clock,
        Kind::Wrong | Kind::Missed => Icon::Cross,
        Kind::Info => Icon::Info,
    }
}

fn remark(p: &mut P, k: Kind, s: String, size: f32, color: Color) {
    p.spawn(Node { column_gap: px(7), ..default() }).with_children(|p| {
        icon(p, kind_icon(k), size + 2.0, color);
        text(p, s, size, color);
    });
}

fn kind_color(k: Kind) -> Color {
    match k {
        Kind::Good => GOOD,
        Kind::Lost | Kind::Early | Kind::Late => WARN,
        Kind::Wrong | Kind::Missed => BAD,
        Kind::Info => DIM,
    }
}

/// Everything a panel is built from: built again when this changes.
pub(super) fn shown(t: &Trainer, prefs: &Prefs, cfg: &Config, rec: &Recorder) -> String {
    use std::fmt::Write;
    let mut s = format!("{:?} {} {:?} {:?} {} {} {}", t.screen, t.lesson, prefs, t.capture, cfg.sens, cfg.fov_scale, cfg.autosprint);
    let _ = write!(s, "{:?}{:?}{}", t.typing, t.about, t.scale);
    let _ = write!(s, "{:?}", t.coach.lap());
    let _ = write!(s, "{:?}{:?}{:?}{}", cfg.binds, cfg.wheel_up, cfg.wheel_down, cfg.invert_pitch);
    match t.screen {
        Screen::Menu(_) => {}
        Screen::Play => {
            let _ = write!(s, "{} {} {} {} {:?} {:?}", t.coach.at, t.coach.ready, t.waiting, t.coach.over(), t.result, rec.remarks.back().map(|r| r.t));
            let _ = write!(s, "{} {}", t.scale, rec.remarks.len());
        }
        Screen::Drill => {
            let _ = write!(s, "{:?} {} {}", t.drill.as_ref().map(|d| (d.lesson, d.mirror, d.hits.len(), &d.wrong)), t.streak, t.rounds);
        }
        Screen::Replay => {
            let r = &t.replay;
            let attempt = rec.frames.get(rec.index(r.t)).map(|f| f.attempt);
            let near = rec.remarks.iter().rposition(|m| m.t <= r.t + 0.01);
            let _ = write!(s, "{} {} {} {} {:?} {attempt:?} {near:?}", r.ideal, r.all, r.playing, r.speed, t.view);
        }
    }
    s
}

/// The input to give now, large, and the one after it.
#[allow(clippy::too_many_arguments)] // what is asked for, and how it is bound
fn prompt(p: &mut P, prefs: &Prefs, cfg: &Config, steps: &[Step], at: usize, due: bool, first: bool) {
    let Some(s) = steps.get(at) else { return };
    p.spawn(Node { column_gap: px(12), align_items: AlignItems::Center, ..default() }).with_children(|p| {
        p.spawn((Node { padding: UiRect::axes(px(20), px(10)), row_gap: px(6), align_items: AlignItems::Center, border: UiRect::all(px(3)), border_radius: BorderRadius::all(px(8)), ..column() }, BackgroundColor(CLEAR), BorderColor::all(if due { ON } else { WARN.with_alpha(0.5) }))).with_children(|p| {
            keycaps(p, prefs, cfg, s, steps, 26.0, if due { TEXT } else { WARN });
            let when = if first { "to begin".into() } else if due { "NOW".into() } else { s.when.words() };
            text(p, format!("{}   {when}", s.say), 16.0, if due { TEXT } else { DIM });
        });
        if let Some(n) = steps.get(at + 1) {
            icon(p, Icon::Next, 18.0, THEN);
            p.spawn((Node { padding: UiRect::axes(px(12), px(8)), row_gap: px(4), align_items: AlignItems::Center, border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(8)), ..column() }, BackgroundColor(CLEAR), BorderColor::all(THEN.with_alpha(0.6)))).with_children(|p| {
                keycaps(p, prefs, cfg, n, steps, 17.0, THEN);
                text(p, format!("{}   {}", n.say, n.when.words()), 12.0, DIM);
            });
        }
    });
}

fn verdict(v: Verdict, lost: f32) -> (Color, String) {
    match v {
        Verdict::Perfect => (GOOD, "perfect".into()),
        Verdict::Good => (GOOD, format!("+{:.0} ms", lost * 1e3)),
        Verdict::Early(e) => (WARN, if e > 0.0 { format!("{:.0} ms early", e * 1e3) } else { "too early".into() }),
        Verdict::Late(l) => (BAD, format!("{:.0} ms late", l * 1e3)),
        Verdict::Missed => (BAD, "missed".into()),
    }
}

pub(super) fn play_screen(p: &mut P, t: &Trainer, prefs: &Prefs, cfg: &Config, rec: &Recorder) {
    let key = |h| prefs.label(prefs.hot(h));
    use crate::trainer::prefs::Hot;
    p.spawn(Node { justify_content: JustifyContent::SpaceBetween, padding: UiRect::all(px(14)), column_gap: px(12), align_items: AlignItems::FlexStart, ..default() }).with_children(|p| {
        p.spawn((Node { padding: UiRect::all(px(10)), row_gap: px(4), border_radius: BorderRadius::all(px(6)), width: percent(34), max_width: px(430), ..column() }, BackgroundColor(CLEAR))).with_children(|p| {
            text(p, t.lesson().name.clone(), 20.0, TEXT);
            p.spawn((Live::Status, Text::new(""), TextFont::from_font_size(13.0), TextColor(DIM)));
            for hints in [
                &[(Icon::Reset, key(Hot::Reset), "start over".to_string()), (Icon::Rewind, key(Hot::Replay), "rewind".into())][..],
                &[(Icon::Gauge, format!("{} / {}", key(Hot::Slower), key(Hot::Faster)), format!("time {:.2}x", t.scale)), (Icon::Pause, key(Hot::Pause), "stop".into()), (Icon::Step, key(Hot::Step), "one frame".into())],
                &[(Icon::Target, format!("{} / {}", key(Hot::Prev), key(Hot::Next)), "lesson".into()), (Icon::Exit, "Esc".into(), "menu".into())],
            ] {
                p.spawn(Node { column_gap: px(14), row_gap: px(4), flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|p| for (i, k, what) in hints {
                    p.spawn(Node { column_gap: px(5), align_items: AlignItems::Center, ..default() }).with_children(|p| {
                        icon(p, *i, 14.0, DIM);
                        text(p, k.clone(), 13.0, TEXT);
                        text(p, what.clone(), 13.0, DIM);
                    });
                });
            }
        });
        p.spawn((Node { padding: UiRect::all(px(10)), row_gap: px(3), border_radius: BorderRadius::all(px(6)), width: percent(38), max_width: px(470), ..column() }, BackgroundColor(CLEAR))).with_children(|p| {
            text(p, "Remarks", 14.0, DIM);
            for m in rec.remarks.iter().rev().take(9) {
                remark(p, m.it.kind, m.it.text.clone(), 14.0, if m.attempt == rec.attempt { kind_color(m.it.kind) } else { DIM });
            }
        });
    });
    p.spawn(Node { position_type: PositionType::Absolute, bottom: px(18), width: percent(100), row_gap: px(10), align_items: AlignItems::Center, ..column() }).with_children(|p| {
        if t.waiting {
            p.spawn(Node { column_gap: px(8), align_items: AlignItems::Center, ..default() }).with_children(|p| {
                icon(p, Icon::Hourglass, 20.0, WARN);
                text(p, "Time is stopped: press the lit keys", 18.0, WARN);
            });
        }
        if let Some(r) = t.result.as_ref().filter(|r| r.lesson == t.lesson && !t.coach.engaged()) {
            let ideal = t.ideal.as_ref().and_then(|i| i.report.as_ref()).map(|r| r.outcome).unwrap_or_default();
            let o = &r.outcome;
            let what = match t.coach.goal {
                Goal::Speed => format!("{:.0} u/s (ideal {:.0})", o.speed, ideal.speed),
                Goal::Turn => format!("turned {:.0} deg (ideal {:.0}) at {:.0} u/s (ideal {:.0})", o.turned.abs(), ideal.turned.abs(), o.speed, ideal.speed),
                Goal::Height => format!("{:.0} units up (ideal {:.0}) at {:.0} u/s", o.height, ideal.height, o.speed),
                Goal::Travel => format!("{} laps in a row, travelling at {:.0} u/s (ideal {:.0})", r.laps, o.speed, ideal.speed),
                Goal::Stay => format!("{} laps in a row, each ending {:.0} units from where it began (ideal {:.0}) at {:.0} u/s", r.laps, o.drift, ideal.drift, o.speed),
                Goal::Free => String::new(),
            };
            text(p, format!("{:.0} / 100   {what}   {:.0} ms lost", r.score, r.lost * 1e3), 19.0, if r.passed { GOOD } else { WARN });
        }
        p.spawn((Live::Speed, Text::new(""), TextFont::from_font_size(22.0), TextColor(TEXT)));
        if prefs.mode != Mode::Free {
            if let Some((clean, best, asked)) = t.coach.lap().filter(|_| !t.coach.over()) {
                p.spawn((Node { column_gap: px(8), align_items: AlignItems::Center, padding: UiRect::axes(px(12), px(4)), border_radius: BorderRadius::all(px(6)), ..default() }, BackgroundColor(CLEAR))).with_children(|p| {
                    let color = if asked <= clean { GOOD } else { THEN };
                    icon(p, Icon::Loop, 20.0, color);
                    text(p, format!("{clean} in a row"), 20.0, color);
                    text(p, format!("best {best}, {asked} to pass. Keep going!"), 14.0, DIM);
                });
            }
            let tape = t.coach.tape();
            chain(p, prefs, cfg, &tape, t.coach.at, |i| t.coach.lap_starts(i), |i| t.coach.done.get(i).filter(|_| i > 0).map(|d| verdict(d.verdict, d.lost)));
            if !t.coach.over() {
                prompt(p, prefs, cfg, &tape, t.coach.at, t.coach.ready && t.coach.at > 0, t.coach.at == 0);
            }
        }
        keyboard(p, prefs, cfg);
    });
}

pub(super) fn drill_screen(p: &mut P, t: &Trainer, prefs: &Prefs, cfg: &Config) {
    let Some(d) = &t.drill else { return };
    p.spawn((Node { width: percent(100), height: percent(100), row_gap: px(18), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..column() }, BackgroundColor(BG))).with_children(|p| {
        text(p, format!("{} ({})", t.course.lessons[d.lesson].name, if d.mirror { "right" } else { "left" }), 28.0, TEXT);
        text(p, format!("tempo {}x   streak {}/{STREAK}   round {}", prefs.tempo, t.streak, t.rounds + 1), 15.0, DIM);
        chain(p, prefs, cfg, &d.steps, d.hits.len(), |_| false, |i| d.hits.get(i).map(|h| (if h.ok { GOOD } else { BAD }, if i == 0 { "start".into() } else { format!("{:+.0} ms", (h.gap - h.want) * 1e3) })));
        if !d.over() {
            prompt(p, prefs, cfg, &d.steps, d.hits.len(), false, d.hits.is_empty());
        }
        // The ideal rhythm above, the player's below, on one scale.
        let total = d.gaps.iter().sum::<f32>().max(d.hits.iter().map(|h| h.gap).sum()).max(0.1);
        for (name, gaps, color) in [("ideal", d.gaps.clone(), DIM), ("you", d.hits.iter().map(|h| h.gap).collect(), WARN)] {
            row(p, |p| {
                p.spawn(Node { width: px(50), ..default() }).with_children(|p| text(p, name, 14.0, DIM));
                p.spawn((Node { width: vw(55), height: px(16), ..default() }, BackgroundColor(PANEL))).with_children(|p| {
                    let mut at = 0.0;
                    for (i, g) in gaps.iter().enumerate() {
                        at += g;
                        let c = d.hits.get(i).filter(|_| name == "you").map_or(color, |h| if h.ok { GOOD } else { BAD });
                        p.spawn((Node { position_type: PositionType::Absolute, left: percent(at / total * 99.0), width: px(4), height: percent(100), ..default() }, BackgroundColor(c)));
                    }
                });
            });
        }
        match &d.wrong {
            Some(w) => text(p, w.clone(), 18.0, BAD),
            None if d.over() => text(p, format!("{:.0} %", d.score()), 22.0, if d.passed() { GOOD } else { WARN }),
            None => {}
        }
        keyboard(p, prefs, cfg);
        text(p, "Enter: another move   Esc: menu   let go of every key for the next round", 13.0, DIM);
    });
}

pub(super) fn replay_screen(p: &mut P, t: &Trainer, prefs: &Prefs, cfg: &Config, rec: &Recorder) {
    let r = &t.replay;
    let attempt = rec.frames.get(rec.index(r.t)).map_or(0, |f| f.attempt);
    let span = if r.ideal {
        t.ideal.as_ref().and_then(|i| i.frames.last()).map_or((0.0, 1.0), |f| (0.0, f.now - t.ideal.as_ref().map_or(0.0, |i| i.began())))
    } else if r.all {
        rec.frames.front().zip(rec.frames.back()).map_or((0.0, 1.0), |(a, b)| (a.t, b.t))
    } else {
        rec.span(attempt).unwrap_or((0.0, 1.0))
    };
    let mine = || rec.remarks.iter().filter(|m| !r.ideal && (r.all || m.attempt == attempt));
    p.spawn(Node { justify_content: JustifyContent::SpaceBetween, padding: UiRect::all(px(14)), column_gap: px(12), align_items: AlignItems::FlexStart, ..default() }).with_children(|p| {
        p.spawn((Node { padding: UiRect::all(px(10)), row_gap: px(4), border_radius: BorderRadius::all(px(6)), width: percent(34), max_width: px(350), ..column() }, BackgroundColor(CLEAR))).with_children(|p| {
            title(p, if r.ideal { Icon::Eye } else { Icon::Rewind }, if r.ideal { "IDEAL RUN" } else { "REWIND" });
            p.spawn((Live::Status, Text::new(""), TextFont::from_font_size(13.0), TextColor(DIM)));
            for hint in ["Space: play   Left, Right: one frame", "1 2 3: view   Hold mouse 1: look", "Free camera: fly with the move keys"] {
                text(p, hint, 12.0, DIM);
            }
            for part in [&[(Touch::Jump, "jump"), (Touch::WallJump, "wall jump"), (Touch::Land, "landing"), (Touch::Wall, "wall")][..], &[(Touch::Slide, "slide"), (Touch::Lurch, "lurch"), (Touch::Mantle, "mantle"), (Touch::Zipline, "zipline")]] {
                p.spawn(Node { column_gap: px(10), ..default() }).with_children(|p| for (c, n) in part {
                    text(p, *n, 12.0, touch_color(*c));
                });
            }
        });
        p.spawn((Node { padding: UiRect::all(px(10)), row_gap: px(3), border_radius: BorderRadius::all(px(6)), width: percent(48), max_width: px(520), ..column() }, BackgroundColor(CLEAR))).with_children(|p| {
            text(p, "What happened (click to go there)", 14.0, DIM);
            let all: Vec<_> = mine().collect();
            // The ones around the time shown.
            let near = all.partition_point(|m| m.t <= r.t + 0.01);
            let from = near.saturating_sub(9).min(all.len().saturating_sub(14));
            for (i, m) in all.iter().enumerate().skip(from).take(14) {
                p.spawn((Button, Click(Act::Seek((m.t - 0.15).max(span.0)), false), Node { padding: UiRect::axes(px(6), px(2)), ..default() }, BackgroundColor(IDLE)))
                    .with_children(|p| remark(p, m.it.kind, format!("{:6.2}  {}", m.t - span.0, m.it.text), 13.0, if i + 1 == near { TEXT } else { kind_color(m.it.kind) }));
            }
        });
    });
    p.spawn((Node { position_type: PositionType::Absolute, bottom: px(0), width: percent(100), padding: UiRect::all(px(14)), row_gap: px(8), align_items: AlignItems::Center, ..column() }, BackgroundColor(CLEAR))).with_children(|p| {
        p.spawn(Node { position_type: PositionType::Absolute, left: px(14), bottom: percent(100), margin: UiRect::bottom(px(10)), row_gap: px(6), ..column() }).with_children(|p| {
            p.spawn((Live::Speed, Text::new(""), TextFont::from_font_size(20.0), TextColor(TEXT)));
            keyboard(p, prefs, cfg);
        });
        p.spawn((Button, Bar(span.0, span.1), RelativeCursorPosition::default(), Node { width: percent(92), height: px(22), ..default() }, BackgroundColor(PANEL))).with_children(|p| {
            let place = |x: f32| percent((x - span.0) / (span.1 - span.0).max(1e-3) * 100.0);
            if !r.ideal {
                let frames: Vec<_> = rec.frames.iter().filter(|f| r.all || f.attempt == attempt).collect();
                for f in frames.iter().step_by((frames.len() / 160).max(1)) {
                    p.spawn((Node { position_type: PositionType::Absolute, left: place(f.t), bottom: px(0), width: percent(0.65), height: px(5), ..default() }, BackgroundColor(speed_color(hspeed(&f.pilot)))));
                }
            }
            for m in mine().filter(|m| m.it.kind != Kind::Info) {
                p.spawn((Node { position_type: PositionType::Absolute, left: place(m.t), width: px(3), height: px(15), ..default() }, BackgroundColor(kind_color(m.it.kind))));
            }
            p.spawn((Cursor, Node { position_type: PositionType::Absolute, width: px(3), height: percent(100), ..default() }, BackgroundColor(TEXT)));
        });
        p.spawn(Node { width: percent(100), column_gap: px(8), row_gap: px(6), align_items: AlignItems::Center, justify_content: JustifyContent::Center, flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }).with_children(|p| {
            tool(p, Icon::Back, "frame", Act::Frame(-1), false);
            tool(p, if r.playing { Icon::Pause } else { Icon::Play }, if r.playing { "Pause" } else { "Play" }, Act::Play, true);
            tool(p, Icon::Step, "frame", Act::Frame(1), false);
            tool(p, Icon::Slower, "slower / backwards", Act::Time(-1), false);
            text(p, format!("{:.2}x", r.speed), 15.0, TEXT);
            tool(p, Icon::Faster, "faster", Act::Time(1), false);
            for (v, i, n) in [(View::First, Icon::Eye, "First person"), (View::Third, Icon::Person, "Third person"), (View::Free, Icon::Camera, "Free camera")] {
                tool(p, i, n, Act::View(v), t.view == v);
            }
        });
        p.spawn(Node { width: percent(100), column_gap: px(8), row_gap: px(6), align_items: AlignItems::Center, justify_content: JustifyContent::Center, flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }).with_children(|p| {
            tool(p, Icon::Person, "My run", Act::Source(false), !r.ideal);
            if t.ideal.is_some() {
                tool(p, Icon::Star, "Ideal run", Act::Source(true), r.ideal);
                tool(p, Icon::Ghost, "Ideal ghost", Act::Toggle(Flag::Ghost), prefs.ghost);
            }
            if !r.ideal {
                tool(p, Icon::Clock, if r.all { "Showing everything" } else { "Showing this attempt" }, Act::All(!r.all), false);
                tool(p, Icon::Run, "Play on from here", Act::TakeOver, false);
            }
            tool(p, Icon::Target, "Back to practice", Act::Start, true);
        });
    });
}
