use super::*;
use crate::assets::rui::{font_slot, Mapping};

/// One text job in one style, its fields at fixed places in a data block.
fn element() -> Element {
    let mut style = vec![0u8; STYLE_SIZE];
    for (at, off) in [(0x2c, 0x08u16), (0x36, 0x0c), (0x38, 0x10), (0x40, 0x14)] {
        style[at..at + 2].copy_from_slice(&off.to_le_bytes());
    }
    let mut job = vec![0u8; 0x16];
    for (at, off) in [(0xa, 0x00u16), (0xc, 0x18), (0x10, 0x1c), (0x12, 0x20), (0x14, 0x24)] {
        job[at..at + 2].copy_from_slice(&off.to_le_bytes());
    }
    Element {
        name: "test".into(),
        size: [1920.0, 1080.0],
        inv_size: [1.0 / 1920.0, 1.0 / 1080.0],
        defaults: Vec::new(),
        strings: Vec::new(),
        data_size: 0x28,
        code: Vec::new(),
        styles: style,
        jobs: job,
        job_count: 1,
        clusters: Vec::new(),
        args: Vec::new(),
        mappings: Vec::<Mapping>::new(),
        transforms: 3,
        elements: 0,
    }
}

fn lay_out(ui: &Ui, text: &str, wrap: f32) -> Scratch {
    let s = std::ffi::CString::new(text).unwrap();
    let mut data = [0u8; 0x28];
    data[0..8].copy_from_slice(&(s.as_ptr() as u64).to_le_bytes());
    data[8..10].copy_from_slice(&font_slot("DefaultRegularFont").to_le_bytes());
    for (at, v) in [(0x0c, 40.0f32), (0x10, 1.0), (0x14, 0.0), (0x18, 1e9), (0x1c, wrap), (0x20, 0.0), (0x24, 0.0)] {
        data[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }
    let e = element();
    let mut frame = Frame { data: data.as_mut_ptr(), data_size: data.len(), ..Frame::default() };
    let size = ui.lay_out(&e, &mut frame, 0);
    frame.text.size = size;
    frame.text
}

#[test]
fn lines_break_at_newlines_and_at_the_wrap_width() {
    let Some(dir) = std::env::var_os("LURCH_R5R") else { return };
    let ui = Ui::open(std::path::Path::new(&dir)).unwrap();
    let face = ui.font(font_slot("DefaultRegularFont")).unwrap().1;
    let advance = |c: char| 40.0 * face.glyphs[face.glyph(c as u32).unwrap() as usize].advance;
    let width = |s: &str| s.chars().map(advance).sum::<f32>();

    let t = lay_out(&ui, "II\nIII", 1e9);
    assert_eq!(t.line_count, 1);
    assert_eq!((t.lines[0].end, t.lines[0].width), (3, width("II")));
    assert_eq!(t.lines[0].rest, width("III"));
    assert_eq!(t.jobs[&0].lines, 1);
    let h = 40.0 + 40.0;
    assert_eq!(t.size, [width("III"), width("III"), h, h], "the widest line, and two lines of the size");

    let t = lay_out(&ui, "IIII IIII", width("IIII I"));
    assert_eq!(t.line_count, 1, "one break, before the second word");
    assert_eq!((t.lines[0].end, t.lines[0].width), (6, width("IIII")));
    assert!((t.lines[0].rest - width("IIII")).abs() < 1e-3, "{}", t.lines[0].rest);

    let t = lay_out(&ui, "``5", 1e9);
    assert_eq!(t.jobs[&0], Laid { scale: 1.0, ..Laid::default() }, "a bad style code ends the string");
}
