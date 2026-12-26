//! What is printed on the user's own keys. The layout is asked of the system at start, and
//! every letter typed corrects it, so a layout switched or not found still ends up right.

use std::collections::HashMap;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

pub type Labels = HashMap<KeyCode, String>;

/// Each letter key by its place in the X keyboard map, whatever the layout.
const PLACES: [(&str, KeyCode); 37] = {
    use KeyCode::*;
    [
        ("AD01", KeyQ), ("AD02", KeyW), ("AD03", KeyE), ("AD04", KeyR), ("AD05", KeyT), ("AD06", KeyY), ("AD07", KeyU), ("AD08", KeyI), ("AD09", KeyO), ("AD10", KeyP), ("AD11", BracketLeft), ("AD12", BracketRight),
        ("AC01", KeyA), ("AC02", KeyS), ("AC03", KeyD), ("AC04", KeyF), ("AC05", KeyG), ("AC06", KeyH), ("AC07", KeyJ), ("AC08", KeyK), ("AC09", KeyL), ("AC10", Semicolon), ("AC11", Quote),
        ("AB01", KeyZ), ("AB02", KeyX), ("AB03", KeyC), ("AB04", KeyV), ("AB05", KeyB), ("AB06", KeyN), ("AB07", KeyM), ("AB08", Comma), ("AB09", Period), ("AB10", Slash),
        ("AE11", Minus), ("AE12", Equal), ("BKSL", Backslash), ("TLDE", Backquote),
    ]
};

/// The letter key a browser calls `code`, as `KeyQ`.
pub fn place(code: &str) -> Option<KeyCode> {
    PLACES.iter().map(|p| p.1).find(|k| format!("{k:?}") == code)
}

/// An X key symbol as a character.
fn symbol(s: &str) -> Option<char> {
    let mut one = s.chars();
    if let (Some(c), None) = (one.next(), one.next()) {
        return Some(c);
    }
    if let Some(c) = s.strip_prefix('U').and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32) {
        return Some(c);
    }
    Some(match s {
        "comma" => ',',
        "period" => '.',
        "semicolon" => ';',
        "colon" => ':',
        "exclam" => '!',
        "slash" => '/',
        "backslash" => '\\',
        "apostrophe" => '\'',
        "quotedbl" => '"',
        "bracketleft" => '[',
        "bracketright" => ']',
        "parenleft" => '(',
        "parenright" => ')',
        "minus" => '-',
        "equal" => '=',
        "underscore" => '_',
        "plus" => '+',
        "less" => '<',
        "greater" => '>',
        "numbersign" => '#',
        "dollar" => '$',
        "percent" => '%',
        "ampersand" => '&',
        "asterisk" => '*',
        "at" => '@',
        "bar" => '|',
        "section" => '§',
        "degree" => '°',
        "twosuperior" => '²',
        "dead_circumflex" | "asciicircum" => '^',
        "dead_diaeresis" | "diaeresis" => '¨',
        "dead_acute" | "acute" => '´',
        "dead_grave" | "grave" => '`',
        "dead_tilde" | "asciitilde" => '~',
        "agrave" => 'à',
        "aring" => 'å',
        "adiaeresis" => 'ä',
        "ae" => 'æ',
        "ccedilla" => 'ç',
        "egrave" => 'è',
        "eacute" => 'é',
        "ntilde" => 'ñ',
        "odiaeresis" => 'ö',
        "oslash" => 'ø',
        "ograve" => 'ò',
        "ugrave" => 'ù',
        "udiaeresis" => 'ü',
        "ssharp" => 'ß',
        _ => return None,
    })
}

/// The labels a keymap as `xkbcomp` prints it gives the letter keys.
pub fn of_keymap(text: &str) -> Labels {
    let mut out = Labels::new();
    let mut key = None;
    for line in text.lines() {
        if let Some(name) = line.trim_start().strip_prefix("key <").and_then(|l| l.split('>').next()) {
            key = PLACES.iter().find(|p| p.0 == name).map(|p| p.1);
        }
        let Some(k) = key else { continue };
        let Some((_, list)) = line.rsplit_once("[").filter(|(before, _)| !before.trim_end().ends_with("symbols") && !before.trim_end().ends_with("type")) else { continue };
        let first = list.split([',', ']']).next().unwrap_or("").trim();
        if let Some(c) = symbol(first) {
            out.entry(k).or_insert_with(|| c.to_uppercase().to_string());
            key = None;
        }
    }
    out
}

/// The system's layout, as far as it says.
pub fn of_system() -> Labels {
    let display = std::env::var("DISPLAY").unwrap_or_default();
    if display.is_empty() {
        return Labels::new();
    }
    let run = std::process::Command::new("xkbcomp").args(["-w0", "-xkb", &display, "-"]).stderr(std::process::Stdio::null()).output();
    run.map(|o| of_keymap(&String::from_utf8_lossy(&o.stdout))).unwrap_or_default()
}

/// The label a key press shows its key to have.
pub fn of_press(k: &KeyboardInput) -> Option<String> {
    if !PLACES.iter().any(|p| p.1 == k.key_code) {
        return None;
    }
    let c = match &k.logical_key {
        Key::Character(c) => c.chars().next()?,
        Key::Dead(c) => (*c)?,
        _ => return None,
    };
    c.is_alphabetic().then(|| c.to_uppercase().to_string())
}
