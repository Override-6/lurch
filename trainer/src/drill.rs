//! The key drill: a lesson's inputs from memory and by rhythm alone, with nobody running. The
//! gaps to hit are the ideal run's, so what the fingers learn here is what the move needs.

use crate::coach::names;
use crate::lesson::{Step, When, DIRS, DUCK, JUMP, USE};

/// This much past an input's moment the round is lost.
const TIMEOUT: f32 = 1.0;
/// Clean rounds in a row before the drill moves on.
pub const STREAK: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// Seconds since the input before it, and what they should have been.
    pub gap: f32,
    pub want: f32,
    pub ok: bool,
}

#[derive(Clone, Debug)]
pub struct Drill {
    pub lesson: usize,
    pub mirror: bool,
    pub steps: Vec<Step>,
    pub gaps: Vec<f32>,
    pub hits: Vec<Hit>,
    /// Why the round was lost.
    pub wrong: Option<String>,
    pub leeway: f32,
    frametime: f32,
    count: u32,
    last: f32,
    /// The first of several taps, until the rest are in.
    pending: Option<Hit>,
}

impl Drill {
    /// `at`: when the ideal run gave each of the lesson's `steps`. The run-up is left out.
    /// `tempo`: how fast it is played, 1 as in the game.
    pub fn new(lesson: usize, mirror: bool, steps: &[Step], at: &[f32], tempo: f32, frametime: f32, leeway: f32) -> Drill {
        let gaps = at.windows(2).enumerate().map(|(i, w)| if i == 0 { 0.0 } else if steps[i + 1].when == When::NextFrame { frametime } else { (w[1] - w[0]) / tempo }).collect();
        Drill { lesson, mirror, steps: steps[1..].to_vec(), gaps, hits: Vec::new(), wrong: None, leeway, frametime, count: 0, last: 0.0, pending: None }
    }

    pub fn over(&self) -> bool {
        self.wrong.is_some() || self.hits.len() == self.steps.len()
    }

    pub fn passed(&self) -> bool {
        self.wrong.is_none() && self.hits.len() == self.steps.len() && self.hits.iter().all(|h| h.ok)
    }

    /// The input waited for, and whether its moment has come.
    pub fn next(&self, now: f32) -> Option<(&Step, bool)> {
        let i = self.hits.len();
        let step = self.steps.get(i).filter(|_| self.wrong.is_none())?;
        Some((step, i == 0 || self.gaps[i] <= now - self.last))
    }

    /// The part of the inputs that came in time, in percent.
    pub fn score(&self) -> f32 {
        100.0 * self.hits.iter().filter(|h| h.ok).count() as f32 / self.steps.len() as f32
    }

    /// One frame's buttons, `old` the frame before's, at `now` real seconds.
    pub fn feed(&mut self, buttons: u32, old: u32, now: f32) {
        if self.over() {
            return;
        }
        let i = self.hits.len();
        let step = self.steps[i].clone();
        let edges = buttons & !old;
        let since = now - self.last;
        let before = if i > 0 { self.steps[i - 1].keys } else { DIRS };
        let stray = edges & (DIRS | JUMP | USE) & !(step.keys | step.tap | before);
        if stray != 0 {
            self.wrong = Some(format!("{} pressed, {} wanted: {}", names(stray), names(step.keys | step.tap), step.say));
            return;
        }
        let duck = step.keys & DUCK == 0 || buttons & DUCK != 0;
        let mix = buttons & DIRS & !step.tap == step.keys & DIRS;
        let input = duck && mix && (step.tap == 0 || edges & step.tap != 0);
        // The same keys held on, as the ones for a turn, are in when their time comes.
        let same = i > 0 && step.tap == 0 && before & DIRS == step.keys & DIRS && step.keys & DUCK & !before == 0;
        if input && !(same && since < self.gaps[i]) {
            self.count += 1;
            if self.count == 1 {
                let gap = if i == 0 { 0.0 } else { since };
                let ok = if step.when == When::NextFrame { 0.0 < gap && gap < self.frametime * 1.5 } else { (gap - self.gaps[i]).abs() <= (step.window * 0.5).max(0.03) * self.leeway };
                self.pending = Some(Hit { gap, want: self.gaps[i], ok });
            }
            if step.count <= self.count {
                self.hits.extend(self.pending.take());
                self.count = 0;
                self.last = now;
            }
            return;
        }
        if i > 0 && self.gaps[i] + TIMEOUT < since {
            self.wrong = Some(format!("too slow: {}", step.say));
        }
    }
}
