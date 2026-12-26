//! The movement trainer without a shell, as the inside of a hexagon.
//!
//! - The domain: `lesson` (a chain of inputs), `course` (the lessons and yards, read from data
//!   files), `coach` (grades a chain), `remarks` (what the movement itself says went wrong),
//!   `ideal` (the perfect player), `drill` (the keys alone), `glide` (the superglide's window).
//! - The application: `session` (a practice from reset to result, time stopped and slowed, the
//!   rewind) and `recorder`.
//! - The ports it reaches out by: `ports`.
//!
//! It knows the simulation (`lurch`) and nothing else: no engine, window, file or clock. The
//! shell in `game/` drives it, one call per command, and adapts the ports.

pub mod coach;
pub mod course;
pub mod drill;
pub mod glide;
pub mod ideal;
pub mod lesson;
pub mod ports;
pub mod recorder;
pub mod remarks;
pub mod session;

pub use course::Course;

/// An angle in degrees into (-180, 180].
pub fn wrap(yaw: f32) -> f32 {
    let y = yaw % 360.0;
    if y > 180.0 {
        y - 360.0
    } else if y <= -180.0 {
        y + 360.0
    } else {
        y
    }
}
