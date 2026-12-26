//! The web page the trainer runs in (`web/`): where its settings are kept, what is printed on
//! the keys, and Escape, which a browser keeps to itself while it holds the mouse.
//! Not modelled: the game's own files (arms, heirlooms, textures, sounds), which a page has not:
//! the arms are ours there (`ownarms`).

use bevy::prelude::{App, IntoScheduleConfigs, MessageWriter, Plugin, Last, PreUpdate, Res};
use js_sys::Reflect;
use lurch_trainer::ports::Store;

use crate::limiter::FpsCap;
use crate::trainer::layout::{place, Labels};
use crate::trainer::play::{Act, Do, Screen, Tab, Trainer};
use crate::Frame;

const KEY: &str = "lurch trainer.cfg";

/// The browser's own storage for this page.
pub struct Local;

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

impl Store for Local {
    fn load(&self) -> Option<String> {
        storage()?.get_item(KEY).ok()?
    }

    fn save(&self, text: &str) -> Result<(), String> {
        storage().and_then(|s| s.set_item(KEY, text).ok()).ok_or_else(|| "this browser does not keep settings".into())
    }
}

/// What to open on, from the address: `?open=Neo strafe`.
pub fn open() -> Option<String> {
    let asked = web_sys::window()?.location().search().ok()?;
    let value = asked.trim_start_matches('?').split('&').find_map(|p| p.strip_prefix("open="))?.replace('+', " ");
    js_sys::decode_uri_component(&value).ok()?.as_string()
}

/// The keyboard's labels, which the page asks the browser for before the game starts and leaves
/// in `lurchKeys` as `KeyQ a` lines. Without them the first letters typed tell.
pub fn labels() -> Labels {
    let lines = Reflect::get(&js_sys::global(), &"lurchKeys".into()).ok().and_then(|v| v.as_string()).unwrap_or_default();
    lines.lines().filter_map(|l| l.split_once(' ')).filter_map(|(code, c)| Some((place(code)?, c.to_uppercase()))).collect()
}

/// The graphics card as far as the browser tells, which the page leaves in `lurchCard`: WebGPU
/// does not name it to the game.
pub fn card() -> String {
    Reflect::get(&js_sys::global(), &"lurchCard".into()).ok().and_then(|v| v.as_string()).unwrap_or_default()
}

pub struct WebPlugin;

impl Plugin for WebPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, let_go.after(Frame::Read)).add_systems(Last, pace);
    }
}

/// Tells the page the frame rate to call frames at (`web/start.js`).
fn pace(cap: Res<FpsCap>, mut was: bevy::prelude::Local<f32>) {
    if *was != cap.get() {
        *was = cap.get();
        let _ = Reflect::set(&js_sys::global(), &"lurchFps".into(), &f64::from(*was).into());
    }
}

/// Escape gives the mouse back without the game hearing of it: the menu opens then.
fn let_go(t: Res<Trainer>, mut held: bevy::prelude::Local<bool>, mut out: MessageWriter<Do>) {
    let now = web_sys::window().and_then(|w| w.document()).is_some_and(|d| d.pointer_lock_element().is_some());
    if *held && !now && matches!(t.screen, Screen::Play) {
        out.write(Do(Act::Tab(Tab::Practice)));
    }
    *held = now;
}
