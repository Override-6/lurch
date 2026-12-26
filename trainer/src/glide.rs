//! `--easy-glide`: with jump held through a mantle, the superglide off its end is pressed for the
//! player. When to press is found by running copies of the pilot ahead, not from a timetable, so
//! it holds at any frame rate; what is done goes into the command, so a recording replays it.

use lurch::sim::buttons::{IN_DUCK, IN_JUMP};
use lurch::sim::cue::Cue;
use lurch::sim::mantle::MOVETYPE_TRAVERSE;
use lurch::sim::pilot::Pilot;
use lurch::sim::setup::UserCmd;
use lurch::sim::Settings;

use lurch::world::World;

/// How far ahead a press is tried, and how many commands after it the crouch may come.
const AHEAD: f32 = 0.2;
const DUCKS: u32 = 2;
/// How long crouch stays down; the player's own goes on after it.
const DUCKED: f32 = 0.1;
/// Speeds this close are the same superglide.
const SAME: f32 = 1.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Stage {
    #[default]
    Off,
    /// Jump was pressed at this time; the crouch is still to come.
    Pressed(f32),
    /// Crouched since this time.
    Ducked(f32),
    /// Done until jump is let go or the next mantle.
    Done,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Glide(Stage);

impl Glide {
    /// Rewrites the buttons of the command about to run. `held` is whether jump is a key held
    /// down: a tap, as the wheel's, is left to the player.
    pub fn help(&mut self, pilot: &Pilot, s: &Settings, cmd: &mut UserCmd, now: f32, held: bool, map: &mut World) {
        if !held || cmd.buttons & IN_JUMP == 0 {
            self.0 = Stage::Off;
            return;
        }
        let mantling = pilot.player.movetype == MOVETYPE_TRAVERSE;
        match self.0 {
            Stage::Off | Stage::Done if mantling && s.slide_boost_cooldown < now + AHEAD - pilot.player.slide_start => {
                // Up until the press: only a key pressed anew jumps.
                cmd.buttons &= !IN_JUMP;
                let mut best = |press: u32| (press + 1..=press + DUCKS).filter_map(|duck| speed(pilot, s, cmd, now, map, Some(press), duck)).fold(0.0, f32::max);
                let here = best(0);
                if 0.0 < here && (1..(AHEAD / cmd.frametime) as u32).all(|k| best(k) <= here + SAME) {
                    cmd.buttons |= IN_JUMP;
                    self.0 = Stage::Pressed(now);
                }
            }
            Stage::Pressed(at) => {
                let mut with = |duck: u32| speed(pilot, s, cmd, now, map, None, duck).unwrap_or(0.0);
                let here = with(0);
                if 0.0 < here && (1..=DUCKS).all(|k| with(k) <= here + SAME) {
                    cmd.buttons |= IN_DUCK;
                    self.0 = Stage::Ducked(now);
                } else if !(at..at + AHEAD).contains(&now) {
                    self.0 = Stage::Done;
                }
            }
            Stage::Ducked(at) if !mantling && (at..at + DUCKED).contains(&now) => cmd.buttons |= IN_DUCK,
            Stage::Ducked(_) => self.0 = Stage::Done,
            Stage::Off | Stage::Done => {}
        }
    }
}

/// Whether a jump pressed in the command about to run, and a crouch in the next one, superglide.
pub fn window(pilot: &Pilot, s: &Settings, cmd: &UserCmd, now: f32, map: &mut World) -> bool {
    if pilot.player.movetype != MOVETYPE_TRAVERSE {
        return false;
    }
    speed(pilot, s, cmd, now, map, Some(0), 1).is_some()
}

/// The speed over the ground of the superglide that comes of pressing jump `press` commands from
/// now (already pressed for none) and crouch `duck` commands from now; none if none does.
fn speed(pilot: &Pilot, s: &Settings, cmd: &UserCmd, now: f32, map: &mut World, press: Option<u32>, duck: u32) -> Option<f32> {
    let (mut p, mut c, mut t, mut jumped) = (pilot.clone(), *cmd, now, press.is_none() && pilot.player.movetype != MOVETYPE_TRAVERSE);
    for k in 0..(AHEAD / cmd.frametime).ceil() as u32 {
        let on = |b: u32, from: bool| if from { b } else { 0 };
        c.buttons = cmd.buttons & !(IN_JUMP | IN_DUCK) | on(IN_JUMP, press.is_none_or(|p| p <= k)) | on(IN_DUCK, duck <= k);
        p.cues.clear();
        p.step(s, &c, t, map);
        jumped |= p.cues.iter().any(|c| matches!(c, Cue::Jump { wall: false, .. }));
        let boosted = p.cues.iter().any(|c| matches!(c, Cue::SlideBoost));
        if boosted {
            return (jumped && 100.0 < p.velocity[2]).then(|| p.velocity[0].hypot(p.velocity[1]));
        }
        c.command_number = c.command_number.wrapping_add(1);
        t += c.frametime;
    }
    None
}
