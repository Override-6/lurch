//! The text job: the placed glyphs as quads.

use super::*;

/// A glyph the text job has placed: where its pen stood, its index in its face, the glyph.
#[derive(Clone, Copy)]
struct Placed<'a> {
    x: f32,
    index: u32,
    glyph: Option<&'a Glyph>,
}

/// What the text job draws with in one of the job's styles (the set-up at `0x2f88f0`).
struct Run<'a> {
    face: &'a Face,
    style: u32,
    visible: bool,
    /// The pen's advance per em, and an em's height, in the job's box.
    adv: f32,
    vs: f32,
    /// How far each side of a glyph's quad reaches past it: left, top, right, bottom.
    margin: V4,
    /// The box to the font texture, times the box's inverse, and its origin.
    tex: V4,
    tex_inv: V4,
    tex_origin: V4,
    spacing: f32,
}

impl Ui {
    /// The text job (`0x2f7db0`): the glyphs the layout placed, two to a quad. Each quad runs
    /// from halfway between the glyph before its first and its second glyph's neighbour, and
    /// carries both glyphs for the shader to test each pixel against.
    #[allow(clippy::too_many_arguments)]
    pub(in super::super) fn text_job(&self, element: &Element, rui: &Rui, frame: &Frame, job: &[u8], offset: usize, style_base: u32, out: &mut Draws) {
        let data = &rui.data;
        let f = |at: u16| data.f32(at as usize);
        let ti = (u16_at(job, 2) as usize).min(frame.transforms.len() - 1);
        let (t, size) = (frame.transforms[ti], frame.sizes[ti]);
        if size.contains(&0.0) {
            return;
        }
        let b = t.basis;
        let det = b[3] * b[0] - b[1] * b[2];
        if det == 0.0 {
            return;
        }
        let inv = [b[3] / det, -b[1] / det, -b[2] / det, b[0] / det];
        let mirrored = det.is_sign_negative();
        let rs = recip(size);
        let o = [t.origin[0], t.origin[2], t.origin[1], t.origin[3]];
        let n = [-inv[0] * o[0], -inv[1] * o[1], -inv[2] * o[2], -inv[3] * o[3]];
        let inv_origin = [n[2] + n[0], n[3] + n[1], n[0] + n[2], n[1] + n[3]];
        let record = |k: usize| element.styles.get(job[6 + k] as usize * STYLE_SIZE..(job[6 + k] as usize + 1) * STYLE_SIZE).unwrap_or(&[]);
        let mut faces: [Option<(&FontAtlas, &Face)>; 4] = [None; 4];
        for (k, face) in faces.iter_mut().enumerate() {
            *face = self.font(data.u16(u16_at(record(k), 0x2c) as usize));
        }
        let Some((atlas, _)) = faces[0] else { return };
        let atlas_index = self.lib.fonts.iter().position(|a| std::ptr::eq(a, atlas)).unwrap_or(0) as u8;
        let Some(&laid) = frame.text.jobs.get(&((offset >> 4) as u32)) else { return };
        let s = &frame.text;
        let asc = |k: usize| faces[k].map_or(0.0, |(_, face)| f(u16_at(record(k), 0x36)) * face.metrics[2] - f(u16_at(record(k), 0x40)));
        let mut by = rs[3] * asc(laid.tallest as usize & 3);
        let scale = laid.scale;
        // The images the layout placed (`0x2f7f60` on): each image's box in the job's box, its
        // frame mapped across it, through the emitter with no anti-aliased side.
        for m in s.images.iter().skip(laid.first_image as usize).take(laid.images as usize) {
            let Some(entry) = self.images.get(m.image as usize) else { continue };
            let Some(atlas) = self.lib.atlases.get(entry.atlas as usize) else { continue };
            let Some(fr) = atlas.frames.get(entry.index as usize) else { continue };
            let p0 = [rs[0] * m.x0 * scale, rs[2] * m.y0 * scale, rs[1] * m.x0 * scale, rs[3] * m.y0 * scale];
            let p1 = [rs[0] * m.x1 * scale, rs[2] * m.y1 * scale, rs[1] * m.x1 * scale, rs[3] * m.y1 * scale];
            let d: V4 = std::array::from_fn(|k| p1[k] - p0[k]);
            let p0 = [p0[0] + 0.0, p0[1] + by, p0[2] + 0.0, p0[3] + by];
            let r = recip(d);
            let clip = [-fr[0] * d[0] + p0[0], -fr[1] * d[1] + p0[1], fr[2] * d[2] + p0[2], fr[3] * d[3] + p0[3]];
            let f67 = [fr[6], fr[7], fr[6], fr[7]];
            let uv: V4 = std::array::from_fn(|k| inv[k] * r[k] * f67[k]);
            let at: V4 = std::array::from_fn(|k| (inv_origin[k] - p0[k]) * r[k] * f67[k] + if k < 2 { fr[4 + k] } else { 0.0 });
            let rows = [[uv[0], uv[1], uv[0], uv[1]], [uv[2], uv[3], uv[2], uv[3]], at];
            let proto = Quad {
                corners: [[0.0; 2]; 4],
                uv: [[0.0; 4]; 4],
                text: [[0.0; 2]; 4],
                image: entry.index as i32,
                atlas: entry.atlas,
                mask: -1,
                mask_atlas: 0,
                style: style_base + job[6 + (m.style as usize & 3)] as u32,
                flags: 0x1f00,
            };
            let (xs, ys) = ([clip[0], clip[0], clip[2], clip[2]], [clip[1], clip[3], clip[3], clip[1]]);
            match atlas.slices.get(entry.index as usize) {
                Some(slice) => {
                    let p: V4 = std::array::from_fn(|k| -(r[k] * p0[k]));
                    for q in nine_slice(slice, rui.size, &t, r, p, clip, [0.0, 0.0, 1.0, 1.0], rows) {
                        emit(frame, element.size, &t, q.xs, q.ys, 0, q.rows, &proto, out);
                    }
                }
                None => emit(frame, element.size, &t, xs, ys, 0, rows, &proto, out),
            }
        }
        // The elements embedded in it (`0x2f8348` on): a new instance of each, with the
        // registry's arguments and its style's colour as `parentColor`, drawn into its box.
        // Not modelled: the parent's colour matrix carried into the embedded styles.
        for n in s.nested.iter().skip(laid.first_nested as usize).take(laid.nested as usize) {
            let Some(e) = self.embedded.get(n.index as usize) else { continue };
            let Some(el) = self.lib.elements.get(&e.element) else { continue };
            if el.data_size as usize + 0x60 >= 0x271 {
                continue;
            }
            let Some(mut inst) = self.create(&e.element, rui.group, rui.sort_key) else { continue };
            inst.no_safe_area = true;
            for (name, v) in &e.strings {
                inst.set_string(self, name, &v.to_string_lossy());
            }
            let st = record(n.style as usize & 3);
            let c = |k: usize| f(u16_at(st, k));
            inst.set_value(self, "parentColor", crate::rui::Value::Vector([c(2), c(4), c(6), c(8)]));
            let (w, h) = (rs[0] * n.w * n.scale[0] * scale, rs[2] * n.h * n.scale[1] * scale);
            let (x, y) = (rs[0] * n.x * 1.0 * scale, rs[2] * n.y * 1.0 * scale);
            let basis = [w * b[0], w * b[1], h * b[2], h * b[3]];
            let o = t.origin;
            let origin = [(x * b[0] + y * b[2]) + o[0], (x * b[1] + y * b[3]) + o[1], (y * b[2] + x * b[0]) + o[2], (y * b[3] + x * b[1]) + o[3]];
            let rect = [el.size[0], el.size[0], el.size[1], el.size[1]];
            let mut nf = Frame::default();
            if let Ok(true) = self.update_at(&mut inst, &frame.globals, &frame.topology, &mut nf, rect, Transform { basis, origin }) {
                self.draws(&inst, &nf, out);
            }
        }
        let line_spacing = rs[3] * f(u16_at(job, 0x14));
        let align = rs[0] * f(u16_at(job, 0x12));
        let box_size = [size[0], size[2], size[0], size[2]];

        let run = |k: usize| -> Option<Run> {
            let r = record(k);
            let (_, face) = faces[k]?;
            let g = |at: usize| f(u16_at(r, at));
            let sz = g(0x36);
            let shadow = { let x = g(0x3c); if x > 0.0 { x } else { 0.0 } };
            let adv = (laid.scale * g(0x38)) * sz;
            let fitted = (sz * laid.scale - sz) * (f(u16_at(job, 0xe)) - 0.0) + sz;
            let alpha = { let a = g(0x10); let b = g(0x18); if a > b { a } else { b } };
            let capped = { let c = g(0x3a); if alpha < c { alpha } else { c } };
            let visible = { let a = g(8); if a > capped { a } else { capped } } > 0.0;
            let reach = g(0x3a) + shadow;
            let (half, floor) = (g(0x34) * 0.5, g(0x3e) * 0.5);
            let off = [-g(0x30), -g(0x32), g(0x30), g(0x32)];
            let rsb = [rs[0], rs[2], rs[1], rs[3]];
            let margin: V4 = std::array::from_fn(|i| {
                let m = off[i] + half;
                let m = if m > floor { m } else { floor } + reach;
                (if i < 2 { -m } else { m }) * rsb[i]
            });
            let inv_size = recip([adv, fitted, adv, fitted]);
            let em = [face.metrics[0], face.metrics[1], face.metrics[0], face.metrics[1]];
            let tex: V4 = std::array::from_fn(|i| inv_size[i] * box_size[i] * em[i]);
            Some(Run {
                face,
                style: job[6 + k] as u32 + style_base,
                visible,
                adv: adv * rs[0],
                vs: rs[3] * fitted,
                margin,
                tex,
                tex_inv: std::array::from_fn(|i| inv[i] * tex[i]),
                tex_origin: std::array::from_fn(|i| tex[i] * inv_origin[i]),
                spacing: g(0x42),
            })
        };

        let mut p = data.u64(u16_at(job, 0xa) as usize) as *const u8;
        if p.is_null() {
            return;
        }
        let (mut count, mut k) = (0u32, 0usize);
        // SAFETY: the string is NUL-terminated, so a byte read stops at its end.
        while unsafe { *p } == b'`' && unsafe { *p.add(1) }.wrapping_sub(b'0') < 4 {
            k = (unsafe { *p.add(1) } - b'0') as usize;
            p = unsafe { p.add(2) };
            count += 1;
        }
        let (mut line, end_line) = (laid.first_line as u32, laid.first_line as u32 + laid.lines as u32);
        let mut line_end = u32::MAX;
        let mut x = 0.0f32;
        if line < end_line {
            let l = s.lines[(line as usize).min(MAX_LINES - 1)];
            x = (box_size[0] - l.width) * align;
            line_end = l.end;
            line += 1;
        }
        let Some(mut r) = run(k) else { return };
        let none = Placed { x: 0.0, index: 0, glyph: None };
        let (mut cur, mut a, mut bq) = (none, none, none);
        let (mut pending, mut signs) = (0u32, START_SIGNS);
        let (mut left, mut lt, mut lb) = (0.0f32, 0.0f32, 0.0f32);
        let (mut prev, mut span_right) = (0u32, 0.0f32);
        let mut stack = [std::ptr::null::<u8>(); MAX_DEPTH];
        let mut depth = 0;
        let mut buf = [0u8; 8];
        loop {
            // SAFETY: `p` stays inside the job's string or a substitution's, both NUL-terminated.
            let (c, took) = unsafe { decode(p) };
            p = unsafe { p.add(took) };
            count += 1;
            if c == b'%' as u32 && (unsafe { *p } as i8) > b' ' as i8 {
                if unsafe { *p } != b'%' {
                    if depth == MAX_DEPTH {
                        return;
                    }
                    let Some(sub) = (unsafe { substitute(self, &mut p, &mut buf) }) else { return };
                    stack[depth] = p;
                    depth += 1;
                    p = sub;
                    continue;
                }
                p = unsafe { p.add(1) };
            } else if c == 0 && depth > 0 {
                depth -= 1;
                p = stack[depth];
                continue;
            }
            let mut glyph = None;
            let mut adv_g = 0.0f32;
            let is_glyph = c.wrapping_sub(1) < 0xe_ffff && c != 0x60;
            if is_glyph {
                let index = r.face.glyph(c).unwrap_or(0);
                let (Some(g), Some(after)) = (r.face.glyphs.get(index as usize), r.face.glyphs.get(index as usize + 1)) else { return };
                let kern = r.face.kerning.get(g.kerning as usize..after.kerning as usize).and_then(|k| k.iter().find(|k| k.0 == prev)).map_or(0.0, |k| k.1);
                adv_g = r.adv * g.advance;
                x += (r.spacing + kern) * r.adv;
                cur = Placed { x, index, glyph: Some(g) };
                glyph = Some(g);
            }
            let mut emit: Option<(f32, f32, f32)> = None;
            if r.visible {
                if count >= line_end || !is_glyph {
                    if pending != 0 {
                        if pending == 1 {
                            a = bq;
                            signs[0] += 1.0;
                        }
                        let (ga, gb) = (a.glyph.unwrap(), bq.glyph.unwrap());
                        let right = r.adv * gb.extent[2] + bq.x + r.margin[2] + rs[0];
                        pending = 0;
                        signs[1] += 1.0;
                        let top = minss(ga.extent[1], gb.extent[1]) * r.vs + r.margin[1];
                        let bottom = maxss(ga.extent[3], gb.extent[3]) * r.vs + r.margin[3];
                        emit = Some((right, top, bottom));
                    }
                } else {
                    let g = glyph.unwrap();
                    if g.extent[0] == g.extent[2] {
                        x += adv_g;
                        prev = c;
                        continue;
                    }
                    if pending <= 1 {
                        let top = r.vs * g.extent[1] + r.margin[1];
                        let bottom = r.vs * g.extent[3] + r.margin[3];
                        if pending == 0 {
                            signs[0] -= 1.0;
                            left = (g.extent[0] * r.adv + r.margin[0]) + x;
                            (lt, lb) = (top, bottom);
                        } else {
                            lt = minss(lt, top);
                            lb = maxss(lb, bottom);
                        }
                        x += adv_g;
                        pending += 1;
                        (a, bq) = (bq, cur);
                        prev = c;
                        continue;
                    }
                    let (ga, gb) = (a.glyph.unwrap(), bq.glyph.unwrap());
                    let right = ((ga.extent[2] + g.extent[0]) * r.adv + (a.x + cur.x)) * 0.5;
                    let bottom = maxss(maxss(ga.extent[3], gb.extent[3]), g.extent[3]) * r.vs + r.margin[3];
                    let top = minss(minss(ga.extent[1], gb.extent[1]), g.extent[1]) * r.vs + r.margin[1];
                    emit = Some((right, top, bottom));
                }
            }
            if let Some((right, rt, rb)) = emit {
                self.glyph_quad(frame, element, &t, mirrored, &r, atlas_index, (a, bq), [left, lt, lb], [right, rt, rb], by, signs, out);
                signs = [0.0, 0.0, signs[2], signs[3]];
                (left, lt, lb) = (right, rt, rb);
            }
            if count >= line_end {
                by += r.vs + line_spacing;
                let width;
                if line < end_line {
                    let l = s.lines[(line as usize).min(MAX_LINES - 1)];
                    (line_end, width) = (l.end, l.width);
                    line += 1;
                } else {
                    line_end = u32::MAX;
                    width = s.lines[(end_line as usize).saturating_sub(1).min(MAX_LINES - 1)].rest;
                }
                x = (box_size[0] - width) * align;
                match glyph {
                    Some(g) if g.extent[0] != g.extent[2] => {
                        pending = 1;
                        left = (g.extent[0] * r.adv + r.margin[0]) + x;
                        cur.x = x;
                        lt = r.vs * g.extent[1] + r.margin[1];
                        lb = r.vs * g.extent[3] + r.margin[3];
                    }
                    _ => pending = 0,
                }
            }
            x += adv_g;
            if is_glyph {
                (a, bq) = (bq, cur);
                prev = c;
                continue;
            }
            match c {
                0 => return,
                0x60 => {
                    // SAFETY: as above.
                    let d = unsafe { *p }.wrapping_sub(b'0') as usize;
                    if d > 3 {
                        return;
                    }
                    p = unsafe { p.add(1) };
                    let Some(next) = run(d) else { return };
                    r = next;
                    (pending, signs) = (0, START_SIGNS);
                }
                _ if c.wrapping_sub(0xf_0000) < 0x2000 => {
                    let entry = self.images.get(c as u16 as usize);
                    let atlas = entry.and_then(|e| self.lib.atlases.get(e.atlas as usize));
                    let i = entry.map_or(0, |e| e.index as i16 as isize as usize);
                    let px = atlas.and_then(|a| a.sizes.get(i)).copied().unwrap_or([0, 0]);
                    if prev == 0xf_2000 {
                        match atlas.and_then(|a| a.slices.get(i)) {
                            Some(sl) => {
                                let w = px[0] as f32 * rs[0];
                                span_right = w * sl[2];
                                x += w * sl[0];
                            }
                            None => span_right = 0.0,
                        }
                    } else {
                        x += (px[0] as f32 / px[1] as f32) * r.adv;
                    }
                }
                0xf_2001 => {
                    x += span_right;
                    span_right = 0.0;
                }
                _ => {}
            }
            prev = c;
        }
    }

    /// One quad of two glyphs (`0x2f8f95`): the box from `left` to `right`, each side's top
    /// and bottom below the line's baseline `by`, through the job's transform, padded on the
    /// sides `signs` says, with both glyphs' texture coordinates over it.
    #[allow(clippy::too_many_arguments)]
    fn glyph_quad(&self, frame: &Frame, element: &Element, t: &Transform, mirrored: bool, r: &Run, atlas: u8, (a, b): (Placed, Placed), [left, lt, lb]: [f32; 3], [right, rt, rb]: [f32; 3], by: f32, signs: V4, out: &mut Draws) {
        let (Some(ga), Some(gb)) = (a.glyph, b.glyph) else { return };
        let scale = |g: &Glyph| r.face.scales.get(g.size as usize).map_or(0.0, |s| s[0]);
        let (sa, sb) = (scale(ga), scale(gb));
        let s4 = [sa, sa, sb, sb];
        let pos = [a.x * r.tex[0], by * r.tex[1], b.x * r.tex[2], by * r.tex[3]];
        let uv0 = [ga.uv[0], ga.uv[1], gb.uv[0], gb.uv[1]];
        let origin: V4 = std::array::from_fn(|i| (r.tex_origin[i] - pos[i]) * s4[i] + uv0[i]);
        let ddx = [sa * r.tex_inv[0], sa * r.tex_inv[1], sb * r.tex_inv[0], sb * r.tex_inv[1]];
        let ddy = [sa * r.tex_inv[2], sa * r.tex_inv[3], sb * r.tex_inv[2], sb * r.tex_inv[3]];
        let xs = [left, left, right, right];
        let ys = [lt + by, lb + by, rb + by, rt + by];
        let bs = t.basis;
        let mut c8 = [0.0f32; 8];
        for i in 0..4 {
            c8[i] = (bs[0] * xs[i] + bs[2] * ys[i]) + t.origin[0];
            c8[4 + i] = (bs[1] * xs[i] + bs[3] * ys[i]) + t.origin[1];
        }
        if !pad_edges(&frame.globals, &frame.topology, element.size, bs, signs, &mut c8) {
            return;
        }
        let k = |i: usize| [c8[i], c8[4 + i]];
        let corners = if mirrored { [k(1), k(0), k(3), k(2)] } else { [k(0), k(1), k(2), k(3)] };
        out.quads.push(Quad {
            corners,
            uv: corners.map(|c| std::array::from_fn(|i| ddx[i] * c[0] + ddy[i] * c[1] + origin[i])),
            text: [[sa, sb]; 4],
            image: (r.face.base + a.index) as i32,
            atlas,
            mask: (r.face.base + b.index) as i32,
            mask_atlas: atlas,
            style: r.style,
            flags: 0,
        });
    }
}

/// The sides a glyph run pads at first (`0x15bd860`): top and bottom, and the left once its
/// first glyph is placed, the right at its last.
const START_SIGNS: V4 = [0.0, 0.0, -1.0, 1.0];
