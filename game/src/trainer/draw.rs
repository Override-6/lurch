//! What the trainer draws in the world: the way the attempt went, coloured by its speed, where
//! the player touched the world, where it went wrong, and which way to look.

use bevy::prelude::*;
use lurch_trainer::coach::hspeed;
use lurch_trainer::remarks::Touch;

use super::play::{Tape, Screen, Trainer, View};
use super::prefs::Prefs;
use crate::convert::{dir, pos, INCH};
use crate::sim::Sim;
use crate::Frame;

pub struct DrawPlugin;

impl Plugin for DrawPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, |mut store: ResMut<GizmoConfigStore>| store.config_mut::<DefaultGizmoConfigGroup>().0.line.width = 3.0)
            .add_systems(Update, draw.in_set(Frame::View));
    }
}

/// Slow is red, sprint speed yellow, a slide jump's speed green, faster blue.
pub fn speed_color(v: f32) -> Color {
    let stops = [(0.0, [0.9, 0.15, 0.15]), (200.0, [0.95, 0.4, 0.1]), (299.0, [0.95, 0.85, 0.2]), (400.0, [0.2, 0.85, 0.35]), (550.0, [0.25, 0.6, 1.0])];
    let i = stops.partition_point(|s| s.0 <= v).clamp(1, stops.len() - 1);
    let ((a, ca), (b, cb)) = (stops[i - 1], stops[i]);
    let k = ((v - a) / (b - a)).clamp(0.0, 1.0);
    Color::srgb(ca[0] + (cb[0] - ca[0]) * k, ca[1] + (cb[1] - ca[1]) * k, ca[2] + (cb[2] - ca[2]) * k)
}

pub fn touch_color(t: Touch) -> Color {
    match t {
        Touch::Jump => Color::srgb(0.3, 1.0, 0.4),
        Touch::WallJump => Color::srgb(0.2, 0.9, 1.0),
        Touch::Land => Color::srgb(1.0, 0.65, 0.2),
        Touch::Wall => Color::srgb(0.7, 0.5, 1.0),
        Touch::Slide => Color::srgb(1.0, 0.95, 0.3),
        Touch::Mantle => Color::srgb(0.9, 0.4, 0.9),
        Touch::Lurch => Color::srgb(1.0, 1.0, 1.0),
        Touch::Zipline => Color::srgb(0.4, 0.6, 1.0),
    }
}

fn draw(mut g: Gizmos, t: Res<Trainer>, prefs: Res<Prefs>, rec: Res<Tape>, sim: Res<Sim>) {
    let replay = t.screen == Screen::Replay;
    let up = Vec3::Y * 0.05;
    if let Some(ideal) = t.ideal.as_ref().filter(|_| replay || prefs.ghost && t.screen == Screen::Play) {
        let color = if replay && t.replay.ideal { None } else { Some(Color::srgba(1.0, 1.0, 1.0, 0.35)) };
        g.linestrip_gradient(ideal.frames.iter().map(|f| (pos(f.pilot.origin) + up, color.unwrap_or_else(|| speed_color(hspeed(&f.pilot))))));
    }
    if t.screen == Screen::Play
        && let Some(step) = t.coach.step().filter(|s| s.yaw != 0.0)
    {
        let from = pos(sim.pilot.origin) + up;
        let a = step.yaw.to_radians();
        g.arrow(from, from + dir([a.cos(), a.sin(), 0.0]) * 3.0, Color::srgb(1.0, 0.8, 0.2));
    }
    if replay && t.replay.ideal {
        return body(&mut g, &t, &sim);
    }
    let last = rec.frames.back().map_or(0, |r| r.attempt);
    let of = if replay {
        rec.frames.get(rec.index(t.replay.t)).map_or(last, |r| r.attempt)
    } else if prefs.trail && t.screen == Screen::Play {
        // The attempt before this one, to run beside.
        rec.attempt.saturating_sub(1)
    } else {
        return;
    };
    let all = replay && t.replay.all;
    let mut from = 0;
    let frames: Vec<_> = rec.frames.iter().filter(|r| all || r.attempt == of).collect();
    while from < frames.len() {
        let to = from + frames[from..].partition_point(|r| r.attempt == frames[from].attempt);
        g.linestrip_gradient(frames[from..to].iter().map(|r| (pos(r.pilot.origin) + up, speed_color(hspeed(&r.pilot)))));
        from = to;
    }
    for c in rec.contacts.iter().filter(|c| all || c.attempt == of) {
        let (at, color) = (pos(c.it.place) + up, touch_color(c.it.touch));
        g.sphere(at, 0.12, color);
        if replay {
            g.arrow(at, at + dir(c.it.normal) * 0.6, color);
        }
    }
    for m in rec.remarks.iter().filter(|m| m.it.kind.bad() && (all || m.attempt == of)) {
        let at = pos(m.it.place) + up;
        let d = 0.25;
        for v in [Vec3::new(d, d, d), Vec3::new(-d, d, d), Vec3::new(d, d, -d), Vec3::new(-d, d, -d)] {
            g.line(at - v, at + v, Color::srgb(1.0, 0.1, 0.1));
        }
    }
    if replay {
        body(&mut g, &t, &sim);
    }
}

/// The hull, where the run is heading and where the view looks.
fn body(g: &mut Gizmos, t: &Trainer, sim: &Sim) {
    if t.view == View::First {
        return;
    }
    let p = &sim.pilot;
    let hi = if p.player.ducked() { p.player.hull_duck_max } else { p.player.hull_max };
    let (r, h) = (hi[0] * INCH, hi[2] * INCH);
    let at = pos(p.origin);
    let grey = Color::srgba(1.0, 1.0, 1.0, 0.5);
    for y in [r, h - r] {
        g.circle(Isometry3d::new(at + Vec3::Y * y, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)), r, grey);
    }
    for s in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
        g.line(at + s * r + Vec3::Y * r, at + s * r + Vec3::Y * (h - r), grey);
    }
    let v = p.velocity;
    let mid = at + Vec3::Y * h * 0.5;
    g.arrow(mid, mid + dir([v[0], v[1], 0.0]) * 0.006, speed_color(hspeed(p)));
    let (f, _, _) = lurch::sim::math::angle_vectors(p.player.view_angles);
    let eye = at + Vec3::Y * h * 0.9;
    g.arrow(eye, eye + dir(f) * 1.2, Color::srgb(1.0, 0.8, 0.2));
}
