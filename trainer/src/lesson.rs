//! What a lesson is: the chain of inputs that makes a move, every input with the moment it is
//! due. The moments are read off the simulation, not a clock, wherever the movement itself
//! decides them. The lessons themselves are data (`course`).

use std::sync::Arc;

use lurch::sim::buttons::{IN_BACK, IN_DUCK, IN_FORWARD, IN_JUMP, IN_MOVELEFT, IN_MOVERIGHT, IN_USE};

pub const W: u32 = IN_FORWARD;
pub const A: u32 = IN_MOVELEFT;
pub const S: u32 = IN_BACK;
pub const D: u32 = IN_MOVERIGHT;
pub const DUCK: u32 = IN_DUCK;
pub const JUMP: u32 = IN_JUMP;
pub const USE: u32 = IN_USE;
pub const DIRS: u32 = W | A | S | D;

/// The moment an input is due.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum When {
    /// As soon as the input before it is in.
    Now,
    /// So many seconds after the input before it.
    After(f32),
    /// The very next command: the next frame.
    NextFrame,
    /// At this speed over the ground.
    Speed(f32),
    /// This far in front of the spawn point, in units.
    Along(f32),
    /// The slide's boost is safe to jump with: its crouch is complete, or it fell under 350.
    SlideReady,
    /// Back on the floor.
    Landed,
    /// Holding on to a wall.
    OnWall,
    /// In a mantle.
    Mantling,
    /// The mantle's end, where a jump and a crouch a frame later superglide.
    GlideWindow,
    /// On the zipline.
    OnZip,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub say: Arc<str>,
    /// The direction keys, and crouch, held once the input is in. Crouch may be let go late.
    pub keys: u32,
    /// A button pressed anew for the input, not held: jump, use, or a direction key tapped.
    pub tap: u32,
    pub count: u32,
    pub when: When,
    /// How long after its moment the input still counts, in seconds.
    pub window: f32,
    /// Where to look by then, in degrees left of the way the spawn point faces.
    pub yaw: f32,
    /// Only worth anything in the air.
    pub air: bool,
}

impl Step {
    /// The same input with left and right swapped.
    pub fn mirrored(&self) -> Step {
        let swap = |b: u32| b & !(A | D) | if b & A != 0 { D } else { 0 } | if b & D != 0 { A } else { 0 };
        Step { keys: swap(self.keys), tap: swap(self.tap), yaw: -self.yaw, ..self.clone() }
    }
}

/// What the move is for, and so what its result is measured by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// Speed over the ground after it.
    Speed,
    /// How far it turned the run, and the speed kept.
    Turn,
    /// Height gained, and speed.
    Height,
    /// Nothing is asked: only the remarks.
    Free,
    /// How fast the loop travels.
    Travel,
    /// Fast, and back where it began at the end of every lap.
    Stay,
}

/// Whether a tap of `steps` is for strafing: turned on the wheel, by whoever has it bound there.
pub fn strafed(step: &Step, steps: &[Step]) -> bool {
    step.air || step.count > 1 || step.when == When::Landed || step.tap == JUMP && steps.iter().any(|s| s.air)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lesson {
    pub name: String,
    pub tier: String,
    pub about: String,
    /// The yard it is practised on, by its file's name.
    pub yard: String,
    pub goal: Goal,
    /// How fast the ideal run turns its view, in degrees a second.
    pub turn: f32,
    /// The run-up and the chain, or what leads into the loop.
    pub steps: Vec<Step>,
    /// What is done over and over, to travel by it. Its last input is what starts it again.
    pub cycle: Vec<Step>,
    /// Every other time round is the mirror image.
    pub swaps: bool,
    /// Times round, one after another without a mistake, to have it.
    pub laps: u32,
}

impl Lesson {
    /// The inputs up to the loop, on the side asked for.
    pub fn lead(&self, mirror: bool) -> Vec<Step> {
        side(&self.steps, mirror)
    }

    /// The loop's inputs the `n`-th time round, counted from 0.
    pub fn lap(&self, n: u32, mirror: bool) -> Vec<Step> {
        side(&self.cycle, mirror != (self.swaps && n % 2 == 1))
    }

    /// Nothing is asked: a place to move about.
    pub fn free(&self) -> bool {
        self.steps.is_empty()
    }

    pub fn loops(&self) -> bool {
        !self.cycle.is_empty()
    }
}

fn side(steps: &[Step], mirror: bool) -> Vec<Step> {
    steps.iter().map(|s| if mirror { s.mirrored() } else { s.clone() }).collect()
}

impl When {
    /// When the input is due, in the player's words.
    pub fn words(self) -> String {
        match self {
            When::Now => "now".into(),
            When::After(t) => format!("after {:.0} ms", t * 1e3),
            When::NextFrame => "exactly 1 frame later".into(),
            When::Speed(v) => format!("at {v:.0} u/s"),
            When::Along(x) => format!("{x:.0} units in"),
            When::SlideReady => "0.2 s into the slide".into(),
            When::Landed => "on landing".into(),
            When::OnWall => "on touching the wall".into(),
            When::Mantling => "during the mantle".into(),
            When::GlideWindow => "at the end of the mantle".into(),
            When::OnZip => "once on the rope".into(),
        }
    }
}
