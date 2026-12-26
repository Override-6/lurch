//! `--easy-glide`: jump held through a mantle superglides off its end, at any frame rate.

use lurch::sim::buttons::*;
use lurch::sim::cue::Cue;
use lurch::sim::input::Keys;
use lurch::sim::mantle::MOVETYPE_TRAVERSE;
use lurch::sim::pilot::{self, Clock, Pilot};
use lurch::sim::setup::{command_seed, UserCmd};
use lurch::world::World;
use lurch_trainer::glide::Glide;

/// A block to climb, `high` up and as deep as `deep`.
fn block(high: f32, deep: f32) -> World {
    let (x0, x1, y, z) = (0.0, deep, 400.0, -400.0);
    let quad = |a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3]| [[a, b, c], [a, c, d]];
    let mut tris = Vec::new();
    tris.extend(quad([-2000.0, -y, 0.0], [x0, -y, 0.0], [x0, y, 0.0], [-2000.0, y, 0.0]));
    tris.extend(quad([x0, -y, high], [x1, -y, high], [x1, y, high], [x0, y, high]));
    tris.extend(quad([x0, -y, z], [x0, y, z], [x0, y, high], [x0, -y, high]));
    tris.extend(quad([x1, -y, 0.0], [3000.0, -y, 0.0], [3000.0, y, 0.0], [x1, y, 0.0]));
    World::from_tris(tris)
}

struct Done {
    glided: Option<[f32; 2]>,
    /// The speed 0.4 s later, still in the air.
    kept: f32,
    mantled: bool,
}

/// Runs at the block and jumps at it, then holds jump from the moment it mantles; `ago` is how
/// long before that the last slide boost was.
fn climb(high: f32, frame: impl Fn(u32) -> f32, help: bool, ago: f32) -> Done {
    let (mut map, s) = (block(high, 400.0), pilot::settings());
    let (mut p, mut clock, mut keys, mut last, mut glide) = (Pilot::new([-300.0, 0.0, 0.05]), Clock::default(), Keys::default(), UserCmd::default(), Glide::default());
    let (mut out, mut jumped, mut held) = (Done { glided: None, kept: 0.0, mantled: false }, false, false);
    let mut left = 0.0;
    keys.press(IN_FORWARD);
    for n in 1..2000u32 {
        let mantling = p.player.movetype == MOVETYPE_TRAVERSE;
        if !jumped && -90.0 < p.origin[0] {
            keys.press(IN_JUMP);
            jumped = true;
        } else if mantling && !held {
            (held, out.mantled) = (true, true);
            p.player.slide_start = clock.now() - ago;
            keys.release(IN_JUMP);
            keys.press(IN_JUMP);
        }
        let mut cmd = UserCmd { command_number: n, frametime: frame(n), random_seed: command_seed(n), ..Default::default() };
        keys.fill(&mut cmd, Some((&p.player, &last)));
        if help {
            let down = keys.state(IN_JUMP) & lurch::sim::input::DOWN != 0;
            glide.help(&p, &s, &mut cmd, clock.now(), down, &mut map);
        }
        p.step(&s, &cmd, clock.now(), &mut map);
        if out.mantled && out.glided.is_none() && p.cues.iter().any(|c| matches!(c, Cue::SlideBoost)) {
            out.glided = Some([p.velocity[0].hypot(p.velocity[1]), p.velocity[2]]);
            left = 0.4;
        }
        if out.glided.is_some() {
            left -= cmd.frametime;
            out.kept = p.velocity[0].hypot(p.velocity[1]);
            if left < 0.0 || p.player.ground.is_some() {
                break;
            }
        }
        p.cues.clear();
        clock.advance(cmd.frametime);
        last = cmd;
        if out.mantled && out.glided.is_none() && !mantling && p.player.ground.is_some() && 100.0 < p.origin[0] {
            break;
        }
    }
    out
}

const HEIGHTS: [f32; 5] = [60.0, 80.0, 100.0, 130.0, 170.0];

#[test]
fn jump_held_through_a_mantle_superglides_at_any_frame_rate() {
    type Frame = fn(u32) -> f32;
    let rates: [(&str, Frame); 5] = [("60", |_| 1.0 / 60.0), ("140", |_| 1.0 / 140.0), ("240", |_| 1.0 / 240.0), ("300", |_| 1.0 / 300.0), ("uneven", |n| 1.0 / [90.0, 140.0, 200.0, 75.0, 240.0][n as usize * 7 % 5])];
    let (mut tried, mut slow) = (0, Vec::new());
    for high in HEIGHTS {
        for (name, frame) in rates {
            let d = climb(high, frame, true, 5.0);
            tried += u32::from(d.mantled);
            if d.mantled && (d.kept < 450.0 || d.glided.is_none_or(|[v, up]| v < 459.0 || up < 250.0)) {
                slow.push((high, name, d.glided, d.kept));
            }
        }
    }
    println!("{tried} mantles; not perfect: {slow:?}");
    assert!(20 <= tried && slow.is_empty());
}

#[test]
fn it_does_nothing_without_the_flag_or_before_the_boost_is_back() {
    for high in HEIGHTS {
        let frame = |_| 1.0 / 140.0;
        assert!(climb(high, frame, false, 5.0).glided.is_none(), "held jump alone does not superglide");
        assert!(climb(high, frame, true, 0.5).glided.is_none(), "no boost, no superglide");
    }
}
