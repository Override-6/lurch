//! The perfect player: gives each input of a lesson on the very command it is due. Its run is
//! what an attempt is compared with, and what the ideal demo shows. It plays the simulation at
//! the frame rate asked for, since what is possible depends on it.

use lurch::sim::buttons::IN_SPEED;
use lurch::sim::pilot::{self, Clock, Pilot};
use lurch::sim::setup::{command_seed, UserCmd};
use lurch::sim::Settings;

use crate::course::START;
use crate::coach::{Coach, Report};
use crate::lesson::{Step, When, A, D, JUMP, S, W};
use crate::remarks::Remark;
use crate::{wrap, Course};

const LONGEST: f32 = 20.0;

#[derive(Clone, Debug)]
pub struct Frame {
    pub cmd: UserCmd,
    pub pilot: Pilot,
    pub now: f32,
    /// The step under way when the command ran.
    pub step: usize,
}

#[derive(Clone, Debug)]
pub struct Ideal {
    pub frames: Vec<Frame>,
    pub report: Option<Report>,
    /// The inputs it gave.
    pub steps: Vec<Step>,
    pub remarks: Vec<Remark>,
}

impl Ideal {
    pub fn began(&self) -> f32 {
        self.frames.first().map_or(0.0, |f| f.now)
    }
}

pub fn axes(buttons: u32) -> (f32, f32) {
    let on = |b: u32| (buttons & b != 0) as i32 as f32;
    (on(W) - on(S), on(D) - on(A))
}

pub fn run(course: &Course, i: usize, mirror: bool, fps: f32, s: &Settings) -> Ideal {
    let ft = 1.0 / fps;
    let l = &course.lessons[i];
    let (spawn, map) = (START, &mut course.map(i).world());
    let mut p = pilot::standing(s, spawn, 0.0, 0);
    let mut clock = Clock::default();
    let mut coach = Coach::new(i, l, mirror, spawn, clock.now());
    coach.only_what_is_asked();
    let (mut frames, mut remarks) = (Vec::new(), Vec::new());
    let (mut yaw, mut goal_yaw, mut held, mut tapping) = (0.0f32, 0.0f32, 0u32, false);
    for n in 1..(LONGEST * fps) as u32 {
        let now = clock.now();
        let make = |buttons: u32, yaw: f32| {
            let (forward, side) = axes(buttons);
            UserCmd { command_number: n, angles: [0.0, yaw, 0.0], forward, side, up: 0.0, buttons: buttons | IN_SPEED, frametime: ft, random_seed: command_seed(n) }
        };
        coach.before(&p, s, &make(held, yaw), now, map);
        let mut buttons = held;
        let at = coach.at;
        if let Some(step) = coach.step() {
            let turning = step.count > 1 || matches!(step.when, When::After(t) if 0.3 < t);
            if coach.ready || turning {
                goal_yaw = step.yaw;
            }
            if coach.ready {
                held = step.keys;
                buttons = held;
                // A tap is down for one command and up for the next.
                if step.tap != 0 && !tapping {
                    buttons |= step.tap;
                }
                tapping = !tapping && step.tap != 0;
            } else {
                tapping = false;
            }
        } else {
            tapping = false;
            buttons &= !JUMP;
        }
        let d = wrap(goal_yaw - yaw);
        yaw = wrap(yaw + d.clamp(-l.turn * ft, l.turn * ft));
        let cmd = make(buttons, yaw);
        let before = p.clone();
        p.step(s, &cmd, now, map);
        coach.after(&before, &p, &cmd, now, &mut remarks);
        clock.advance(ft);
        frames.push(Frame { cmd, pilot: p.clone(), now: clock.now(), step: at });
        if coach.over() {
            break;
        }
    }
    let mut report = coach.report.clone();
    if let Some(r) = &mut report {
        let own = r.outcome;
        r.mark(&coach.steps, coach.goal, coach.asked(), Some(&own), 1.0);
    }
    Ideal { frames, report, steps: coach.steps, remarks }
}
