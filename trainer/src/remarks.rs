//! What the movement itself says went wrong, whatever the lesson: the slide left too soon or
//! ridden too long, a lurch pressed after its strength faded, a bounce taken too high, a hop
//! that paid the landing penalty. And where the player touched the world.

use lurch::sim::cue::Cue;
use lurch::sim::mantle::MOVETYPE_TRAVERSE;
use lurch::sim::math::V3;
use lurch::sim::pilot::Pilot;
use lurch::sim::setup::UserCmd;
use lurch::sim::Settings;

use crate::coach::{heading, hspeed, names, on_floor, on_wall, slide_ready, turn};
use crate::lesson::{DIRS, DUCK, JUMP, W};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Good,
    Lost,
    Early,
    Late,
    Wrong,
    Missed,
    Info,
}

impl Kind {
    pub fn bad(self) -> bool {
        matches!(self, Kind::Early | Kind::Late | Kind::Wrong | Kind::Missed)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Remark {
    pub kind: Kind,
    /// The simulation's clock when it happened; the recorder turns it into its own.
    pub at: f32,
    pub place: V3,
    /// Seconds lost, or early by.
    pub secs: f32,
    pub text: String,
}

impl Remark {
    pub fn new(kind: Kind, at: f32, p: &Pilot, secs: f32, text: String) -> Remark {
        Remark { kind, at, place: p.origin, secs, text }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch {
    Jump,
    WallJump,
    Land,
    Wall,
    Slide,
    Mantle,
    Lurch,
    Zipline,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub touch: Touch,
    pub place: V3,
    pub normal: V3,
}

#[derive(Clone, Debug, Default)]
pub struct Watcher {
    slide_from: Option<f32>,
    /// When the slide was first safe to jump out of, and the speed then.
    slide_ready: Option<(f32, f32)>,
    boosted: bool,
    mantle_end: Option<f32>,
    glide_jump: Option<u32>,
    glided: bool,
    frames: u32,
}

impl Watcher {
    #[allow(clippy::too_many_arguments)] // one frame, and where what it shows is written
    pub fn follow(&mut self, before: &Pilot, after: &Pilot, cmd: &UserCmd, s: &Settings, now: f32, out: &mut Vec<Remark>, touches: &mut Vec<Contact>) {
        self.frames += 1;
        let (b, a) = (&before.player, &after.player);
        let edges = cmd.buttons & !before.oldbuttons();
        let (v0, v1) = (hspeed(before), hspeed(after));
        let jump = after.cues.iter().find_map(|c| if let Cue::Jump { wall, .. } = c { Some(*wall) } else { None });
        let boost = after.cues.iter().any(|c| matches!(c, Cue::SlideBoost));
        let mut say = |kind, secs: f32, text: String| out.push(Remark::new(kind, now, after, secs, text));
        let up = [0.0, 0.0, 1.0];
        let mut touch = |touch, place, normal| touches.push(Contact { touch, place, normal });

        if a.sliding && !b.sliding {
            self.slide_from = Some(now);
            self.slide_ready = None;
            self.boosted = boost;
            touch(Touch::Slide, after.origin, up);
            let left = s.slide_boost_cooldown - (now - b.slide_start);
            if !boost && 0.0 < left && on_floor(after) {
                say(Kind::Lost, 0.0, format!("slide without a boost: it is back in {left:.1} s"));
            }
        }
        if a.sliding && self.slide_ready.is_none() && slide_ready(after) {
            self.slide_ready = Some((now + cmd.frametime, v1));
        }
        match jump {
            Some(false) => {
                touch(Touch::Jump, before.origin, up);
                if let Some(from) = self.slide_from.filter(|_| b.sliding && self.boosted) {
                    let slid = now - from;
                    match self.slide_ready {
                        None if 15.0 < v0 - v1 => say(Kind::Early, (0.2 - slid).max(0.0), format!("left the slide {:.0} ms too early: boost refunded, -{:.0} u/s", (0.2 - slid).max(0.0) * 1e3, v0 - v1)),
                        Some((t, v)) if 0.03 < now - t => say(Kind::Lost, now - t, format!("{:.0} ms too long in the slide: -{:.0} u/s", (now - t) * 1e3, (v - v0).max(0.0))),
                        _ => say(Kind::Good, 0.0, format!("clean slide jump at {v1:.0} u/s")),
                    }
                } else if b.sliding && !self.boosted && 0.1 < now - a.land_time {
                    say(Kind::Info, 0.0, format!("slide jump without a boost at {v1:.0} u/s"));
                }
                if now - b.land_time < s.skip.time && 5.0 < v0 - v1 && self.slide_ready.is_none_or(|_| !self.boosted) {
                    say(Kind::Info, 0.0, format!("hop {:.2} s after landing: -{:.0} u/s", now - b.land_time, v0 - v1));
                }
            }
            Some(true) => {
                touch(Touch::WallJump, before.origin, b.up);
                let above = before.origin[2] - b.floor_height;
                let held = if cmd.buttons & W != 0 { ", forward held (weaker push)" } else { "" };
                if above < 47.0 {
                    say(Kind::Good, 0.0, format!("wallbounce {above:.0} units up, {v1:.0} u/s out{held}"));
                } else {
                    say(Kind::Wrong, 0.0, format!("bounced {:.0} units too high: no height gained{held}", above - 47.0));
                }
            }
            None => {}
        }
        if !a.sliding {
            self.slide_from = None;
        }

        let since = now - a.last_jump_time;
        let dirs = edges & DIRS;
        if dirs != 0 && !on_floor(after) && !on_floor(before) && !on_wall(before) && a.movetype != MOVETYPE_TRAVERSE && b.zipline.is_none() && jump.is_none() && 60.0 < v0 {
            let l = &s.lurch;
            if since < l.period_max {
                let k = ((since - l.period_max) / (l.period_min - l.period_max)).clamp(0.0, 1.0);
                let bent = turn(heading(before), heading(after));
                if 2.0 < bent.abs() {
                    touch(Touch::Lurch, after.origin, up);
                }
                if k < 0.9 {
                    say(Kind::Lost, since - l.period_min, format!("{} lurch at {:.0}% strength, {:.0} ms after the jump: {:.0} deg", names(dirs), k * 100.0, since * 1e3, bent.abs()));
                }
            } else if since < l.period_max + 0.25 {
                say(Kind::Late, since - l.period_max, format!("{} pressed {:.0} ms after lurching ended", names(dirs), (since - l.period_max) * 1e3));
            }
        }

        if on_wall(after) && !on_wall(before) {
            touch(Touch::Wall, after.origin, a.up);
        }
        if !on_floor(before) && on_floor(after) && b.movetype != MOVETYPE_TRAVERSE {
            touch(Touch::Land, after.origin, a.ground_normal);
            if 40.0 < v0 - v1 && !a.sliding {
                say(Kind::Lost, 0.0, format!("hard landing: -{:.0} u/s", v0 - v1));
            }
        }
        if a.zipline.is_some() && b.zipline.is_none() {
            touch(Touch::Zipline, after.origin, up);
        }

        let (was, is) = (b.movetype == MOVETYPE_TRAVERSE, a.movetype == MOVETYPE_TRAVERSE);
        if is && !was {
            touch(Touch::Mantle, after.origin, up);
            (self.glide_jump, self.glided, self.mantle_end) = (None, false, None);
        }
        if was && !is {
            self.mantle_end = Some(now);
        }
        if (was || self.mantle_end.is_some_and(|t| now - t < 0.2)) && edges & JUMP != 0 {
            self.glide_jump = Some(self.frames);
        }
        let near_mantle = self.mantle_end.is_some_and(|t| now - t < 0.2);
        if near_mantle && boost && !on_floor(after) {
            self.glided = true;
            say(Kind::Good, 0.0, format!("superglide at {v1:.0} u/s"));
        }
        if near_mantle && !self.glided && edges & DUCK != 0 && !boost {
            match self.glide_jump {
                None => say(Kind::Missed, 0.0, "no superglide: crouch came with no jump before it".into()),
                Some(j) => {
                    let gap = self.frames - j;
                    let text = if gap == 0 { "no superglide: jump and crouch on the same frame".to_string() } else { format!("no superglide: crouch {gap} frames after the jump ({:.1} ms), it must be 1", gap as f32 * cmd.frametime * 1e3) };
                    say(Kind::Wrong, 0.0, text);
                }
            }
        }
    }
}
