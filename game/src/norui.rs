//! In a browser the game's own UI is not there, as it is the install's machine code: what the
//! rest of the shell asks about it.

use bevy::prelude::*;

pub const UI_LAYER: usize = 3;

#[derive(Component)]
pub struct RuiCamera;

#[derive(Resource)]
pub struct Runtime;
