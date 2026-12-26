//! The last two minutes at most: every command with the state it left, what was remarked on,
//! and what was touched, on one clock that runs on through resets.

use std::collections::VecDeque;

use lurch::sim::pilot::Pilot;
use lurch::sim::setup::UserCmd;

use crate::remarks::{Contact, Remark};

pub const LONGEST: f32 = 120.0;

#[derive(Clone, Debug)]
pub struct Rec {
    pub t: f32,
    pub attempt: u32,
    pub cmd: UserCmd,
    pub pilot: Pilot,
    /// The simulation's clock after the command.
    pub now: f32,
    pub step: usize,
}

#[derive(Clone, Debug)]
pub struct Mark<T> {
    pub t: f32,
    pub attempt: u32,
    pub it: T,
}

#[derive(Clone, Debug)]
pub struct Recorder {
    pub frames: VecDeque<Rec>,
    pub remarks: VecDeque<Mark<Remark>>,
    pub contacts: VecDeque<Mark<Contact>>,
    pub attempt: u32,
    pub t: f32,
    pub keep: f32,
}

impl Default for Recorder {
    fn default() -> Self {
        Recorder { frames: VecDeque::new(), remarks: VecDeque::new(), contacts: VecDeque::new(), attempt: 0, t: 0.0, keep: LONGEST }
    }
}

fn trim<T>(q: &mut VecDeque<T>, from: f32, t: impl Fn(&T) -> f32) {
    while q.front().is_some_and(|x| t(x) < from) {
        q.pop_front();
    }
}

impl Recorder {
    pub fn push(&mut self, cmd: UserCmd, pilot: Pilot, now: f32, step: usize, remarks: Vec<Remark>, contacts: Vec<Contact>) {
        self.t += cmd.frametime;
        let (t, attempt) = (self.t, self.attempt);
        self.frames.push_back(Rec { t, attempt, cmd, pilot, now, step });
        self.remarks.extend(remarks.into_iter().map(|it| Mark { t, attempt, it }));
        self.contacts.extend(contacts.into_iter().map(|it| Mark { t, attempt, it }));
        let from = t - self.keep.min(LONGEST);
        trim(&mut self.frames, from, |r| r.t);
        trim(&mut self.remarks, from, |r| r.t);
        trim(&mut self.contacts, from, |r| r.t);
    }

    /// The last frame at or before `t`.
    pub fn index(&self, t: f32) -> usize {
        self.frames.partition_point(|r| r.t <= t + 1e-5).saturating_sub(1)
    }

    /// When `attempt` began and ended.
    pub fn span(&self, attempt: u32) -> Option<(f32, f32)> {
        let a = self.frames.partition_point(|r| r.attempt < attempt);
        let b = self.frames.partition_point(|r| r.attempt <= attempt);
        (a < b).then(|| (self.frames[a].t, self.frames[b - 1].t))
    }
}
