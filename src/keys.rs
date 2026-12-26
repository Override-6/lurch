//! The input system's names of the keys and buttons.

/// ButtonCodeToString (input system `+0xc8`, `0x39f250`) for codes 1 to `0x72`, the keyboard's
/// and the mouse's (`0x1309708`).
pub const KEY_NAMES: [&str; 0x72] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9",
    "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s", "t", "u", "v", "w", "x", "y", "z",
    "KP_INS", "KP_END", "KP_DOWNARROW", "KP_PGDN", "KP_LEFTARROW", "KP_5", "KP_RIGHTARROW", "KP_HOME", "KP_UPARROW", "KP_PGUP",
    "KP_SLASH", "KP_MULTIPLY", "KP_MINUS", "KP_PLUS", "KP_ENTER", "KP_DEL",
    "[[", "]", "SEMICOLON", "'", "`", ",", ".", "/", "\\", "-", "=",
    "ENTER", "SPACE", "BACKSPACE", "TAB", "CAPSLOCK", "NUMLOCK", "ESCAPE", "SCROLLLOCK", "INS", "DEL", "HOME", "END", "PGUP", "PGDN", "PAUSE",
    "LSHIFT", "RSHIFT", "LALT", "RALT", "LCTRL", "RCTRL", "LWIN", "RWIN", "APP",
    "UPARROW", "LEFTARROW", "DOWNARROW", "RIGHTARROW",
    "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12",
    "CAPSLOCKTOGGLE", "NUMLOCKTOGGLE", "SCROLLLOCKTOGGLE", "CREDITSIGN",
    "MOUSE1", "MOUSE2", "MOUSE3", "MOUSE4", "MOUSE5", "MWHEELUP", "MWHEELDOWN",
];
