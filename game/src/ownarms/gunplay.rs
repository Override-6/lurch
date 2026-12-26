//! What moves on a gun, and the left hand with it: the bolt or the lever, the magazine, the flash.

use bevy::math::Affine3A;
use bevy::prelude::*;

use super::model::{Item, Part};
use super::{curl, mirrored, smooth, Reach, CM, WRIST};

/// The left hand's places on a gun, as `Item::left` has them.
pub const BELOW: usize = 0;
pub const MAGAZINE: usize = 1;

/// How far back the bolt goes, and how far down the lever swings, about its pin.
const BOLT: f32 = 4.2 * CM;
const LEVER: f32 = 0.95;
const PIN: Vec3 = Vec3::new(-0.04, 0.0, -0.07);

/// What outlasts a frame.
pub struct Gunplay {
    /// Seconds since the last shot.
    shot: f32,
    /// The reload going on found the gun empty: its bolt waits open, or its lever is worked.
    pub empty: bool,
}

impl Default for Gunplay {
    fn default() -> Gunplay {
        Gunplay { shot: f32::INFINITY, empty: false }
    }
}

impl Gunplay {
    pub fn tick(&mut self, dt: f32) {
        self.shot += dt.max(0.0);
    }

    pub fn fired(&mut self) {
        self.shot = 0.0;
    }

    pub fn flashes(&self) -> bool {
        self.shot < 0.035
    }

    /// The gun with nothing done to it but shots, whose bolt works by itself.
    pub fn still(&self, lever: bool) -> Play {
        let back = if !lever && self.shot < 0.075 { (self.shot / 0.075 * std::f32::consts::PI).sin() } else { 0.0 };
        Play { lever, slide: back, out: 0.0, grab: 0.0 }
    }
}

/// Where the moving parts are now.
pub struct Play {
    /// The gun is worked by a lever, and fed ahead of it; or has a bolt, and is fed behind the grip.
    lever: bool,
    /// The bolt or the lever, from home (0) to all the way (1).
    slide: f32,
    /// The magazine, from in place (0) to out of sight (1).
    out: f32,
    /// How much the left hand is on the magazine.
    pub grab: f32,
}

/// Up from `a` to `b`.
fn rise(t: f32, a: f32, b: f32) -> f32 {
    smooth(((t - a) / (b - a)).clamp(0.0, 1.0))
}

impl Play {
    /// A clip at `t` of its length does its part.
    pub fn over(&mut self, clip: &str, t: f32, empty: bool) {
        let worked = |a: f32| rise(t, a, a + 0.18) - rise(t, a + 0.26, a + 0.46);
        match clip {
            "gunreload" | "gunreloadbehind" => {
                self.grab = rise(t, 0.05, 0.17) - rise(t, 0.71, 0.84);
                // Out and down; then up to the well, and home with a push.
                self.out = rise(t, 0.2, 0.36) - 0.93 * rise(t, 0.44, 0.62) - 0.07 * rise(t, 0.655, 0.69);
                if empty && self.lever {
                    self.slide = rise(t, 0.85, 0.9) - rise(t, 0.92, 0.97);
                } else if empty {
                    self.slide = 1.0 - rise(t, 0.77, 0.79);
                }
            }
            "gunlever" => self.slide = worked(0.16),
            _ => {}
        }
    }

    /// How far a part is from its place, in the gun's own axes.
    pub fn moved(&self, part: Part) -> Affine3A {
        match part {
            Part::Slide if self.lever => {
                let turn = Quat::from_rotation_y(LEVER * self.slide);
                Affine3A::from_rotation_translation(turn, PIN - turn * PIN)
            }
            Part::Slide => Affine3A::from_translation(Vec3::Z * BOLT * self.slide),
            Part::Magazine => {
                // It tips ahead about its front lip as it leaves.
                let lip = Vec3::new(-5.0, 0.0, if self.lever { -15.0 } else { 14.6 }) * CM;
                let tip = Quat::from_rotation_y(-0.5 * (self.out * 3.0).min(1.0));
                let way = Vec3::new(30.0, -9.0, 6.0) * CM * self.out * self.out + Vec3::X * 9.0 * CM * self.out;
                Affine3A::from_rotation_translation(tip, lip + way - tip * lip)
            }
            Part::Body | Part::Flash | Part::Glow => Affine3A::IDENTITY,
        }
    }
}

/// The left hand at one of its places on a gun, for the right arm's bones: under it with the
/// fingers across, or beside its magazine with the thumb up. `moved` is that part of the gun.
pub fn left_on(gun: &Item, place: usize, moved: &Affine3A, hand: &Affine3A, turn: Quat) -> Option<Reach> {
    let [at, palm] = gun.left[place]?;
    let (ahead, back) = if place == BELOW { (Vec3::new(0.0, 0.8, -0.6), Vec3::X) } else { (Vec3::new(0.0, 0.25, -0.97), Vec3::NEG_Y) };
    let own = Quat::from_mat3a(&moved.matrix3) * Transform::default().looking_to(ahead, back).rotation;
    // Its own rest is a right hand's, whose wrist is `WRIST` ahead of the shoulder.
    let palm = own * ((palm + Vec3::Z * WRIST) * Vec3::new(-1.0, 1.0, 1.0));
    let mut at = hand.transform_point3((gun.place * *moved).transform_point3(at) - palm);
    at.x = -at.x;
    Some(Reach { at, turn: mirrored(turn * own), curl: gun.hold[1 + place].unwrap_or(curl(0.7, 0.5)) })
}
