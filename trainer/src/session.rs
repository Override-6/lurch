//! A practice, from reset to result: the lesson under way, the coach fed each command, time
//! stopped until the right key, the key drill's rounds, and the rewind. The shell says what the
//! player's keys are and how long a frame took; this says what comes of it.

use std::sync::Arc;

use lurch::sim::input::{Keys, DOWN, IMPULSE_DOWN};
use lurch::sim::pilot::Pilot;
use lurch::sim::setup::UserCmd;
use lurch::sim::Settings;
use lurch::world::World;

use crate::course::{FLOOR, START};
use crate::coach::{names, Coach, Report};
use crate::drill::{Drill, STREAK};
use crate::ideal::{self, Ideal};
use crate::lesson::{Lesson, Step, DIRS, DUCK, JUMP, USE};
use crate::recorder::{Mark, Recorder};
use crate::remarks::{Kind, Remark, Watcher};
use crate::Course;

/// Real seconds before an attempt over, or failed, starts again.
const RETRY: f32 = 2.0;
const RETRY_FAILED: f32 = 0.8;
/// A loop is over this far from the end of the floor.
const EDGE: f32 = 512.0;

/// The speeds the two buttons go through, from stopped to the game's own.
pub const SPEEDS: [f32; 9] = [0.0, 0.05, 0.1, 0.2, 0.3, 0.4, 0.5, 0.75, 1.0];

/// The speed after `now`, one up or down; below nothing the same ones run backwards.
pub fn next_speed(now: f32, by: i32) -> f32 {
    let n = SPEEDS.len() as i32 - 1;
    let i = SPEEDS.iter().position(|s| now.abs() <= s + 1e-3).map_or(n, |i| i as i32) * if now < 0.0 { -1 } else { 1 };
    let i = (i + by).clamp(-n, n);
    SPEEDS[i.unsigned_abs() as usize] * i.signum() as f32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Move as you like: only the movement is remarked on.
    Free,
    /// Every key of the chain is checked.
    Check,
    /// Time stops at each input until the right key is pressed.
    Freeze,
}

/// How the player wants to practise.
#[derive(Clone, Debug, PartialEq)]
pub struct Rules {
    pub fps: u32,
    pub mode: Mode,
    pub fail_fast: bool,
    pub auto_retry: bool,
    pub mirror: bool,
    /// Windows are this much longer.
    pub leeway: f32,
    /// The drill's, 1 as in the game.
    pub tempo: f32,
}

impl Default for Rules {
    fn default() -> Self {
        Rules { fps: 144, mode: Mode::Check, fail_fast: false, auto_retry: true, mirror: false, leeway: 1.5, tempo: 0.5 }
    }
}

impl Rules {
    pub fn frametime(&self) -> f32 {
        1.0 / self.fps as f32
    }
}

/// Where the rewind is.
#[derive(Clone, Debug)]
pub struct Replay {
    /// The ideal run, not the player's.
    pub ideal: bool,
    /// The whole recording, not the last attempt alone.
    pub all: bool,
    pub t: f32,
    pub playing: bool,
    /// Below nothing it runs backwards.
    pub speed: f32,
    shown: Option<usize>,
}

/// A recorded command, the state it left and the simulation's clock then.
pub type Shot<'a> = (&'a UserCmd, &'a Pilot, f32);

pub struct Session {
    pub course: Arc<Course>,
    pub lesson: usize,
    pub coach: Coach,
    pub ideal: Option<Arc<Ideal>>,
    /// Simulation time against real time, 0 to 1.
    pub scale: f32,
    /// Time is stopped at an input, waiting for its key.
    pub waiting: bool,
    /// Real time at which the attempt starts over.
    pub restart: Option<f32>,
    /// The last attempt over.
    pub result: Option<Report>,
    pub drill: Option<Drill>,
    pub streak: u32,
    pub rounds: u32,
    pub replay: Replay,
    /// Where the player stood after the last two commands.
    pub places: [[f32; 3]; 2],
    watcher: Watcher,
    ideal_for: Option<(usize, bool, u32)>,
    frozen: Option<Keys>,
    /// The wrong keys already remarked on while time is stopped.
    told: u32,
    drill_old: u32,
    drill_next: Option<f32>,
    prev: Option<Pilot>,
    dice: u64,
}

impl Session {
    pub fn new(course: Arc<Course>, lesson: usize, rules: &Rules, seed: u64) -> Session {
        let coach = Coach::new(lesson, &course.lessons[lesson], rules.mirror, START, 0.0);
        Session {
            course,
            lesson,
            coach,
            ideal: None,
            scale: 1.0,
            waiting: false,
            restart: None,
            result: None,
            drill: None,
            streak: 0,
            rounds: 0,
            replay: Replay { ideal: false, all: false, t: 0.0, playing: false, speed: 0.25, shown: None },
            places: [[0.0; 3]; 2],
            watcher: Watcher::default(),
            ideal_for: None,
            frozen: None,
            told: 0,
            drill_old: 0,
            drill_next: None,
            prev: None,
            dice: seed | 1,
        }
    }

    pub fn lesson(&self) -> &Lesson {
        &self.course.lessons[self.lesson]
    }

    /// The lesson so many before or after this one, round the ends.
    pub fn neighbour(&self, by: isize) -> usize {
        (self.lesson as isize + by).rem_euclid(self.course.lessons.len() as isize) as usize
    }

    /// The ideal run for what is being practised, worked out again when that changes.
    pub fn refresh(&mut self, rules: &Rules, s: &Settings) {
        let want = Some((self.lesson, rules.mirror, rules.fps));
        if self.ideal_for != want {
            self.ideal_for = want;
            self.ideal = (!self.lesson().free()).then(|| Arc::new(ideal::run(&self.course, self.lesson, rules.mirror, rules.fps as f32, s)));
        }
    }

    /// A new attempt at `lesson`, by `pilot` where it stands.
    pub fn begin(&mut self, lesson: usize, pilot: &Pilot, now: f32, rules: &Rules, s: &Settings, rec: &mut Recorder) {
        self.lesson = lesson;
        self.refresh(rules, s);
        self.coach = Coach::new(lesson, &self.course.lessons[lesson], rules.mirror, START, now);
        self.coach.leeway = rules.leeway;
        self.coach.strict = rules.fail_fast && rules.mode == Mode::Freeze;
        if rules.mode == Mode::Free {
            self.coach.stop();
        }
        self.watcher = Watcher::default();
        self.prev = Some(pilot.clone());
        self.places = [pilot.origin; 2];
        self.restart = None;
        self.release();
        rec.attempt += 1;
    }

    /// Time is no longer stopped at an input.
    pub fn release(&mut self) {
        (self.waiting, self.frozen, self.told) = (false, None, 0);
    }

    /// Whether time stands still this frame. In `Mode::Freeze` it does from an input's moment
    /// until `keys` answer it; what was tried in between never reaches the simulation.
    /// `last` is the last command's buttons, `real` the player's clock. With `fail_fast`, any key
    /// or notch of the wheel not asked for ends the attempt.
    #[allow(clippy::too_many_arguments)] // everything the wait depends on
    pub fn hold(&mut self, keys: &mut Keys, last: u32, real: f32, rules: &Rules, pilot: &Pilot, now: f32, rec: &mut Recorder) -> bool {
        let mut wait = false;
        // Between two taps of one input time runs on, as the finger does.
        let tapping = self.coach.count > 0 && last & self.coach.step().map_or(0, |s| s.tap) != 0;
        let due = self.restart.is_none() && (self.coach.engaged() || self.coach.at == 1) && self.coach.ready && !tapping;
        if let Some(step) = self.coach.step().filter(|_| rules.mode == Mode::Freeze && due).cloned() {
            let then = *self.frozen.get_or_insert(*keys);
            let wanted = step.keys | step.tap;
            let pressed = |k: u32| keys.state(k) & IMPULSE_DOWN != 0;
            // Held already and pressed again, as by the wheel, is a press too many.
            let again = |k: u32| self.coach.strict && step.tap & k == 0 && then.state(k) & DOWN != 0 && pressed(k) && keys.state(k) & DOWN == 0;
            let asked = DIRS | JUMP | USE | if self.coach.strict { DUCK } else { 0 };
            let stray = bits().filter(|&k| asked & k != 0 && (wanted & k == 0 && pressed(k) && then.state(k) & DOWN == 0 || again(k))).fold(0, |m, k| m | k);
            if stray & !self.told != 0 {
                self.told |= stray;
                let text = format!("pressed {}, wanted {}: {}", names(stray), names(wanted), step.say);
                rec.remarks.push_back(Mark { t: rec.t, attempt: rec.attempt, it: Remark::new(Kind::Wrong, now, pilot, 0.0, text) });
                if self.coach.strict {
                    (self.coach.failed, self.restart) = (true, Some(real + RETRY_FAILED));
                }
            }
            if answered(&step, keys) && self.restart.is_none() {
                *keys = thaw(&then, keys, wanted);
            } else {
                wait = true;
                // A wrong key let go again leaves nothing behind.
                *keys = thaw(&then, keys, 0);
            }
        }
        if !wait {
            (self.frozen, self.told) = (None, 0);
        }
        self.waiting = wait;
        wait || self.restart.is_some() && self.coach.failed && rules.fail_fast
    }

    /// A command that ran, and what it left; `after` is the simulation's clock then and `real`
    /// the player's. Says so when the attempt is over with a score that counts.
    #[allow(clippy::too_many_arguments)] // everything one command touches
    pub fn command(&mut self, cmd: &UserCmd, pilot: &Pilot, after: f32, real: f32, rules: &Rules, s: &Settings, map: &mut World, rec: &mut Recorder) -> Option<f32> {
        let before = self.prev.take().unwrap_or_else(|| pilot.clone());
        let now = after - cmd.frametime;
        let (mut remarks, mut contacts) = (Vec::new(), Vec::new());
        // On the first command nothing has said yet whether the first input is due.
        self.coach.before(&before, s, cmd, now, map);
        let step = self.coach.at;
        self.coach.after(&before, pilot, cmd, now, &mut remarks);
        self.watcher.follow(&before, pilot, cmd, s, now, &mut remarks, &mut contacts);
        self.coach.before(pilot, s, cmd, after, map);
        rec.push(*cmd, pilot.clone(), after, step, remarks, contacts);
        self.places = [self.places[1], pilot.origin];
        self.prev = Some(pilot.clone());
        if FLOOR - EDGE < pilot.origin[0].abs().max(pilot.origin[1].abs()) {
            self.coach.close(after);
        }
        let mut scored = None;
        if let Some(mut r) = self.coach.report.take() {
            let best = self.ideal.as_ref().and_then(|i| i.report.as_ref()).map(|r| r.outcome);
            r.mark(&self.coach.steps, self.coach.goal, self.coach.asked(), best.as_ref(), rules.leeway);
            // Slowed or stopped time is practice, not a score.
            scored = (self.scale == 1.0 && rules.mode == Mode::Check).then_some(r.score);
            if rules.auto_retry && self.restart.is_none() {
                self.restart = Some(real + RETRY);
            }
            self.result = Some(r);
        }
        if rules.fail_fast && self.coach.failed && (self.coach.engaged() || self.coach.strict) && self.restart.is_none() {
            self.restart = Some(real + RETRY_FAILED);
        }
        scored
    }

    /// Whether the attempt starts over now, by the player's clock.
    pub fn again(&mut self, real: f32) -> bool {
        let due = self.restart.is_some_and(|at| at <= real);
        if due {
            self.restart = None;
        }
        due
    }

    /// The ideal run's frame at so long after its start.
    pub fn ideal_at(&self, t: f32) -> Option<&ideal::Frame> {
        let i = self.ideal.as_ref()?;
        i.frames.get(i.frames.partition_point(|f| f.now - i.began() <= t + 1e-5).saturating_sub(1))
    }

    fn roll(&mut self, n: usize) -> usize {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 7;
        self.dice ^= self.dice << 17;
        (self.dice % n.max(1) as u64) as usize
    }

    /// The first round of a key drill, on the lesson picked.
    pub fn drill_start(&mut self, rules: &Rules, s: &Settings) {
        (self.drill, self.streak, self.rounds) = (None, 0, 0);
        self.deal(rules, s, false);
    }

    /// The next key drill: a new round of the same, or another move and side at random.
    pub fn deal(&mut self, rules: &Rules, s: &Settings, other: bool) {
        let (mut i, mut mirror) = self.drill.as_ref().map_or((self.lesson, rules.mirror), |d| (d.lesson, d.mirror));
        if other || self.course.lessons[i].steps.is_empty() {
            let hard: Vec<usize> = self.course.lessons.iter().enumerate().filter(|(k, l)| *k != i && l.steps.len() + l.cycle.len() > 3 && !l.tier.starts_with('1')).map(|(k, _)| k).collect();
            if let Some(&k) = hard.get(self.roll(hard.len())) {
                i = k;
            }
            mirror = self.roll(2) == 1;
            self.streak = 0;
        }
        let run = ideal::run(&self.course, i, mirror, rules.fps as f32, s);
        let at: Vec<f32> = run.report.iter().flat_map(|r| r.done.iter().map(|d| d.at)).collect();
        if !at.is_empty() && at.len() == run.steps.len() {
            self.drill = Some(Drill::new(i, mirror, &run.steps, &at, rules.tempo, rules.frametime(), rules.leeway));
        }
        self.drill_next = None;
    }

    /// One frame of the key drill, with the buttons as they are at `real`.
    pub fn drill_frame(&mut self, buttons: Option<u32>, real: f32, rules: &Rules, s: &Settings) {
        let old = self.drill_old;
        let buttons = buttons.unwrap_or(old);
        self.drill_old = buttons;
        let Some(d) = self.drill.as_mut() else { return };
        let was = d.over();
        d.feed(buttons, old, real);
        if d.over() && !was {
            self.rounds += 1;
            self.streak = if d.passed() { self.streak + 1 } else { 0 };
            self.drill_next = Some(real + if d.passed() { 0.9 } else { 1.8 });
        }
        // The next round waits until the keys are let go.
        if self.drill_next.is_some_and(|at| at <= real) && buttons & (DIRS | JUMP | DUCK | USE) == 0 {
            self.deal(rules, s, STREAK <= self.streak);
        }
    }

    /// The rewind, from the start of the last attempt worth one. False with nothing recorded.
    pub fn rewind(&mut self, rec: &Recorder) -> bool {
        let Some(last) = rec.frames.back().map(|r| r.attempt) else { return false };
        let span = rec.span(last).filter(|s| 0.5 < s.1 - s.0).or_else(|| rec.span(last.saturating_sub(1))).or_else(|| rec.span(last));
        self.replay = Replay { ideal: false, t: span.map_or(0.0, |s| s.0), playing: true, shown: None, ..self.replay };
        true
    }

    /// The rewind running backwards from where the player is now. False with nothing behind.
    pub fn back(&mut self, rec: &Recorder) -> bool {
        let any = rec.frames.back().is_some_and(|r| r.attempt == rec.attempt);
        if any {
            self.replay = Replay { ideal: false, t: rec.t, playing: true, speed: next_speed(0.0, -1), shown: None, ..self.replay };
        }
        any
    }

    /// The ideal run from its start. False where there is none.
    pub fn demo(&mut self) -> bool {
        if self.ideal.is_some() {
            self.replay = Replay { ideal: true, t: 0.0, playing: true, shown: None, ..self.replay };
        }
        self.ideal.is_some()
    }

    /// Shows the ideal run, or the player's own again.
    pub fn source(&mut self, ideal: bool, rec: &Recorder) {
        let ideal = ideal && self.ideal.is_some();
        let t = if ideal { 0.0 } else { rec.frames.back().and_then(|r| rec.span(r.attempt)).map_or(0.0, |s| s.0) };
        self.replay = Replay { ideal, t, shown: None, ..self.replay };
    }

    pub fn replay_speed(&mut self, by: i32) {
        self.replay.speed = next_speed(self.replay.speed, by);
        self.replay.playing = self.replay.speed != 0.0;
    }

    /// Plays or stops; played to the end it starts over.
    pub fn play(&mut self, rec: &Recorder) {
        self.replay.playing = !self.replay.playing;
        if self.replay.speed == 0.0 {
            self.replay.speed = 0.25;
        }
        let times = self.times(rec);
        if let (true, Some(&a), Some(&z)) = (self.replay.playing, times.first(), times.last()) {
            if self.replay.speed > 0.0 && z <= self.replay.t + 1e-4 {
                self.replay.t = a;
            } else if self.replay.speed < 0.0 && self.replay.t <= a + 1e-4 {
                self.replay.t = z;
            }
        }
    }

    pub fn step_frame(&mut self, by: i32, rec: &Recorder) {
        self.replay.playing = false;
        let times = self.times(rec);
        let i = times.partition_point(|x| *x <= self.replay.t + 1e-5) as i32 - 1;
        if let Some(x) = times.get((i + by).clamp(0, times.len().max(1) as i32 - 1) as usize) {
            self.replay.t = *x;
        }
    }

    pub fn seek(&mut self, t: f32) {
        (self.replay.t, self.replay.shown) = (t, None);
    }

    /// The times of the frames being replayed.
    pub fn times(&self, rec: &Recorder) -> Vec<f32> {
        if self.replay.ideal {
            let Some(i) = &self.ideal else { return Vec::new() };
            return i.frames.iter().map(|f| f.now - i.began()).collect();
        }
        let attempt = rec.frames.get(rec.index(self.replay.t)).map(|r| r.attempt);
        rec.frames.iter().filter(|r| self.replay.all || Some(r.attempt) == attempt).map(|r| r.t).collect()
    }

    /// The `i`-th frame of what is replayed.
    pub fn shot<'a>(&'a self, i: usize, rec: &'a Recorder) -> Option<Shot<'a>> {
        if self.replay.ideal {
            self.ideal.as_ref()?.frames.get(i).map(|f| (&f.cmd, &f.pilot, f.now))
        } else {
            rec.frames.get(i).map(|r| (&r.cmd, &r.pilot, r.now))
        }
    }

    /// `dt` real seconds of the rewind: the frames passed since the last call, the last of them
    /// the one to show. None with nothing to show.
    pub fn replay_frame(&mut self, dt: f32, rec: &Recorder) -> Option<std::ops::RangeInclusive<usize>> {
        let times = self.times(rec);
        let (first, last) = (*times.first()?, *times.last()?);
        if self.replay.playing {
            self.replay.t += dt * self.replay.speed;
            if !(first..=last).contains(&self.replay.t) {
                self.replay.playing = false;
            }
        }
        self.replay.t = self.replay.t.clamp(first, last);
        let i = if self.replay.ideal { times.partition_point(|x| *x <= self.replay.t + 1e-5).saturating_sub(1) } else { rec.index(self.replay.t) };
        let from = match self.replay.shown.replace(i) {
            Some(s) if s < i && i - s < 32 => s + 1,
            Some(s) if s == i => i + 1,
            _ => i,
        };
        #[allow(clippy::reversed_empty_ranges)] // nothing new to show is an empty range ending at `i`
        Some(from..=i)
    }

    /// Goes on by hand from the frame shown, with time stopped: the command and state to go on
    /// from. The attempt is not judged any more.
    pub fn take_over(&mut self, rec: &mut Recorder) -> Option<(UserCmd, Pilot, f32)> {
        if self.replay.ideal {
            return None;
        }
        let r = rec.frames.get(rec.index(self.replay.t))?.clone();
        rec.attempt += 1;
        self.coach.stop();
        (self.prev, self.scale, self.restart) = (Some(r.pilot.clone()), 0.0, None);
        Some((r.cmd, r.pilot, r.now))
    }
}

fn bits() -> impl Iterator<Item = u32> {
    (0..32).map(|i| 1u32 << i)
}

/// The input due is in, by the keys as they are now.
fn answered(step: &Step, keys: &Keys) -> bool {
    let down = |of: u32| bits().filter(|b| of & b != 0 && keys.state(*b) & DOWN != 0).fold(0, |m, b| m | b);
    let tapped = bits().any(|b| step.tap & b != 0 && keys.state(b) & IMPULSE_DOWN != 0);
    let duck = step.keys & DUCK == 0 || down(DUCK) != 0;
    duck && down(DIRS & !step.tap) == step.keys & DIRS && (step.tap == 0 || tapped)
}

/// The keys as they were when time stopped, with only what is held now and the taps asked for.
fn thaw(then: &Keys, now: &Keys, wanted: u32) -> Keys {
    let mut k = *then;
    for bit in bits() {
        let (was, is) = (then.state(bit) & DOWN != 0, now.state(bit) & DOWN != 0);
        let tapped = now.state(bit) & IMPULSE_DOWN != 0 && wanted & bit != 0;
        if was && (!is || tapped) {
            k.release(bit);
        }
        if is && !was || tapped {
            k.press(bit);
        }
        if !is {
            k.release(bit);
        }
    }
    k
}
