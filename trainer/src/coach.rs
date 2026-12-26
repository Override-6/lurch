//! Follows the player through a lesson's chain, one command at a time: says which input is due
//! and when, grades how early or late it came, and once the move is over compares it with the
//! ideal run. The tests and the ideal run drive the very same code.

use lurch::sim::cue::Cue;
use lurch::sim::mantle::MOVETYPE_TRAVERSE;
use lurch::sim::math::is_world_up;
use lurch::sim::pilot::Pilot;
use lurch::sim::setup::UserCmd;
use lurch::sim::Settings;

use crate::lesson::{Goal, Lesson, Step, When, A, D, DIRS, DUCK, JUMP, S, USE, W};
use crate::remarks::{Kind, Remark};
use lurch::world::World;

/// After the last input the move is watched this long at most, or until the floor.
const SETTLE: f32 = 1.2;
/// The turn is the move's own: what the run still turns this long after the last input is not.
const TURNED: f32 = 0.2;
/// A chain nobody goes on with is given up after this long past an input's window.
const ABANDON: f32 = 1.5;
/// An input whose moment has not come by then, as a slide that never started, will not come.
const NEVER: f32 = 4.0;
/// An input this close to its moment is perfect.
const PERFECT: f32 = 0.012;

pub fn hspeed(p: &Pilot) -> f32 {
    p.velocity[0].hypot(p.velocity[1])
}

pub fn heading(p: &Pilot) -> f32 {
    p.velocity[1].atan2(p.velocity[0]).to_degrees()
}

/// Into (-180, 180].
pub fn turn(from: f32, to: f32) -> f32 {
    crate::wrap(to - from)
}

pub fn on_floor(p: &Pilot) -> bool {
    p.player.ground.is_some() && is_world_up(p.player.up)
}

pub fn on_wall(p: &Pilot) -> bool {
    p.player.climb_arms || p.player.ground.is_some() && !is_world_up(p.player.up)
}

/// A slide jumped out of now keeps its boost (`check_jump`: the refund, then the snap to 350).
pub fn slide_ready(p: &Pilot) -> bool {
    p.player.sliding && (p.player.traversal_state == 2 || hspeed(p) < 350.0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    Perfect,
    Good,
    /// Seconds before its moment, as far as that can be told.
    Early(f32),
    /// Seconds after it.
    Late(f32),
    Missed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Done {
    pub verdict: Verdict,
    /// When the input was in, on the attempt's clock.
    pub at: f32,
    /// How long it came after its moment.
    pub lost: f32,
    pub speed: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Outcome {
    /// Over the ground: the fastest after the last input, or a loop's mean.
    pub speed: f32,
    pub turned: f32,
    pub height: f32,
    pub time: f32,
    /// How far from where it began a lap of a loop ends, on the mean.
    pub drift: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub lesson: usize,
    pub score: f32,
    pub passed: bool,
    pub outcome: Outcome,
    pub lost: f32,
    pub done: Vec<Done>,
    /// A loop's most times round without a mistake.
    pub laps: u32,
}

/// Going round a loop.
#[derive(Clone, Debug)]
struct Laps {
    lesson: Lesson,
    mirror: bool,
    /// Stops after so many; the player goes on until they break off.
    only: Option<u32>,
    /// All finished, those without a mistake since the last one, and the most of those.
    n: u32,
    clean: u32,
    best: u32,
    /// Where the lap under way starts in `steps`, and where the last finished one ended.
    from: usize,
    whole: usize,
    /// Way made and time taken, in this lap and in the finished ones.
    lap: (f32, f32),
    all: (f32, f32),
    last_speed: Option<f32>,
    /// Where the lap under way began, the way the run was heading when the loop did, and how
    /// far off all finished laps ended.
    place: Option<[f32; 3]>,
    ahead: Option<f32>,
    drift: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Chain,
    Settle(f32),
    Over,
}

#[derive(Clone, Debug)]
pub struct Coach {
    pub lesson: usize,
    pub steps: Vec<Step>,
    pub goal: Goal,
    pub at: usize,
    /// Taps of the current step counted so far.
    pub count: u32,
    pub done: Vec<Done>,
    /// The current input is due.
    pub ready: bool,
    /// A wrong key ended the attempt, or the chain broke off.
    pub failed: bool,
    pub report: Option<Report>,
    ready_at: Option<f32>,
    last: f32,
    began: f32,
    fresh: bool,
    phase: Phase,
    spawn: [f32; 3],
    from_heading: Option<f32>,
    turned: f32,
    last_heading: f32,
    low: f32,
    top: f32,
    fast: f32,
    /// Windows are this much longer.
    pub leeway: f32,
    /// From the run-up on, any key the chain does not ask for fails it, crouch too.
    pub strict: bool,
    laps: Option<Laps>,
}

impl Coach {
    pub fn new(lesson: usize, l: &Lesson, mirror: bool, spawn: [f32; 3], now: f32) -> Coach {
        let mut steps = l.lead(mirror);
        let from = steps.len();
        steps.extend(l.lap(0, mirror));
        Coach {
            lesson,
            steps,
            goal: l.goal,
            at: 0,
            count: 0,
            done: Vec::new(),
            ready: false,
            failed: false,
            report: None,
            ready_at: None,
            last: now,
            began: now,
            fresh: true,
            phase: if l.steps.is_empty() { Phase::Over } else { Phase::Chain },
            spawn,
            from_heading: None,
            turned: 0.0,
            last_heading: 0.0,
            low: f32::INFINITY,
            top: f32::NEG_INFINITY,
            fast: 0.0,
            leeway: 1.0,
            strict: false,
            laps: l.loops().then(|| Laps { lesson: l.clone(), mirror, only: None, n: 0, clean: 0, best: 0, from, whole: from, lap: (0.0, 0.0), all: (0.0, 0.0), last_speed: None, place: None, ahead: None, drift: 0.0 }),
        }
    }

    pub fn step(&self) -> Option<&Step> {
        self.steps.get(self.at).filter(|_| self.phase == Phase::Chain)
    }

    /// Ends a loop after the laps the lesson asks for, as the ideal run does.
    pub fn only_what_is_asked(&mut self) {
        if let Some(l) = &mut self.laps {
            l.only = Some(l.lesson.laps);
        }
    }

    /// Every input so far and those to come, the next time round a loop with them.
    pub fn tape(&self) -> Vec<Step> {
        let next = self.laps.as_ref().filter(|l| l.only.is_none_or(|n| l.n + 1 < n) && self.phase == Phase::Chain).map_or(Vec::new(), |l| l.lesson.lap(l.n + 1, l.mirror));
        self.steps.iter().cloned().chain(next).collect()
    }

    /// Whether a time round the loop starts at this input of the tape.
    pub fn lap_starts(&self, i: usize) -> bool {
        self.laps.as_ref().is_some_and(|l| l.from <= i && (i - l.from).is_multiple_of(l.lesson.cycle.len()))
    }

    /// Times round the loop without a mistake, the most so far, and how many are asked for.
    pub fn lap(&self) -> Option<(u32, u32, u32)> {
        self.laps.as_ref().map(|l| (l.clean, l.best, l.lesson.laps))
    }

    /// The loop is over, its finished laps to be judged: the floor ends, say.
    pub fn close(&mut self, now: f32) {
        if self.laps.is_some() && !self.over() {
            self.finish(now);
        }
    }

    /// The lap's last input is in. The next one is asked for, unless that was all.
    fn next_lap(&mut self, now: f32, after: &Pilot, out: &mut Vec<Remark>) -> bool {
        let Some(l) = &mut self.laps else { return false };
        l.n += 1;
        l.whole = self.steps.len();
        l.clean = if self.failed { 0 } else { l.clean + 1 };
        l.best = l.best.max(l.clean);
        l.all = (l.all.0 + l.lap.0, l.all.1 + l.lap.1);
        let speed = l.lap.0 / l.lap.1.max(1e-3);
        let lost: f32 = self.done[l.from..].iter().map(|d| d.lost).sum();
        let change = l.last_speed.map_or(String::new(), |s| format!(" ({:+.0})", speed - s));
        let place = l.place.replace(after.origin).unwrap_or(after.origin);
        let (dx, dy) = (after.origin[0] - place[0], after.origin[1] - place[1]);
        let drift = dx.hypot(dy);
        l.drift += drift;
        let ended = if self.goal == Goal::Stay { format!("ended {drift:.0} units {} where it began, ", side_of(turn(l.ahead.unwrap_or(0.0), dy.atan2(dx).to_degrees()))) } else { String::new() };
        let clean = if l.clean > 0 { format!("{} in a row", l.clean) } else { "with mistakes".into() };
        out.push(Remark::new(if l.clean > 0 { Kind::Good } else { Kind::Lost }, now, after, 0.0, format!("lap {}, {clean}: {ended}{speed:.0} u/s{change}, {:.0} ms lost", l.n, lost * 1e3)));
        l.last_speed = Some(speed);
        if l.only.is_some_and(|n| n <= l.n) {
            (l.from, l.lap) = (self.steps.len(), (0.0, 0.0));
            return false;
        }
        self.failed = false;
        self.start_lap();
        true
    }

    fn start_lap(&mut self) {
        let Some(l) = &mut self.laps else { return };
        (l.from, l.lap) = (self.steps.len(), (0.0, 0.0));
        self.steps.extend(l.lesson.lap(l.n, l.mirror));
    }

    /// A lap broken off while still running: its last input, which starts the loop, is asked
    /// for again.
    fn pick_up(&mut self, now: f32) -> bool {
        let Some(l) = self.laps.as_mut().filter(|l| l.from <= self.at && l.only.is_none()) else { return false };
        (l.clean, l.place) = (0, None);
        self.steps.truncate(l.from);
        self.done.truncate(l.from);
        self.steps.extend(l.lesson.lap(l.n, l.mirror).pop());
        (self.at, self.count, self.last, self.ready_at, self.ready) = (l.from, 0, now, None, false);
        self.start_lap();
        true
    }

    /// How many laps make the lesson, 0 for a chain.
    pub fn asked(&self) -> u32 {
        self.laps.as_ref().map_or(0, |l| l.lesson.laps)
    }

    /// Nothing more is asked or judged.
    pub fn stop(&mut self) {
        self.phase = Phase::Over;
        self.ready = false;
    }

    /// When the run-up started, on the simulation's clock.
    pub fn began(&self) -> f32 {
        self.began
    }

    pub fn over(&self) -> bool {
        self.phase == Phase::Over
    }

    /// The chain has begun: more than the run-up is in.
    pub fn engaged(&self) -> bool {
        self.at > 1 && self.phase != Phase::Over
    }

    /// Before each command, on the state the last one left: is the input due?
    pub fn before(&mut self, p: &Pilot, s: &Settings, cmd: &UserCmd, now: f32, map: &mut World) {
        let Some(step) = self.step().cloned() else {
            self.ready = false;
            return;
        };
        if self.ready_at.is_none() {
            let due = match step.when {
                When::Now => true,
                When::After(t) => t <= now - self.last + 1e-4,
                When::NextFrame => true,
                When::Speed(v) => on_floor(p) && v <= hspeed(p),
                When::Along(x) => x <= p.origin[0] - self.spawn[0],
                When::SlideReady => slide_ready(p),
                When::Landed => on_floor(p),
                When::OnWall => on_wall(p),
                When::Mantling => p.player.movetype == MOVETYPE_TRAVERSE,
                When::GlideWindow => crate::glide::window(p, s, cmd, now, map),
                When::OnZip => p.player.zipline.is_some(),
            };
            if due {
                self.ready_at = Some(now);
            }
        }
        self.ready = self.ready_at.is_some();
    }

    /// How long until the input is due, where the state tells.
    fn until_due(&self, step: &Step, p: &Pilot, now: f32) -> f32 {
        match step.when {
            When::After(t) => t - (now - self.last),
            When::SlideReady if p.player.sliding => (0.2 - (now - p.player.slide_start)).max(0.0),
            _ => 0.0,
        }
    }

    /// After each command: `before` it and `after` it, `now` when it began.
    pub fn after(&mut self, before: &Pilot, after: &Pilot, cmd: &UserCmd, now: f32, out: &mut Vec<Remark>) {
        let old = before.oldbuttons();
        let edges = cmd.buttons & !old;
        let counted = match self.phase {
            Phase::Chain => true,
            Phase::Settle(at) => now - at < TURNED,
            Phase::Over => false,
        };
        if counted && self.from_heading.is_some() && 40.0 < hspeed(after) {
            let h = heading(after);
            self.turned += turn(self.last_heading, h);
            self.last_heading = h;
        }
        if after.cues.iter().any(|c| matches!(c, Cue::Jump { .. })) && 40.0 < hspeed(before) {
            if self.from_heading.is_none() {
                self.last_heading = heading(after);
                self.from_heading = Some(self.last_heading);
            }
            self.low = self.low.min(before.origin[2]);
        }
        if let Some(l) = self.laps.as_mut().filter(|l| l.from <= self.at) {
            l.place.get_or_insert(before.origin);
            l.ahead.get_or_insert(heading(before));
            l.lap = (l.lap.0 + hspeed(after) * cmd.frametime, l.lap.1 + cmd.frametime);
        }
        match self.phase {
            Phase::Chain => self.chain(before, after, cmd, edges, now, out),
            Phase::Settle(at) => {
                self.top = self.top.max(after.origin[2]);
                self.fast = self.fast.max(hspeed(after));
                if SETTLE < now - at || on_floor(after) && 0.05 < now - at {
                    self.finish(now);
                }
            }
            Phase::Over => {}
        }
    }

    fn chain(&mut self, before: &Pilot, after: &Pilot, cmd: &UserCmd, edges: u32, now: f32, out: &mut Vec<Remark>) {
        let step = self.steps[self.at].clone();
        let held = cmd.buttons & DIRS & !step.tap;
        let mix = held == step.keys & DIRS;
        let duck = step.keys & DUCK == 0 || cmd.buttons & DUCK != 0;
        let tapped = step.tap == 0 || edges & step.tap != 0;
        if self.fresh {
            // Nothing is timed until the run-up starts.
            self.began = now;
            self.last = now;
            self.ready_at = Some(now);
        }
        // A key that belongs to nothing here. The one before may still be on its way up.
        let wanted = step.keys | step.tap | if self.at > 0 { self.steps[self.at - 1].keys } else { 0 };
        let stray = edges & (DIRS | JUMP | USE | if self.strict { DUCK } else { 0 }) & !wanted;
        if stray != 0 && (self.engaged() || self.strict && self.at == 1) {
            out.push(Remark::new(Kind::Wrong, now, after, 0.0, format!("pressed {} instead of {}: {}", names(stray), names(step.keys & DIRS | step.tap), step.say)));
            self.failed = true;
        }
        if step.tap != 0 && tapped && step.tap & DIRS == 0 && !mix && self.engaged() {
            let extra = held & !step.keys;
            let what = if extra != 0 { format!("still holding {}", names(extra)) } else { format!("{} not held", names(step.keys & DIRS & !held)) };
            out.push(Remark::new(Kind::Wrong, now, after, 0.0, format!("{what} at \"{}\"", step.say)));
            self.failed = true;
        }
        // Keys already in from the input before count once they are due.
        let same = step.tap == 0 && self.at > 0 && {
            let prev = &self.steps[self.at - 1];
            prev.keys & DIRS == step.keys & DIRS && step.keys & DUCK & !prev.keys == 0
        };
        // Crouch still down from before is not crouch pressed early.
        let stale = self.ready_at.is_none() && step.keys & DUCK != 0 && edges & DUCK == 0 && self.at > 0 && self.steps[self.at - 1].keys & DUCK == 0;
        let input = if step.tap != 0 { tapped && duck } else { mix && duck && !stale && (self.ready_at.is_some() || !same) };
        let window = step.window * self.leeway;
        if input {
            self.fresh = false;
            self.count += 1;
            if self.count == 1 && self.at > 0 {
                let ready = self.ready_at;
                let early = if ready.is_none() { self.until_due(&step, before, now) } else { 0.0 };
                let lost = ready.map_or(0.0, |r| now - r);
                let verdict = match ready {
                    None if PERFECT < early || matches!(step.when, When::SlideReady | When::OnWall | When::GlideWindow | When::OnZip | When::Landed) => Verdict::Early(early),
                    _ if lost <= PERFECT.min(window) => Verdict::Perfect,
                    _ if lost <= window => Verdict::Good,
                    _ => Verdict::Late(lost),
                };
                match verdict {
                    Verdict::Early(e) if 0.0 < e => out.push(Remark::new(Kind::Early, now, after, e, format!("{:.0} ms early: {}", e * 1e3, step.say))),
                    Verdict::Early(_) => out.push(Remark::new(Kind::Early, now, after, 0.0, format!("too early: {}", step.say))),
                    Verdict::Late(l) => out.push(Remark::new(Kind::Late, now, after, l, format!("{:.0} ms late: {}", l * 1e3, step.say))),
                    Verdict::Good if step.when != When::Now => out.push(Remark::new(Kind::Lost, now, after, lost, format!("{:.0} ms lost before \"{}\"", lost * 1e3, step.say))),
                    _ => {}
                }
                self.failed |= matches!(verdict, Verdict::Early(e) if 0.03 < e || step.when == When::GlideWindow) || matches!(verdict, Verdict::Late(_));
                self.done.push(Done { verdict, at: now - self.began, lost, speed: hspeed(after) });
            } else if self.count == 1 {
                self.done.push(Done { verdict: Verdict::Perfect, at: 0.0, lost: 0.0, speed: hspeed(after) });
            }
            if step.count <= self.count {
                self.last = now;
                self.at += 1;
                self.count = 0;
                self.ready_at = None;
                self.ready = false;
                if self.at == self.steps.len() && !self.next_lap(now, after, out) {
                    self.phase = Phase::Settle(now);
                    (self.top, self.fast) = (after.origin[2], hspeed(after));
                }
            }
            return;
        }
        if self.at == 0 {
            return;
        }
        let gone = step.air && on_floor(after) && !after.cues.iter().any(|c| matches!(c, Cue::Jump { .. }));
        let late = self.ready_at.is_some_and(|r| window + ABANDON < now - r);
        if gone || late || (if self.engaged() { NEVER } else { 8.0 }) < now - self.last {
            let why = if gone { "landed" } else { "gave up waiting" };
            out.push(Remark::new(Kind::Missed, now, after, 0.0, format!("{why} before \"{}\"", step.say)));
            if gone && 60.0 < hspeed(after) && self.pick_up(now) {
                self.failed = true;
                return;
            }
            if let Some(l) = &mut self.laps {
                l.clean = 0;
            }
            self.done.push(Done { verdict: Verdict::Missed, at: now - self.began, lost: 0.0, speed: hspeed(after) });
            self.failed = true;
            self.phase = Phase::Settle(now);
            (self.top, self.fast) = (after.origin[2], hspeed(after));
        }
    }

    fn finish(&mut self, now: f32) {
        self.phase = Phase::Over;
        let (mut speed, mut drift) = (self.fast, 0.0);
        if let Some(l) = self.laps.as_ref().filter(|l| l.n > 0) {
            // Only laps gone all the way round count.
            self.steps.truncate(l.whole);
            self.done.truncate(l.whole);
            speed = l.all.0 / l.all.1.max(1e-3);
            drift = l.drift / l.n as f32;
        }
        let outcome = Outcome { speed, turned: self.turned, height: (self.top - self.low.min(self.top)).max(0.0), time: now - self.began, drift };
        self.report = Some(Report { lesson: self.lesson, score: 0.0, passed: false, outcome, lost: self.done.iter().map(|d| d.lost).sum(), done: self.done.clone(), laps: self.laps.as_ref().map_or(0, |l| l.best) });
    }
}

impl Report {
    /// Marks the attempt out of 100: seven tenths for the inputs, the rest for how near the
    /// result came to the ideal run's. A loop counts for as much of the `asked` laps as were
    /// gone round without a mistake.
    pub fn mark(&mut self, steps: &[Step], goal: Goal, asked: u32, ideal: Option<&Outcome>, leeway: f32) {
        let n = steps.len().max(2) - 1;
        let inputs: f32 = self.done.iter().zip(steps).skip(1).map(|(d, s)| match d.verdict {
            Verdict::Perfect => 1.0,
            Verdict::Good => 1.0 - 0.4 * (d.lost / (s.window * leeway)).min(1.0),
            Verdict::Early(e) => (0.6 - e * 8.0).max(0.0),
            Verdict::Late(l) => (0.5 - (l - s.window * leeway) * 4.0).max(0.0),
            Verdict::Missed => 0.0,
        }).sum::<f32>() / n as f32;
        let near = |a: f32, b: f32| if b.abs() < 1.0 { 1.0 } else { (a / b).clamp(0.0, 1.0) };
        let complete = self.done.len() == steps.len() && !self.done.iter().any(|d| d.verdict == Verdict::Missed) && asked <= self.laps;
        let result = ideal.map_or(1.0, |i| match goal {
            Goal::Speed | Goal::Travel => near(self.outcome.speed, i.speed),
            Goal::Turn => 1.0 - (turn(i.turned, self.outcome.turned).abs() / 90.0).min(1.0) * 0.6 - (1.0 - near(self.outcome.speed, i.speed)) * 0.4,
            Goal::Height => near(self.outcome.height, i.height) * 0.7 + near(self.outcome.speed, i.speed) * 0.3,
            Goal::Stay => 1.0 - ((self.outcome.drift - i.drift) / 300.0).clamp(0.0, 1.0) * 0.6 - (1.0 - near(self.outcome.speed, i.speed)) * 0.4,
            Goal::Free => 1.0,
        });
        self.score = (100.0 * (0.7 * inputs + 0.3 * if complete { result } else { 0.0 })).clamp(0.0, 100.0);
        if asked > 0 {
            self.score *= (self.laps as f32 / asked as f32).min(1.0);
        }
        self.passed = complete && 75.0 <= self.score && 0.8 <= result;
    }
}

/// A direction, from the way the run was heading, in words.
fn side_of(turned: f32) -> &'static str {
    match turned {
        x if x.abs() < 45.0 => "ahead of",
        x if 135.0 < x.abs() => "behind",
        x if 0.0 < x => "left of",
        _ => "right of",
    }
}

pub fn names(bits: u32) -> String {
    let all = [(W, "FORWARD"), (A, "LEFT"), (S, "BACK"), (D, "RIGHT"), (JUMP, "JUMP"), (DUCK, "CROUCH"), (USE, "USE")];
    let v: Vec<&str> = all.iter().filter(|(b, _)| bits & b != 0).map(|(_, n)| *n).collect();
    if v.is_empty() { "nothing".into() } else { v.join("+") }
}
