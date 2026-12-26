//! VGUI's panels laid out on a screen. Panel's ApplySettings (`0x4ca510`) gives a panel its
//! position, size, `zpos`, `visible` and `clip` from its settings, scaled from the 1920 × 1080
//! the layouts are made for; VPanel's Solve (`0x52a570`) then puts it on the screen, inside its
//! parent or pinned to a sibling.
//!
//! Not modelled: `AutoResize` and its corner offsets (`0x4c9d50`) but for a slider's drop
//! button, `usetitlesafe` (only with `panel_test_title_safe`, 0), a scheme's own proportional
//! panel (the screen is used), a panel's inset and minimum size (both taken as 0), and the size
//! of a panel with no `wide` or `tall` (a new panel's 64 × 24, `0x4c2d50`; taken as 0 here, as
//! `auto_wide_tocontents` sizes such panels later and is not modelled either).
//! Every panel is taken as proportional, as the menus are made. Painting: an ImagePanel's
//! image only as `scaleImage` draws it (all the menus' do), no tiling, rotation or frames;
//! no panel backgrounds or borders; a RUI drawn where its panel paints.

use crate::assets::keyvalues::{self, atof, atoi, strtod, Key, Kind};
use crate::assets::rpak;
use crate::assets::vgui::Panel;
use std::collections::HashMap;

use crate::rui::draw::Draws;
use crate::rui::{Frame, Globals, Rui, Topology, Ui};

pub mod keybinds;
pub mod label;
pub mod settings;
pub mod slider;

use label::Label;
use slider::{ConVarValue, Slider};

mod menu;
#[cfg(test)]
mod tests;
pub use menu::*;

/// The size the layouts are made for (`0x530d60`).
pub const BASE: (i32, i32) = (1920, 1080);

/// The pin corners by name, and where each sits as a fraction of a panel's size (`0x1314f10`,
/// `0x1314f90`).
const CORNERS: [(&str, f32, f32); 9] = [
    ("TOP_LEFT", 0.0, 0.0),
    ("TOP_RIGHT", 1.0, 0.0),
    ("BOTTOM_LEFT", 0.0, 1.0),
    ("BOTTOM_RIGHT", 1.0, 1.0),
    ("TOP", 0.5, 0.0),
    ("RIGHT", 1.0, 0.5),
    ("BOTTOM", 0.5, 1.0),
    ("LEFT", 0.0, 0.5),
    ("CENTER", 0.5, 0.5),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub wide: i32,
    pub tall: i32,
}

impl Screen {
    /// The largest 16:9 inside the screen (`0x5458f0`), what scaling reads while
    /// `vgui_EnableFixedAspectScaling` is 1, its default.
    pub fn fixed_aspect(self) -> (i32, i32) {
        let (w, h) = (self.wide as f32, self.tall as f32);
        if 1080.0 / h <= 1920.0 / w { (self.wide, (1080.0 / (1920.0 / w)) as i32) } else { ((1920.0 / (1080.0 / h)) as i32, self.tall) }
    }

    /// GetProportionalScaledValue (`0x523600`, `0x5236d0`).
    pub fn scale(self, value: i32) -> i32 {
        ((self.fixed_aspect().1 as f32 / BASE.1 as f32) * value as f32).floor() as i32
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pin {
    pub sibling: String,
    pub corner: u8,
    pub sibling_corner: u8,
}

/// A panel as laid out: `pos` is its `xpos` and `ypos` (an offset from the corner when it is
/// pinned), `abs` where Solve put it on the screen, `clip_rect` what it may draw in.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub name: String,
    pub pos: (i32, i32),
    pub size: (i32, i32),
    pub zpos: i32,
    pub visible: bool,
    pub clip: bool,
    pub pin: Option<Pin>,
    pub abs: (i32, i32),
    pub clip_rect: (i32, i32, i32, i32),
    pub children: Vec<Placed>,
}

impl Placed {
    pub fn child(&self, name: &str) -> Option<&Placed> {
        self.children.iter().find(|p| p.name.eq_ignore_ascii_case(name))
    }
}

/// The panels of a layout on a screen, solved until no pin moves.
pub fn layout(panels: &[Panel], screen: Screen) -> Vec<Placed> {
    layout_with(panels, screen, &HashMap::new())
}

/// A panel's position or size set in pixels since its settings were applied, by the scripts
/// (`Hud_SetY`) or by its parent's code (SetPos, SetBounds).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moved {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub w: Option<i32>,
    pub h: Option<i32>,
}

/// `layout` with the panels moved since.
pub fn layout_with(panels: &[Panel], screen: Screen, moved: &HashMap<Vec<usize>, Moved>) -> Vec<Placed> {
    let mut placed: Vec<Placed> = panels.iter().map(|p| apply_settings(p, (screen.wide, screen.tall), screen)).collect();
    for (path, m) in moved {
        let Some((first, rest)) = path.split_first() else { continue };
        if let Some(p) = rest.iter().try_fold(placed.get_mut(*first), |p, &i| Some(p?.children.get_mut(i))).flatten() {
            p.pos = (m.x.unwrap_or(p.pos.0), m.y.unwrap_or(p.pos.1));
            p.size = (m.w.unwrap_or(p.size.0), m.h.unwrap_or(p.size.1));
        }
    }
    let root = (0, 0, screen.wide as i16 as i32, screen.tall as i16 as i32);
    for _ in 0..16 {
        let before = placed.clone();
        solve_traverse(&mut placed, (0, 0), root);
        if placed == before {
            break;
        }
    }
    placed
}

/// `xpos` and `ypos`: `r` from the far side, `c` from the middle, `%` of the reference, else
/// scaled.
fn position(value: &str, reference: i32, screen: Screen) -> i32 {
    match value.as_bytes().first() {
        Some(b'r' | b'R') => reference - screen.scale(atoi(&value[1..])),
        Some(b'c' | b'C') => screen.scale(atoi(&value[1..])) + reference / 2,
        Some(b'%') => ((atof(&value[1..]) as f32 / 100.0) * reference as f32) as i32,
        _ => screen.scale(atoi(value)),
    }
}

/// `wide` and `tall`: `f` is the reference less the value, `%` of the reference, else scaled.
fn size(value: &str, reference: i32, screen: Screen) -> i32 {
    match value.as_bytes().first() {
        Some(b'f' | b'F') => reference - screen.scale(atoi(&value[1..])),
        Some(b'%') => ((atof(&value[1..]) as f32 / 100.0) * reference as f32) as i32,
        _ => screen.scale(atoi(value)),
    }
}

/// The layout part of `0x4ca510`, then the panel's children with its size as their parent's.
/// The reference for `r`, `c`, `f` and `%` is the screen, or the parent with
/// `proportionalToParent` 1.
fn apply_settings(p: &Panel, parent: (i32, i32), screen: Screen) -> Placed {
    let s = &p.settings;
    let int = |key: &str| s.str(key).map(atoi);
    let reference = if int("proportionalToParent") == Some(1) { parent } else { (screen.wide, screen.tall) };
    let x = s.str("xpos").map_or(0, |v| position(v, reference.0, screen));
    let y = s.str("ypos").map_or(0, |v| position(v, reference.1, screen));
    let w = s.str("wide").map_or(0, |v| size(v, reference.0, screen));
    let h = s.str("tall").map_or(0, |v| size(v, reference.1, screen));
    let corner = |key: &str| {
        let v = s.str(key).unwrap_or_default();
        CORNERS.iter().position(|c| c.0 == v).map_or(atoi(v) as u8, |i| i as u8)
    };
    let pin = s.str("pin_to_sibling").map(|name| Pin { sibling: name.to_string(), corner: corner("pin_corner_to_sibling"), sibling_corner: corner("pin_to_sibling_corner") });
    let size = (w.max(0) as i16 as i32, h.max(0) as i16 as i32);
    Placed {
        name: p.name.clone(),
        pos: (x as i16 as i32, y as i16 as i32),
        size,
        zpos: int("zpos").unwrap_or(0),
        visible: int("visible").is_none_or(|v| v != 0),
        clip: int("clip").is_none_or(|v| v != 0),
        pin,
        abs: (0, 0),
        clip_rect: (0, 0, 0, 0),
        children: p.children.iter().map(|c| apply_settings(c, size, screen)).collect(),
    }
}

/// VPanel's Solve for each panel, then its children (the surface's SolveTraverse). A pinned
/// panel reads its sibling where the last solve left it.
fn solve_traverse(panels: &mut [Placed], parent_abs: (i32, i32), parent_clip: (i32, i32, i32, i32)) {
    for i in 0..panels.len() {
        let sibling = panels[i].pin.as_ref().and_then(|pin| {
            let s = panels.iter().position(|s| s.name.eq_ignore_ascii_case(&pin.sibling))?;
            Some((panels[s].abs, panels[s].size, pin.corner, pin.sibling_corner))
        });
        let p = &mut panels[i];
        let mut local = p.pos;
        if let Some((abs, size, corner, sibling_corner)) = sibling {
            local = (
                pin_axis(abs.0 - parent_abs.0, size.0, p.size.0, CORNERS.get(sibling_corner as usize).map_or(0.0, |c| c.1), CORNERS.get(corner as usize).map_or(0.0, |c| c.1), if matches!(sibling_corner, 0 | 2 | 7) { -1 } else { 1 }, p.pos.0),
                pin_axis(abs.1 - parent_abs.1, size.1, p.size.1, CORNERS.get(sibling_corner as usize).map_or(0.0, |c| c.2), CORNERS.get(corner as usize).map_or(0.0, |c| c.2), if matches!(sibling_corner, 0 | 1 | 4) { -1 } else { 1 }, p.pos.1),
            );
        }
        let clamp = |v: i32| v.clamp(-0x7fff, 0x7fff);
        p.abs = (clamp(local.0 + parent_abs.0), clamp(local.1 + parent_abs.1));
        let mut rect = (p.abs.0, p.abs.1, clamp(p.abs.0 + p.size.0), clamp(p.abs.1 + p.size.1));
        rect.0 = rect.0.max(parent_clip.0);
        rect.1 = rect.1.max(parent_clip.1);
        rect.2 = rect.2.min(parent_clip.2).max(rect.0);
        rect.3 = rect.3.min(parent_clip.3).max(rect.1);
        p.clip_rect = if p.clip { rect } else { parent_clip };
        let (abs, clip) = (p.abs, p.clip_rect);
        solve_traverse(&mut p.children, abs, clip);
    }
}

/// One axis of a pinned panel (`0x52a570`): the sibling's corner, less the panel's own, then
/// the offset, away from the sibling on its left and top corners.
fn pin_axis(sibling_pos: i32, sibling_size: i32, own_size: i32, sibling_frac: f32, own_frac: f32, sign: i32, offset: i32) -> i32 {
    let corner = (sibling_size as f32 * sibling_frac + sibling_pos as f32) as i32;
    (((corner as f32 - own_size as f32 * own_frac) as i32) as i16).wrapping_add((sign * offset) as i16) as i32
}

/// What a panel paints, in paint order (`paint_list`). A RUI is the panel's instance, kept
/// by the caller under the panel's path (child indices from the layout's root list).
#[derive(Clone, Debug, PartialEq)]
pub enum Paint {
    Fill { rect: (i32, i32, i32, i32), color: [u8; 4], clip: (i32, i32, i32, i32) },
    Image { texture: String, rect: (i32, i32, i32, i32), color: [u8; 4], clip: (i32, i32, i32, i32) },
    Rui { path: Vec<usize> },
    /// A Label's text, drawn by a RUI made for the frame (`label::ELEMENT`).
    Text { path: Vec<usize> },
    /// A SectionedListPanel: what its rows draw (`keybinds::BindList::paints`).
    List { path: Vec<usize> },
    /// A text a panel's code draws itself, at a place in the screen.
    Label { label: Label, pos: (i32, i32), clip: (i32, i32, i32, i32) },
}

/// The paints of the visible panels: each panel, then its children in `zpos` order, kept
/// stable as VPanel's SetZPos (`0x52b6b0`) moves a panel past siblings of a greater or lesser
/// `zpos`. A panel whose clip rectangle is empty paints nothing itself, its children still
/// traversed (Panel's PaintTraverse, `0x4c4130`: the clip at `0x4c42eb`).
pub fn paint_list(panels: &[Panel], placed: &[Placed], root_clip: (i32, i32, i32, i32)) -> Vec<Paint> {
    let mut out = Vec::new();
    paint_children(panels, placed, root_clip, &mut Vec::new(), &mut out);
    out
}

fn paint_children(panels: &[Panel], placed: &[Placed], parent_clip: (i32, i32, i32, i32), path: &mut Vec<usize>, out: &mut Vec<Paint>) {
    let mut order: Vec<usize> = (0..panels.len().min(placed.len())).collect();
    order.sort_by_key(|&i| placed[i].zpos as i16);
    for i in order {
        let (panel, p) = (&panels[i], &placed[i]);
        if !p.visible {
            continue;
        }
        path.push(i);
        let (x0, y0, x1, y1) = p.clip_rect;
        match panel.class.as_str() {
            _ if x1 <= x0 || y1 <= y0 => {}
            "ImagePanel" => out.extend(image(p, &panel.settings, parent_clip)),
            "RuiPanel" | "RuiButton" => out.push(Paint::Rui { path: path.clone() }),
            "Label" => out.push(Paint::Text { path: path.clone() }),
            "SectionedListPanel" => out.push(Paint::List { path: path.clone() }),
            _ => {}
        }
        paint_children(&panel.children, &p.children, p.clip_rect, path, out);
        path.pop();
    }
}

/// `r g b a` as `%d %d %d %d`, alpha 255 when left out; None with fewer than three, which
/// the engine reads as a scheme colour's name.
fn color(text: &str) -> Option<[u8; 4]> {
    let mut v = [0i32, 0, 0, 255];
    let mut rest = text;
    let mut n = 0;
    while n < 4 {
        let t = rest.trim_start();
        let digits = t.strip_prefix(['+', '-']).unwrap_or(t);
        if !digits.starts_with(|c: char| c.is_ascii_digit()) {
            break;
        }
        v[n] = atoi(t);
        let used = t.len() - digits.len() + digits.bytes().take_while(u8::is_ascii_digit).count();
        rest = &t[used..];
        n += 1;
    }
    (3 <= n).then(|| v.map(|c| c as u8))
}

/// An ImagePanel's paint (`0x4a94f0`): `fillcolor` over the panel, then the image stretched
/// to it with `scaleImage`, tinted by `drawColor`, both clipped to the parent's clip
/// rectangle. The image is the texture `texture/NAME.rpak` (scheme GetImage `0x523a00` drops a
/// leading `material/` and a `_gen.rpak`; the texture's name is not traced, but each the menus
/// use is there).
fn image(p: &Placed, s: &Key, parent_clip: (i32, i32, i32, i32)) -> Vec<Paint> {
    let rect = (p.abs.0, p.abs.1, p.abs.0 + p.size.0, p.abs.1 + p.size.1);
    let mut out = Vec::new();
    if let Some(c) = s.str("fillcolor").and_then(color).filter(|c| c[3] != 0) {
        out.push(Paint::Fill { rect, color: c, clip: parent_clip });
    }
    if let Some(name) = s.str("image").filter(|n| !n.is_empty()) {
        let name = name.strip_prefix("material/").or_else(|| name.strip_prefix("material\\")).unwrap_or(name);
        let name = name.find("_gen.rpak").map_or(name, |at| &name[..at]);
        let color = s.str("drawColor").and_then(color).unwrap_or([255; 4]);
        out.push(Paint::Image { texture: format!("texture/{name}.rpak"), rect, color, clip: parent_clip });
    }
    out
}

/// A label's text as its TextImage keeps it (Label's ApplySettings `0x4ad440`, `0x4fee10`): a
/// `#TOKEN` localized when the token is found, else the text as written. A `%name%` dialog
/// variable is not modelled.
pub fn label_text(ui: &Ui, text: &str) -> String {
    text.strip_prefix('#').and_then(|_| ui.localized(text.as_bytes())).map_or_else(|| text.to_string(), String::from_utf16_lossy)
}

/// The bool argument each button state sets (`0x131a9d0`), by the state's index, the same as
/// its child group's in `CHILD_GROUPS`.
pub const STATE_ARGS: [Option<&str>; 7] = [None, None, Some("isDisabled"), Some("isFocused"), Some("isSelected"), Some("isLocked"), Some("isNew")];

/// A button state's argument on an instance (`0x9388b0`): set on a RuiButton's own instance and
/// on its Always group's (`0x949880`, `0x9390b0`).
pub fn set_state(ui: &Ui, rui: &mut Rui, state: usize, on: bool) {
    if let Some(Some(name)) = STATE_ARGS.get(state) {
        rui.set_bool(ui, name, on);
    }
}

/// RuiButton's paint before RuiPanel's (`0x938d80`): with `behave_as_label`, `buttonText` is the
/// label's text.
pub fn paint_button_text(ui: &Ui, rui: &mut Rui, settings: &Key, text: &str) {
    if settings.str("behave_as_label").is_some_and(|v| atoi(v) != 0) {
        rui.set_string(ui, "buttonText", text);
    }
}

/// The panel under a point (Panel's IsWithinTraverse `0x4c7fd0`): a visible panel the point is
/// in (`0x4c7f00`: its `polyShape`, else its clip rectangle), then its children from the last
/// painted to the first, else itself unless it has `mouseEnabled` 0. A RuiPanel never is: its
/// A point within a panel's clip rectangle, left and top included, right and bottom not
/// (`0x4c7f00` without a shape).
fn within(p: &Placed, (x, y): (i32, i32)) -> bool {
    let (x0, y0, x1, y1) = p.clip_rect;
    x0 <= x && x < x1 && y0 <= y && y < y1
}

/// constructor (`0x938950`) sets the flag `mouseEnabled` 0 sets, and no setting clears it.
pub fn panel_at(panels: &[Panel], placed: &[Placed], x: i32, y: i32) -> Option<Vec<usize>> {
    let mut path = Vec::new();
    within_children(panels, placed, x, y, &mut path).then_some(path)
}

fn within_children(panels: &[Panel], placed: &[Placed], x: i32, y: i32, path: &mut Vec<usize>) -> bool {
    let mut order: Vec<usize> = (0..panels.len().min(placed.len())).collect();
    order.sort_by_key(|&i| placed[i].zpos as i16);
    for &i in order.iter().rev() {
        let (panel, p) = (&panels[i], &placed[i]);
        let (x0, y0, x1, y1) = p.clip_rect;
        let within = match panel.settings.str("polyShape").filter(|s| !s.is_empty()) {
            Some(shape) => within_shape(&poly_shape(shape), p, x, y),
            None => !(x < x0 || y < y0 || x1 <= x || y1 <= y),
        };
        if !p.visible || !within {
            continue;
        }
        path.push(i);
        if within_children(&panel.children, &p.children, x, y, path) {
            return true;
        }
        if panel.class != "RuiPanel" && panel.settings.str("mouseEnabled").is_none_or(|v| atoi(v) != 0) {
            return true;
        }
        path.pop();
    }
    false
}

/// A `polyShape` as VPanel keeps it (ApplySettings `0x4cb03c`, `0x52af90`, `0x52a260`): the
/// points, fractions of the panel's size, read as `x y` pairs of `atof`s split at spaces and
/// commas; then for each edge in turn, its unit normal `(−dy, dx) / max(|d|, FLT_MIN)` unless
/// one kept already is within 0.001 of parallel (`1 − |dot|`), each with the span of the points
/// along it.
pub fn poly_shape(text: &str) -> Vec<([f32; 2], [f32; 2])> {
    let numbers: Vec<f32> = text.split([' ', ',']).filter(|t| !t.is_empty()).map(|t| atof(t) as f32).collect();
    let points: Vec<[f32; 2]> = numbers.chunks(2).map(|c| [c[0], c.get(1).copied().unwrap_or(0.0)]).collect();
    let mut axes: Vec<[f32; 2]> = Vec::new();
    for (i, p) in points.iter().enumerate() {
        let q = points[(i + 1) % points.len()];
        let (dy, dx) = (q[1] - p[1], q[0] - p[0]);
        let ny = -dy;
        let len = (dx * dx + ny * ny).sqrt();
        let inv = 1.0 / if len > f32::MIN_POSITIVE { len } else { f32::MIN_POSITIVE };
        let n = [ny * inv, dx * inv];
        if !axes.iter().any(|a| 0.001 > (1.0 - (n[1] * a[1] + n[0] * a[0]).abs()) as f64) {
            axes.push(n);
        }
    }
    axes.into_iter()
        .map(|a| {
            let mut span = [f32::MAX, -f32::MAX];
            for p in &points {
                let d = p[1] * a[1] + p[0] * a[0];
                if span[0] > d {
                    span[0] = d;
                }
                if d > span[1] {
                    span[1] = d;
                }
            }
            (a, span)
        })
        .collect()
}

/// VPanel's IsWithin (`0x52b0e0`): the point over the panel's rectangle in 0 to 1 both ways,
/// edges in, then within each axis's span.
fn within_shape(shape: &[([f32; 2], [f32; 2])], p: &Placed, x: i32, y: i32) -> bool {
    let u = (x - p.abs.0) as f32 / p.size.0 as f32;
    let v = (y - p.abs.1) as f32 / p.size.1 as f32;
    if 0.0 > u || u > 1.0 || 0.0 > v || v > 1.0 {
        return false;
    }
    shape.iter().all(|(a, span)| {
        let d = v * a[1] + u * a[0];
        !(span[0] > d) && !(d > span[1])
    })
}

/// A button's state bits, by `CHILD_GROUPS` index, as Button's constructor sets them
/// (`0x497820`): Always only.
pub const NEW_BUTTON: u32 = 1;

/// The cursor entering a button (`0x498450`) or its taking the keyboard focus (`0x498650`):
/// Normal off, Focused when enabled, Disabled when not. The button becomes the one focused
/// button; the one before it gets `unfocused` (`0x498040`).
pub fn focused(state: u32, enabled: bool) -> u32 {
    with(with(with(state, 1, false), 3, enabled), 2, !enabled)
}

/// The cursor leaving a button (`0x498500`), or its losing the focus (`0x497fc0`): Normal when
/// enabled, Focused off, Disabled when not.
pub fn unfocused(state: u32, enabled: bool) -> u32 {
    with(with(with(state, 1, enabled), 3, false), 2, !enabled)
}

fn with(state: u32, bit: u32, on: bool) -> u32 {
    if on { state | 1 << bit } else { state & !(1 << bit) }
}

/// A BaseModHybridButton's sound keys (`0x131aa60`), in its slots' order. Its constructor
/// (`0x944b10`) leaves every slot `__invalid__`; ApplySettings (`0x946bf0`) takes each key the
/// block (or its template) has, an empty one included.
const SOUND_KEYS: [&str; 10] = [
    "sound_back",
    "sound_accept",
    "sound_invalid",
    "sound_countdown",
    "sound_focus",
    "sound_click",
    "sound_deny",
    "sound_mutedeny",
    "sound_title_click1",
    "sound_title_click2",
];
/// What a slot still `__invalid__` plays (`0x92d7b0`): none for the countdown and the title clicks.
const DEFAULT_SOUNDS: [Option<&str>; 8] = [
    Some("UI_Menu_Back"),
    Some("UI_Menu_Accept"),
    Some("Menu.Invalid"),
    None,
    Some("UI_Menu_Focus"),
    Some("Menu.Click"),
    Some("UI_Menu_Deny"),
    Some("Menu.Mute.Deny"),
];
const ACCEPT: usize = 1;
const INVALID: usize = 2;
const FOCUS: usize = 4;
const DENY: usize = 6;
/// The Locked state's bit (`childGroupLocked`).
const LOCKED: u32 = 5;
/// The sound a SliderControl plays when the cursor enters it (`0x94f870`) and when its value
/// changes other than by a drag (SetValue, `0x94dd90`).
const SLIDER_FOCUS: &str = "UI_Menu_Focus";
const SLIDER_ACCEPT: &str = "UI_Menu_Accept";

fn is_hybrid(class: &str) -> bool {
    matches!(class, "BaseModHybridButton" | "RuiButton")
}

/// The element a RuiPanel's `rui` names (`0x720ea0`): `ui/` first, `.rpak` last, found by the
/// name's GUID.
pub fn element<'a>(ui: &'a Ui, path: &str) -> Option<&'a str> {
    let ok = path.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("ui/")) && path.rsplit(['/', '\\']).next().and_then(|f| f.rfind('.').map(|d| &f[d..])).is_some_and(|e| e.eq_ignore_ascii_case(".rpak"));
    let g = rpak::guid(path);
    ok.then(|| ui.lib.elements.keys().find(|n| rpak::guid(&format!("ui/{n}.rpak")) == g).map(String::as_str)).flatten()
}

/// A RuiPanel's or RuiButton's instance (`0x938b10`, `0x937ef0`): the element in draw group 0
/// with sort key 0, its `ruiArgs` set by their KeyValues type.
pub fn create_rui(ui: &Ui, settings: &Key) -> Option<Rui> {
    let mut rui = ui.create(element(ui, settings.str("rui")?)?, 0, 0)?;
    for k in settings.find("ruiArgs").map_or(&[][..], Key::keys) {
        let keyvalues::Value::Str(v) = &k.value else { continue };
        match keyvalues::kind(v) {
            Kind::Str => {
                let _ = rui.set_string(ui, &k.name, v) || [4, 3, 2].into_iter().any(|n| floats(v, n).is_some_and(|f| rui.set_floats(ui, &k.name, &f[..n])));
            }
            Kind::Int(i) => {
                let _ = rui.set_int(ui, &k.name, i) || rui.set_bool(ui, &k.name, i != 0);
            }
            Kind::Float(f) => {
                rui.set_float(ui, &k.name, f);
            }
            Kind::Uint64(_) => {}
        }
    }
    Some(rui)
}

/// `sscanf` of `n` `%f`s: all of them, or None.
fn floats(text: &str, n: usize) -> Option<[f32; 4]> {
    let mut out = [0.0; 4];
    let mut rest = text;
    for v in out.iter_mut().take(n) {
        let (f, used) = strtod(rest);
        if used == 0 {
            return None;
        }
        *v = f as f32;
        rest = &rest[used..];
    }
    Some(out)
}

/// What RuiPanel's paint sets each frame (`0x938b00`; RuiButton's `0x938d80` the same after
/// its `buttonText`): the resolution, `actualRes`, `clipRect` with `clipRui`, and the topology
/// the frame runs with. `target` is the render target's size.
pub fn paint_rui(ui: &Ui, rui: &mut Rui, p: &Placed, settings: &Key, screen: Screen, target: (i32, i32)) -> Topology {
    let (x, y) = (p.abs.0 as f32, p.abs.1 as f32);
    let (w, h) = p.size;
    if 0 < w && 0 < h {
        let tall = screen.fixed_aspect().1 as f32;
        rui.size = [w as f32 * (1080.0 / tall), h as f32 * (1080.0 / tall)];
        rui.inv_size = [1.0 / rui.size[0], 1.0 / rui.size[1]];
    }
    let res = [((1920.0 / target.0 as f32) * w as f32).round_ties_even() as i32 as f32, ((1080.0 / target.1 as f32) * h as f32).round_ties_even() as i32 as f32];
    rui.set_floats(ui, "actualRes", &res);
    if settings.str("clipRui").is_none_or(|v| atoi(v) != 0) {
        let own = ui.lib.elements.get(&rui.name).map_or([0.0; 2], |e| e.size);
        let (cx0, cy0, cx1, cy1) = p.clip_rect;
        let (wf, hf) = (w as f32, h as f32);
        rui.set_floats(ui, "clipRect", &[(cx0 as f32 - x) / wf, (cy0 as f32 - y) / hf, (own[0] / wf) * (cx1 - cx0) as f32, (own[1] / hf) * (cy1 - cy0) as f32]);
    }
    Topology { org: [x, y, 0.0], right: [w as f32, 0.0, 0.0], down: [0.0, h as f32, 0.0] }
}
