//! A menu as the engine keeps it between frames: buttons, lists, sliders, focus and paint.

use super::*;

/// A menu as the engine keeps it between frames: its panels, the RUI instance each RuiPanel
/// and RuiButton made, the buttons' states and the button under the cursor.
pub struct Menu {
    pub panels: Vec<Panel>,
    pub placed: Vec<Placed>,
    ruis: HashMap<Vec<usize>, Rui>,
    texts: HashMap<Vec<usize>, String>,
    states: HashMap<Vec<usize>, u32>,
    pub lists: HashMap<Vec<usize>, ListButton>,
    pub sliders: HashMap<Vec<usize>, Slider>,
    /// `SliderControl.InsetX` from the scheme's `BaseSettings` (`0x94ee50`), before scaling; 0
    /// until `apply_scheme`, as a slider's constructor leaves it.
    slider_inset: i32,
    /// Each Label's text as its ApplySettings and ApplySchemeSettings leave it, and the
    /// scheme's `Label.RuiFontHeight` for buttons without a `fontHeight`.
    pub labels: HashMap<Vec<usize>, Label>,
    label_font_height: i32,
    moved: HashMap<Vec<usize>, Moved>,
    /// The button with the focus: the one under the cursor, or a slider's `BtnDropButton`.
    pub hovered: Option<Vec<usize>>,
    /// The slider under the cursor, highlighted, and the one the left button went down on.
    under_slider: Option<Vec<usize>>,
    captured: Option<Vec<usize>>,
    /// The names handed to the surface's PlaySound (`0x5460a0`) since the shell last took them.
    pub sounds: Vec<String>,
    pub bind_list: Option<keybinds::BindList>,
}

/// A DialogListButton: a BaseModHybridButton whose `style` is 3 in the scheme
/// (`DialogListButton.Style`, the only style that is), the switch rows of the settings menu.
/// ApplySettings (`0x946bf0`) reads its `ConVar` and the choices of its `list`, and finds its
/// children named `RightButton`, `LeftButton` and `ValueButton` (the case aside).
#[derive(Clone, Debug, PartialEq)]
pub struct ListButton {
    pub convar: Option<String>,
    /// Each choice's label (the key's name) and value (as `GetString` (`0x474ae0`) gives it:
    /// a number typed by the KeyValues as `%d` or `%f`).
    pub items: Vec<(String, String)>,
    /// The choice shown (`+0x4a8`).
    pub index: i32,
}

impl ListButton {
    pub(super) fn new(settings: &Key) -> Option<ListButton> {
        let convar = settings.str("ConVar").map(String::from);
        let items = match settings.find("list").map(|k| &k.value) {
            Some(keyvalues::Value::Block(keys)) => keys
                .iter()
                .map(|k| {
                    let text = match &k.value {
                        keyvalues::Value::Str(s) => s.as_str(),
                        keyvalues::Value::Block(_) => "",
                    };
                    let value = match keyvalues::kind(text) {
                        Kind::Int(i) => i.to_string(),
                        Kind::Float(f) => format!("{:.6}", f as f64),
                        Kind::Uint64(u) => (u as i64).to_string(),
                        Kind::Str => text.to_string(),
                    };
                    (k.name.clone(), value)
                })
                .collect(),
            _ => Vec::new(),
        };
        Some(ListButton { convar, items, index: 0 })
    }

    /// The choice the ConVar holds (`0x9495a0`, run from RuiButton's paint, `0x938d95`): the
    /// first whose value is the ConVar's string, else the one nearest its float. A value whose
    /// `atof` and the ConVar's float are both 0 counts only when it holds the ConVar's string
    /// (`strstr`), and is then nearest.
    pub fn sync(&mut self, string: &str, float: f32) {
        let mut best = f32::MAX;
        self.index = 0;
        for (i, (_, value)) in self.items.iter().enumerate() {
            if value == string {
                self.index = i as i32;
                return;
            }
            let v = atof(value) as f32;
            if float == 0.0 && v == 0.0 {
                if value.contains(string) {
                    self.index = i as i32;
                    best = 0.0;
                }
            } else {
                let d = (v - float).abs();
                if d < best {
                    self.index = i as i32;
                    best = d;
                }
            }
        }
    }

    /// A command from a child (`0x948300`): `DialogListNext` and `DialogListPrev` step to the
    /// next or previous choice round the list, `DialogListSelect<n>` picks choice `n`. Whether
    /// the choice is made (`0x948d70`): a step that lands where it started is not, a pick
    /// always is; none for a command it does not take.
    pub fn command(&mut self, command: &str) -> Option<bool> {
        let count = self.items.len() as i32;
        let step = if command.eq_ignore_ascii_case("DialogListNext") {
            1
        } else if command.eq_ignore_ascii_case("DialogListPrev") {
            -1
        } else {
            0
        };
        if step == 0 {
            let n = command.get(..16).filter(|p| p.eq_ignore_ascii_case("DialogListSelect")).map(|_| atoi(&command[16..]))?;
            if command.len() < 17 || n < 0 || count <= n {
                return None;
            }
            self.index = n;
        } else {
            if count <= 0 {
                return None;
            }
            let i = (count + step + self.index) % count;
            if i == self.index {
                return Some(false);
            }
            self.index = i;
        }
        Some(true)
    }

    /// The ConVar and the value of the choice shown.
    pub fn choice(&self) -> Option<(String, String)> {
        let value = self.items.get(self.index as usize)?.1.clone();
        self.convar.clone().map(|c| (c, value))
    }
}

/// The classes Button's state handling runs for.
fn is_button(class: &str) -> bool {
    matches!(class, "Button" | "BaseModHybridButton" | "RuiButton")
}

impl Menu {
    pub fn new(panels: Vec<Panel>) -> Menu {
        let (mut lists, mut sliders) = (HashMap::new(), HashMap::new());
        fn walk(panels: &[Panel], path: &mut Vec<usize>, lists: &mut HashMap<Vec<usize>, ListButton>, sliders: &mut HashMap<Vec<usize>, Slider>) {
            for (i, p) in panels.iter().enumerate() {
                path.push(i);
                if is_button(&p.class) && p.settings.str("style").is_some_and(|s| s.eq_ignore_ascii_case("DialogListButton")) {
                    lists.extend(ListButton::new(&p.settings).map(|l| (path.clone(), l)));
                }
                if p.class == "SliderControl" {
                    sliders.insert(path.clone(), Slider::new(&p.settings));
                }
                walk(&p.children, path, lists, sliders);
                path.pop();
            }
        }
        walk(&panels, &mut Vec::new(), &mut lists, &mut sliders);
        Menu {
            panels,
            placed: Vec::new(),
            ruis: HashMap::new(),
            texts: HashMap::new(),
            states: HashMap::new(),
            lists,
            sliders,
            slider_inset: 0,
            labels: HashMap::new(),
            label_font_height: 0,
            moved: HashMap::new(),
            hovered: None,
            under_slider: None,
            captured: None,
            sounds: Vec::new(),
            bind_list: None,
        }
    }

    /// What the panels' ApplySchemeSettings read from the scheme: a slider's inset, each
    /// Label's face, height and colour.
    pub fn apply_scheme(&mut self, ui: &Ui, scheme: &crate::assets::vgui::Scheme) {
        self.slider_inset = scheme.base.str("SliderControl.InsetX").map_or(0, atoi);
        self.label_font_height = scheme.base.str("Label.RuiFontHeight").map_or(0, atoi);
        fn walk(ui: &Ui, scheme: &crate::assets::vgui::Scheme, panels: &[Panel], path: &mut Vec<usize>, out: &mut HashMap<Vec<usize>, Label>) {
            for (i, p) in panels.iter().enumerate() {
                path.push(i);
                if p.class == "Label" {
                    out.insert(path.clone(), Label::new(ui, &p.settings, scheme));
                }
                walk(ui, scheme, &p.children, path, out);
                path.pop();
            }
        }
        let mut labels = HashMap::new();
        walk(ui, scheme, &self.panels, &mut Vec::new(), &mut labels);
        self.labels = labels;
    }

    /// Each DialogListButton's choice from its ConVar (`0x9495a0`), `convar` giving a ConVar's
    /// string and float; then its children's arguments (`0x9456e0`, from BaseModHybridButton's
    /// paint, `0x94651d`): the `ValueButton` shows the choice's label with `itemCount` and
    /// `selectedIndex`; `LeftButton` and `RightButton` are selected for choice 0 and 1 and,
    /// with more than one choice, show those two labels.
    pub fn sync_lists(&mut self, ui: &Ui, convar: &dyn Fn(&str) -> Option<(String, f32)>) {
        let paths: Vec<Vec<usize>> = self.lists.keys().cloned().collect();
        for path in paths {
            let list = self.lists.get_mut(&path).unwrap();
            if let Some((s, f)) = list.convar.as_deref().and_then(convar) {
                list.sync(&s, f);
            }
            let list = list.clone();
            let Some(item) = usize::try_from(list.index).ok().and_then(|i| list.items.get(i)) else { continue };
            let child = |m: &Menu, name: &str| m.panel(&path).and_then(|p| p.children.iter().position(|c| c.name.eq_ignore_ascii_case(name))).map(|i| [&path[..], &[i]].concat());
            if let Some(v) = child(self, "ValueButton")
                && let Some(rui) = self.rui(ui, &v)
            {
                rui.set_string(ui, "buttonText", &item.0);
                rui.set_int(ui, "itemCount", list.items.len() as i32);
                rui.set_int(ui, "selectedIndex", list.index);
            }
            for (name, choice) in [("RightButton", 1), ("LeftButton", 0)] {
                if let Some(b) = child(self, name)
                    && let Some(rui) = self.rui(ui, &b)
                {
                    rui.set_bool(ui, "isSelected", list.index == choice);
                    if list.items.len() > 1 {
                        rui.set_string(ui, "buttonText", &list.items[choice as usize].0);
                    }
                }
            }
        }
    }

    /// A click on the button under the cursor. Going down on it (BaseModHybridButton's
    /// OnMousePressed, `0x945050`): when enabled, its accept sound, or its deny sound while
    /// Locked, unless `hasScriptSound` leaves the sound to the scripts. Then its `command` to the
    /// DialogListButton it belongs to (the children BaseModHybridButton finds send it their
    /// actions), which plays its own accept sound on a choice made and its invalid sound on a
    /// step that lands where it started (`0x948d70`); the ConVar write that makes, if any.
    ///
    /// Not modelled: a press on a DialogListButton itself, whose sides step its choice.
    pub fn click(&mut self) -> Option<(String, String)> {
        let path = self.hovered.clone().filter(|_| self.under_slider.is_none())?;
        let script_sound = self.panel(&path)?.settings.str("hasScriptSound").is_some_and(|v| atoi(v) != 0);
        if self.enabled(&path) && !script_sound && !self.lists.contains_key(&path) {
            let locked = self.states.get(&path).unwrap_or(&NEW_BUTTON) >> LOCKED & 1 != 0;
            self.play(&path, if locked { DENY } else { ACCEPT });
        }
        let command = self.panel(&path)?.settings.str("command")?.to_string();
        let parent = &path[..path.len() - 1];
        if self.panel(parent).is_none() || !self.enabled(parent) {
            return None;
        }
        let made = self.lists.get_mut(parent)?.command(&command)?;
        self.play(parent, if made { ACCEPT } else { INVALID });
        made.then(|| self.lists[parent].choice()).flatten()
    }

    pub(super) fn enabled(&self, path: &[usize]) -> bool {
        self.panel(path).is_some_and(|p| p.settings.str("enabled").is_none_or(|v| atoi(v) != 0))
    }

    /// A button's sound for a slot (`0x9499f0`): its key's name, or the slot's default while the
    /// key is unset; an empty key plays nothing.
    fn play(&mut self, path: &[usize], slot: usize) {
        let Some(p) = self.panel(path).filter(|p| is_hybrid(&p.class)) else { return };
        let name = match p.settings.str(SOUND_KEYS[slot]).unwrap_or("__invalid__") {
            "__invalid__" => DEFAULT_SOUNDS.get(slot).copied().flatten(),
            "" => None,
            s => Some(s),
        };
        self.sounds.extend(name.map(String::from));
    }

    /// The path of the panel reached by `names` from the first root.
    pub fn find(&self, names: &[&str]) -> Option<Vec<usize>> {
        let mut path = vec![0];
        let mut list = &self.panels.first()?.children;
        for n in names {
            let i = list.iter().position(|p| p.name.eq_ignore_ascii_case(n))?;
            path.push(i);
            list = &list[i].children;
        }
        Some(path)
    }

    pub fn panel(&self, path: &[usize]) -> Option<&Panel> {
        let (first, rest) = path.split_first()?;
        rest.iter().try_fold(self.panels.get(*first)?, |p, &i| p.children.get(i))
    }

    fn panel_mut(&mut self, path: &[usize]) -> Option<&mut Panel> {
        let (first, rest) = path.split_first()?;
        rest.iter().try_fold(self.panels.get_mut(*first)?, |p, &i| p.children.get_mut(i))
    }

    pub fn placed_at(&self, path: &[usize]) -> Option<&Placed> {
        let (first, rest) = path.split_first()?;
        rest.iter().try_fold(self.placed.get(*first)?, |p, &i| p.children.get(i))
    }

    /// `Hud_SetVisible`.
    pub fn set_visible(&mut self, path: &[usize], on: bool) {
        if let Some(p) = self.panel_mut(path) {
            p.settings.set("visible", if on { "1" } else { "0" });
        }
    }

    /// `RHud_SetText` (`_menu_utility.nut`) on a RUI panel: the text into its `buttonText`.
    pub fn set_text(&mut self, ui: &Ui, path: &[usize], text: &str) {
        if let Some(rui) = self.ruis.get_mut(path) {
            rui.set_string(ui, "buttonText", text);
        }
        self.texts.insert(path.to_vec(), text.to_string());
    }

    /// The panels laid out, then each slider's children placed as its code places them, and the
    /// panels solved again.
    pub fn layout(&mut self, ui: &Ui, screen: Screen) {
        self.placed = layout_with(&self.panels, screen, &self.moved);
        self.size_labels(ui, screen);
        let paths: Vec<Vec<usize>> = self.sliders.keys().cloned().collect();
        let before = self.moved.clone();
        for path in paths {
            self.place_slider(&path, screen);
        }
        if self.moved != before {
            self.placed = layout_with(&self.panels, screen, &self.moved);
        }
    }

    /// Each Label with `auto_wide_tocontents` or `auto_tall_tocontents` sized to its content
    /// (`0x4ae230`), and each RuiButton with `behave_as_label` and `auto_wide_tocontents`
    /// (RuiButton's ApplySettings `0x938ee0`, its content `0x939100`), then the panels solved
    /// again.
    fn size_labels(&mut self, ui: &Ui, screen: Screen) {
        let before = self.moved.clone();
        let mut buttons = Vec::new();
        fn walk(panels: &[Panel], path: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
            for (i, p) in panels.iter().enumerate() {
                path.push(i);
                let on = |k: &str| p.settings.str(k).is_some_and(|v| atoi(v) > 0);
                if p.class == "RuiButton" && on("behave_as_label") && on("auto_wide_tocontents") {
                    out.push(path.clone());
                }
                walk(&p.children, path, out);
                path.pop();
            }
        }
        walk(&self.panels, &mut Vec::new(), &mut buttons);
        for path in buttons {
            let (Some(panel), Some(p)) = (self.panel(&path), self.placed_at(&path)) else { continue };
            let s = &panel.settings;
            let text = self.texts.get(&path).cloned().unwrap_or_else(|| label_text(ui, s.str("labelText").unwrap_or_default()));
            let face = label::face(ui, s.str("ruiFont").unwrap_or_default());
            let font_height = s.str("fontHeight").map(atoi).filter(|&h| h != -1).unwrap_or(self.label_font_height);
            let default_height = s.str("ruiDefaultHeight").map_or(p.size.1, atoi);
            let w = label::button_width(ui, &text, face, font_height, default_height, p.size.1);
            self.moved.entry(path).or_default().w = Some(w);
        }
        for (path, label) in &self.labels {
            if !(label.auto.0 || label.auto.1) {
                continue;
            }
            let (w, h) = label.size_to_contents(label.content(ui, screen), screen);
            let m = self.moved.entry(path.clone()).or_default();
            if label.auto.0 {
                m.w = Some(w);
            }
            if label.auto.1 {
                m.h = Some(h);
            }
        }
        if self.moved != before {
            self.placed = layout_with(&self.panels, screen, &self.moved);
        }
    }

    /// `UpdateFooterElems` with the mouse (`_footer.nut`): the mouse labels of the footer options
    /// the top panel shows, each localized onto the next `LeftRuiFooterButton` (`SetFooterText`:
    /// `Hud_SetText`, shown, enabled as each is clickable), the rest hidden, and every
    /// `RightRuiFooterButton` hidden, as no right option shows in a match.
    pub fn set_footer(&mut self, ui: &Ui, labels: &[&str]) {
        for i in 0.. {
            let Some(path) = self.find(&["FooterButtons", &format!("RightRuiFooterButton{i}")]) else { break };
            self.set_visible(&path, false);
        }
        for i in 0.. {
            let Some(path) = self.find(&["FooterButtons", &format!("LeftRuiFooterButton{i}")]) else { break };
            match labels.get(i) {
                Some(l) => {
                    self.set_text(ui, &path, &label_text(ui, l));
                    self.set_visible(&path, true);
                    self.set(&path, "enabled", "1");
                }
                None => self.set_visible(&path, false),
            }
        }
    }

    /// `Hud_SetY`: the panel's `y` in pixels, kept over its layout's.
    pub fn set_y(&mut self, path: &[usize], y: i32) {
        self.moved.entry(path.to_vec()).or_default().y = Some(y);
    }

    /// A slider's children as its code sets them, in pixels. ApplySettings (`0x94e570`) gives the
    /// slider `BtnDropButton`'s height, centred on where it was. EditablePanel's PerformLayout
    /// (`0x49ebc0`) stretches `BtnDropButton` across it: `autoResize` 1 from the top left, its
    /// offsets taken (`0x4c9d50`) while it and the slider were both a new panel's 64 wide
    /// (`0x4c2d50`). Then `0x94e240`: `PrgValue` at the right, its right edge the inset from the
    /// slider's, centred down it; `PnlDefaultMark` centred on the default's place along the bar,
    /// at the top.
    fn place_slider(&mut self, path: &[usize], screen: Screen) {
        let Some(p) = self.placed_at(path).cloned() else { return };
        let child = |name: &str| p.children.iter().position(|c| c.name.eq_ignore_ascii_case(name)).map(|i| ([path, &[i]].concat(), p.children[i].clone()));
        let (w, mut h) = p.size;
        if let Some((_, drop)) = child("BtnDropButton") {
            let m = self.moved.entry(path.to_vec()).or_default();
            if m.h.is_none() {
                m.y = Some(m.y.unwrap_or(p.pos.1) - (drop.size.1 - h) / 2);
                m.h = Some(drop.size.1);
            }
            h = drop.size.1;
        }
        if let Some((at, _)) = child("BtnDropButton") {
            let m = self.moved.entry(at).or_default();
            (m.x, m.y, m.w) = (Some(0), Some(0), Some(w));
        }
        let Some((prg, bar)) = child("PrgValue") else { return };
        let x = (screen.scale(self.slider_inset) - bar.size.0) + w;
        let m = self.moved.entry(prg).or_default();
        (m.x, m.y) = (Some(x), Some(h / 2 - bar.size.1 / 2));
        let Some(slider) = self.sliders.get(path) else { return };
        let f = slider.default_fraction();
        if let Some((at, mark)) = child("PnlDefaultMark") {
            let m = self.moved.entry(at).or_default();
            (m.x, m.y) = (Some((bar.size.0 as f32 * f + x as f32 - (mark.size.0 / 2) as f32) as i32), Some(0));
        }
    }

    /// The instance a RuiPanel or RuiButton made (`0x937ef0`), made now if it was not yet: with
    /// the text and state arguments set before.
    pub fn rui(&mut self, ui: &Ui, path: &[usize]) -> Option<&mut Rui> {
        if !self.ruis.contains_key(path) {
            let panel = self.panel(path)?;
            let mut rui = create_rui(ui, &panel.settings)?;
            if let Some(t) = self.texts.get(path) {
                rui.set_string(ui, "buttonText", t);
            }
            let state = *self.states.get(path).unwrap_or(&NEW_BUTTON);
            for bit in 0..STATE_ARGS.len() {
                if state >> bit & 1 != 0 {
                    set_state(ui, &mut rui, bit, true);
                }
            }
            self.ruis.insert(path.to_vec(), rui);
        }
        self.ruis.get_mut(path)
    }

    /// The first panel named `name` under `path`, depth first.
    pub fn descendant(&self, path: &[usize], name: &str) -> Option<Vec<usize>> {
        let p = self.panel(path)?;
        for (i, c) in p.children.iter().enumerate() {
            let at = [path, &[i]].concat();
            if c.name.eq_ignore_ascii_case(name) {
                return Some(at);
            }
            if let Some(found) = self.descendant(&at, name) {
                return Some(found);
            }
        }
        None
    }

    /// `Hud_GetChild`: the child of `path` named `name`.
    pub fn child(&self, path: &[usize], name: &str) -> Option<Vec<usize>> {
        let i = self.panel(path)?.children.iter().position(|c| c.name.eq_ignore_ascii_case(name))?;
        Some([path, &[i]].concat())
    }

    /// `Hud_SetSelected` (SetSelected `0x497b30`): the Selected state.
    pub fn set_selected(&mut self, ui: &Ui, path: &[usize], on: bool) {
        self.change_state(ui, path, |s, _| with(s, 4, on));
    }

    /// A setting the scripts change (`Hud_SetWidth`, `Hud_SetY`, ...), in the layout's units.
    pub fn set(&mut self, path: &[usize], key: &str, value: &str) {
        if let Some(p) = self.panel_mut(path) {
            p.settings.set(key, value);
        }
    }

    /// The cursor at `x`, `y` (`0x498450`, `0x498500`): a button it enters takes the focus and the
    /// one it left loses it, each with its state arguments set. An enabled BaseModHybridButton
    /// the cursor enters plays its focus sound (`0x948f70`).
    ///
    /// A slider the cursor enters is highlighted (`0x94fc10`, `0x94fc60`), plays its focus sound
    /// (`0x94f870`) and its `BtnDropButton` takes the focus (NavigateTo, `0x4d3460`); one it
    /// leaves is not highlighted (`0x94fc30`, `0x94fe00`).
    ///
    /// Not modelled: the focus sound's other conditions (`0x948f70`): no flyout open (`+0x484`),
    /// the button not already holding the keyboard focus, which the cursor's buttons here never
    /// do, and the focused panel's leave (`+0x238`, true for every panel here).
    pub fn hover(&mut self, ui: &Ui, x: i32, y: i32) {
        let under = panel_at(&self.panels, &self.placed, x, y);
        let slider = under.clone().filter(|p| self.sliders.contains_key(p));
        if slider != self.under_slider {
            if let Some(old) = self.under_slider.take() {
                self.highlight(ui, &old, false);
            }
            if let Some(new) = &slider {
                self.highlight(ui, new, true);
                self.sounds.push(SLIDER_FOCUS.into());
            }
            self.under_slider = slider.clone();
        }
        let entered = under.filter(|p| self.panel(p).is_some_and(|p| is_button(&p.class)));
        let at = match entered.clone() {
            Some(button) => Some(button),
            None => slider.and_then(|s| self.child(&s, "BtnDropButton")),
        };
        if at == self.hovered {
            return;
        }
        if let Some(old) = self.hovered.take() {
            self.change_state(ui, &old, unfocused);
        }
        if let Some(new) = &at {
            self.change_state(ui, new, focused);
        }
        if let Some(b) = entered.filter(|b| self.enabled(b)) {
            self.play(&b, FOCUS);
        }
        self.hovered = at;
    }

    /// A slider highlighted or not (`0x94fc60`, `0x94fe00`): `isFocused` on `BtnDropButton`'s
    /// and `PrgValue`'s instances.
    fn highlight(&mut self, ui: &Ui, slider: &[usize], on: bool) {
        for name in ["BtnDropButton", "PrgValue"] {
            if let Some(at) = self.child(slider, name)
                && let Some(rui) = self.rui(ui, &at)
            {
                rui.set_bool(ui, "isFocused", on);
            }
        }
    }

    /// Each slider as its paint leaves it (`0x950180`): the value taken from its ConVar when that
    /// differs (SetValue forced, so kept within the range); then `PrgValue`'s `progress` and
    /// `LblSliderText`'s text from it. The ConVar writes that makes: SetValue hands the ConVar
    /// the value, which differs from the ConVar's only when the range clamped it.
    pub fn sync_sliders(&mut self, ui: &Ui, convar: &dyn Fn(&str) -> Option<ConVarValue>) -> Vec<(String, f32)> {
        let mut writes = Vec::new();
        let paths: Vec<Vec<usize>> = self.sliders.keys().cloned().collect();
        for path in paths {
            let slider = self.sliders.get_mut(&path).unwrap();
            let c = slider.convar.as_deref().and_then(convar);
            slider.default = slider.default_convar.as_deref().and_then(convar).or(c).map(|c| c.default);
            if let Some(c) = c
                && c.float != slider.value
            {
                slider.set(c.float, true);
                if slider.value != c.float {
                    writes.extend(slider.convar.clone().map(|n| (n, slider.value)));
                }
            }
            let slider = slider.clone();
            self.paint_slider(ui, &path, &slider, c);
        }
        writes
    }

    /// What SetValue and its label (`0x94ff80`) set on a slider's instances.
    fn paint_slider(&mut self, ui: &Ui, path: &[usize], slider: &Slider, c: Option<ConVarValue>) {
        if let Some(at) = self.child(path, "PrgValue")
            && let Some(rui) = self.rui(ui, &at)
        {
            rui.set_float(ui, "progress", slider.fraction());
        }
        if let Some(at) = self.child(path, "LblSliderText")
            && let Some(rui) = self.rui(ui, &at)
        {
            rui.set_string(ui, "buttonText", &slider.label(c, slider.fraction()));
        }
    }

    /// `PrgValue`'s absolute rectangle on a slider.
    fn slider_bar(&self, path: &[usize]) -> Option<((i32, i32), (i32, i32))> {
        let p = self.placed_at(&self.child(path, "PrgValue")?)?;
        Some((p.abs, p.size))
    }

    /// The left button going down on a slider: its press handler (`0x94f600`, reached through
    /// Panel's `0x4d2db0` because PerformLayout `0x94f040` enables dragging) takes the cursor's
    /// moves from then on and sets the value from the cursor, with SetValue's accept sound when
    /// that changes it; the drag after is silent. The ConVar write that makes.
    pub fn press(&mut self, ui: &Ui, x: i32, y: i32) -> Option<(String, f32)> {
        let path = panel_at(&self.panels, &self.placed, x, y).filter(|p| self.sliders.contains_key(p))?;
        self.captured = Some(path);
        self.drag(ui, x, y)
    }

    /// The cursor moved while a slider has it (`0x4c5290` to `0x94f6f0`): on the bar, or anywhere
    /// once it set the value, the value follows the cursor along the bar.
    pub fn drag(&mut self, ui: &Ui, x: i32, y: i32) -> Option<(String, f32)> {
        let path = self.captured.clone()?;
        let bar = self.slider_bar(&path)?;
        let slider = self.sliders.get_mut(&path)?;
        let v = slider.at_cursor((x, y), bar)?;
        let (changed, sound) = slider.set(v, false);
        if changed && sound {
            self.sounds.push(SLIDER_ACCEPT.into());
        }
        let slider = self.sliders.get_mut(&path)?;
        slider.dragging = true;
        let slider = slider.clone();
        let written = slider.convar.as_ref().map(|_| ConVarValue { float: slider.value, int: slider.value as i32, default: slider.default.unwrap_or_default() });
        self.paint_slider(ui, &path, &slider, written);
        changed.then(|| slider.convar.clone().map(|c| (c, slider.value))).flatten()
    }

    /// The left button released (`0x94f710`): the drag ends, and off the bar the slider loses
    /// the focus (`0x94f9b0`), so it is not highlighted.
    pub fn release(&mut self, ui: &Ui, x: i32, y: i32) {
        let Some(path) = self.captured.take() else { return };
        let Some(bar) = self.slider_bar(&path) else { return };
        let Some(slider) = self.sliders.get_mut(&path) else { return };
        if !slider.dragging {
            return;
        }
        slider.dragging = false;
        let ((bx, by), (bw, bh)) = bar;
        if x < bx || bx + bw < x || y < by || by + bh < y {
            self.highlight(ui, &path, false);
        }
    }

    fn change_state(&mut self, ui: &Ui, path: &[usize], change: impl Fn(u32, bool) -> u32) {
        let Some(panel) = self.panel(path) else { return };
        let enabled = panel.settings.str("enabled").is_none_or(|v| atoi(v) != 0);
        let always: Vec<Vec<usize>> = panel.children.iter().enumerate().filter(|(_, c)| c.group == Some(0)).map(|(i, _)| [path, &[i]].concat()).collect();
        let before = *self.states.get(path).unwrap_or(&NEW_BUTTON);
        let after = change(before, enabled);
        self.states.insert(path.to_vec(), after);
        for bit in 0..STATE_ARGS.len() {
            let on = after >> bit & 1 != 0;
            if (before >> bit & 1 != 0) == on {
                continue;
            }
            for p in std::iter::once(path.to_vec()).chain(always.iter().cloned()) {
                if let Some(rui) = self.ruis.get_mut(&p) {
                    set_state(ui, rui, bit, on);
                }
            }
        }
    }

    /// The menu's paints for this frame: each RUI run with its panel's topology, its quads
    /// placed in `into`'s unit square and appended to `out`; each image with the number of quads
    /// before it. A RUI that stops is named in the second list.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, ui: &Ui, globals: &Globals, screen: Screen, target: (i32, i32), into: &Topology, frame: &mut Frame, out: &mut Draws) -> (Vec<(usize, Paint)>, Vec<String>) {
        let (mut images, mut stops) = (Vec::new(), Vec::new());
        let screen_plane = Topology { org: [0.0; 3], right: [screen.wide as f32, 0.0, 0.0], down: [0.0, screen.tall as f32, 0.0] };
        let mut paints = Vec::new();
        for paint in paint_list(&self.panels, &self.placed, (0, 0, screen.wide, screen.tall)) {
            match paint {
                Paint::List { path } => {
                    if let (Some(list), Some(p)) = (self.bind_list.as_ref().filter(|l| l.path == path), self.placed_at(&path)) {
                        paints.extend(list.paints(ui, p, screen));
                    }
                }
                Paint::Text { path } => {
                    let (Some(label), Some(p)) = (self.labels.get(&path), self.placed_at(&path)) else { continue };
                    let o = label.origin(p.size, label.content(ui, screen), screen);
                    paints.push(Paint::Label { label: label.clone(), pos: (p.abs.0 + o.0, p.abs.1 + o.1), clip: p.clip_rect });
                }
                other => paints.push(other),
            }
        }
        for paint in paints {
            if let Paint::Label { label, pos, clip } = &paint {
                if label.text.is_empty() {
                    continue;
                }
                let Some(mut rui) = ui.create(label::ELEMENT, 0, 0) else { continue };
                label.paint(ui, &mut rui, screen, target, *pos, *clip);
                let first = out.quads.len();
                match ui.update(&mut rui, globals, &screen_plane, frame) {
                    Ok(true) => ui.draws(&rui, frame, out),
                    Ok(false) => {}
                    Err(stop) => stops.push(format!("{}: {stop:?}", rui.name)),
                }
                for q in &mut out.quads[first..] {
                    for c in &mut q.corners {
                        let at = screen_plane.place(c[0], c[1]);
                        *c = [(at[0] - into.org[0]) / into.right[0], (at[1] - into.org[1]) / into.down[1]];
                    }
                }
                continue;
            }
            let Paint::Rui { path } = paint else {
                images.push((out.quads.len(), paint));
                continue;
            };
            let (Some(panel), Some(p)) = (self.panel(&path).cloned(), self.placed_at(&path).cloned()) else { continue };
            if self.rui(ui, &path).is_none() {
                continue;
            }
            if panel.class == "RuiButton" {
                let text = self.texts.get(&path).cloned().unwrap_or_else(|| label_text(ui, panel.settings.str("labelText").unwrap_or_default()));
                let Some(rui) = self.ruis.get_mut(&path) else { continue };
                paint_button_text(ui, rui, &panel.settings, &text);
            }
            let Some(rui) = self.ruis.get_mut(&path) else { continue };
            let topology = paint_rui(ui, rui, &p, &panel.settings, screen, target);
            let first = out.quads.len();
            match ui.update(rui, globals, &topology, frame) {
                Ok(true) => ui.draws(rui, frame, out),
                Ok(false) => {}
                Err(stop) => stops.push(format!("{}: {stop:?}", rui.name)),
            }
            for q in &mut out.quads[first..] {
                for c in &mut q.corners {
                    let at = topology.place(c[0], c[1]);
                    *c = [(at[0] - into.org[0]) / into.right[0], (at[1] - into.org[1]) / into.down[1]];
                }
            }
        }
        (images, stops)
    }
}

/// `SystemMenu` as `menu_system.nut` sets it up in a match (`UpdateSystemPanel`,
/// `SetButtonData`): `#SETTINGS` and `#LEAVE_MATCH` on the first two buttons, every other
/// button hidden for its empty label; the footer `SystemPanel`'s options leave in a match
/// (`InitSystemPanelMain`: Back, and the developer menu outside the lobby).
pub fn system_menu(ui: &Ui, panels: Vec<Panel>) -> Menu {
    let mut m = Menu::new(panels);
    m.set_footer(ui, &["#B_BUTTON_BACK", "#DEV_MENU"]);
    let labels = ["#SETTINGS", "#LEAVE_MATCH"];
    for i in 0.. {
        let Some(path) = m.find(&["SystemPanel", &format!("Button{i}")]) else { break };
        let label = labels.get(i).copied().unwrap_or_default();
        m.set_text(ui, &path, label);
        m.set_visible(&path, !label.is_empty());
    }
    m
}
