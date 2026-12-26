use super::*;
use crate::assets::keyvalues;

fn panel(text: &str, children: Vec<Panel>) -> Panel {
    let settings = keyvalues::parse(text.as_bytes()).remove(0);
    Panel { name: settings.name.clone(), class: "Label".into(), settings, group: None, children }
}

#[test]
fn panels_pin_and_scale_as_vpanel_solves_them() {
    let frame = panel("Frame { wide %100 tall %100 }", vec![]);
    let a = panel("A { wide 376 tall 60 ypos 16 pin_to_sibling Frame pin_corner_to_sibling CENTER pin_to_sibling_corner CENTER }", vec![]);
    let b = panel("B { wide 376 tall 60 xpos 4 ypos 8 pin_to_sibling A pin_corner_to_sibling TOP_RIGHT pin_to_sibling_corner TOP_LEFT }", vec![]);
    let c = panel("C { xpos r40 ypos c-10 wide f100 tall 20 zpos 3 visible 0 }", vec![]);
    let at = |screen: Screen| layout(&[b.clone(), frame.clone(), a.clone(), c.clone()], screen);
    let p = at(Screen { wide: 1920, tall: 1080 });
    assert_eq!((p[2].abs, p[2].size), ((772, 526), (376, 60)));
    assert_eq!(p[0].abs, (772 - 376 - 4, 526 - 8), "offsets point away from a sibling's left and top corners");
    assert_eq!((p[3].abs, p[3].size, p[3].zpos, p[3].visible), ((1880, 530), (1820, 20), 3, false));
    let p = at(Screen { wide: 2560, tall: 1440 });
    assert_eq!((p[2].abs, p[2].size), ((1029, 701), (501, 80)), "scaled by the height over 1080, floored");
    assert_eq!(Screen { wide: 2560, tall: 1440 }.scale(17), 22, "floored, not rounded");
    assert_eq!(Screen { wide: 3440, tall: 1440 }.scale(1080), 1440);
    assert_eq!(Screen { wide: 1920, tall: 1200 }.scale(1080), 1080, "a 16:9 inside the screen");
}

#[test]
fn the_cursor_finds_the_topmost_panel_and_buttons_change_state() {
    let frame = panel("Frame { wide %100 tall %100 mouseEnabled 0 }", vec![panel("A { wide 100 tall 100 }", vec![]), panel("B { xpos 50 wide 100 tall 100 zpos 2 }", vec![]), panel("C { xpos 75 wide 100 tall 100 zpos 1 }", vec![])]);
    let panels = [frame];
    let placed = layout(&panels, Screen { wide: 1920, tall: 1080 });
    assert_eq!(panel_at(&panels, &placed, 80, 10), Some(vec![0, 1]), "the greater zpos is on top");
    assert_eq!(panel_at(&panels, &placed, 10, 10), Some(vec![0, 0]));
    assert_eq!(panel_at(&panels, &placed, 500, 500), None, "mouseEnabled 0 is not hit itself");
    assert_eq!(panel_at(&panels, &placed, 150, 10), Some(vec![0, 2]), "B's right edge is out, C is under it");
    let s = focused(NEW_BUTTON | 1 << 1, true);
    assert_eq!(s, 1 | 1 << 3);
    assert_eq!(unfocused(s, true), 1 | 1 << 1);
    assert_eq!(focused(NEW_BUTTON, false), 1 | 1 << 2);
}

#[test]
fn panels_paint_by_zpos_then_file_order() {
    let mk = |name: &str, z: i32, class: &str| {
        let mut p = panel(&format!("{name} {{ wide 10 tall 10 zpos {z} image vgui/{name} drawColor \"1 2 3\" }}"), vec![]);
        p.class = class.into();
        p
    };
    let mut empty = mk("e", 0, "RuiPanel");
    empty.settings.set("wide", "0");
    let panels = [mk("a", 5, "ImagePanel"), mk("b", 1, "ImagePanel"), mk("c", 1, "RuiPanel"), mk("d", 0, "Label"), empty];
    let placed = layout(&panels, Screen { wide: 1920, tall: 1080 });
    let paints = paint_list(&panels, &placed, (0, 0, 1920, 1080));
    let image = |n: &str| Paint::Image { texture: format!("texture/vgui/{n}.rpak"), rect: (0, 0, 10, 10), color: [1, 2, 3, 255], clip: (0, 0, 1920, 1080) };
    assert_eq!(paints, [Paint::Text { path: vec![3] }, image("b"), Paint::Rui { path: vec![2] }, image("a")], "a Label paints its text; a panel with an empty clip rectangle paints nothing");
}
