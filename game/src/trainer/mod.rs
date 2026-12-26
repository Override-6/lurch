//! The movement trainer in the shell: the adapters around `lurch_trainer`, which holds the
//! lessons, the coach, the drill and the rewind. `play` drives it from Bevy's input and the
//! simulation, `ui` and `draw` show it, `prefs` turns its settings into text and `disk` keeps
//! them, `layout` knows what is printed on the keys.

pub mod disk;
pub mod draw;
pub mod icons;
pub mod layout;
pub mod play;
pub mod prefs;
pub mod ui;

pub use play::{Trainer, TrainerPlugin};
