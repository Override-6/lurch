//! The trainer's icons, drawn from lines on a 24 by 24 grid when it starts: nothing to load,
//! sharp at any size they are shown.

use bevy::asset::{uuid::Uuid, RenderAssetUsages};
use bevy::image::Image;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use Shape::{Arc, Dot, Fill, Line};

/// Pixels on a side.
const SIZE: usize = 64;
/// Half a stroke's width, on the grid.
const PEN: f32 = 1.1;

enum Shape {
    Line(&'static [(f32, f32)]),
    Fill(&'static [(f32, f32)]),
    Dot(f32, f32, f32),
    /// Around a centre, from one angle to another in degrees, clockwise from the right.
    Arc(f32, f32, f32, f32, f32),
}

macro_rules! icons {
    ($($name:ident: $($shape:expr),+;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Icon { $($name),* }
        const ALL: &[(Icon, &[Shape])] = &[$((Icon::$name, &[$($shape),+])),*];
    };
}

icons! {
    Play: Fill(&[(6.0, 4.0), (20.0, 12.0), (6.0, 20.0)]);
    Pause: Fill(&[(6.0, 4.0), (10.0, 4.0), (10.0, 20.0), (6.0, 20.0)]), Fill(&[(14.0, 4.0), (18.0, 4.0), (18.0, 20.0), (14.0, 20.0)]);
    Back: Fill(&[(18.0, 4.0), (8.0, 12.0), (18.0, 20.0)]), Line(&[(6.0, 5.0), (6.0, 19.0)]);
    Next: Fill(&[(6.0, 4.0), (16.0, 12.0), (6.0, 20.0)]), Line(&[(18.0, 5.0), (18.0, 19.0)]);
    Slower: Fill(&[(12.0, 5.0), (3.0, 12.0), (12.0, 19.0)]), Fill(&[(21.0, 5.0), (12.0, 12.0), (21.0, 19.0)]);
    Faster: Fill(&[(12.0, 5.0), (21.0, 12.0), (12.0, 19.0)]), Fill(&[(3.0, 5.0), (12.0, 12.0), (3.0, 19.0)]);
    Reset: Arc(12.0, 12.0, 7.5, -50.0, 230.0), Fill(&[(12.5, 1.5), (19.5, 6.0), (12.5, 10.0)]);
    Loop: Arc(12.0, 12.0, 8.0, 200.0, 340.0), Arc(12.0, 12.0, 8.0, 20.0, 160.0), Fill(&[(22.5, 5.0), (21.5, 12.5), (15.5, 8.5)]), Fill(&[(1.5, 19.0), (2.5, 11.5), (8.5, 15.5)]);
    Rewind: Arc(12.5, 12.0, 8.0, -150.0, 150.0), Line(&[(12.5, 7.5), (12.5, 12.5), (16.0, 14.5)]), Fill(&[(1.5, 6.0), (9.5, 6.0), (5.0, 12.0)]);
    Target: Arc(12.0, 12.0, 9.0, 0.0, 360.0), Arc(12.0, 12.0, 4.8, 0.0, 360.0), Dot(12.0, 12.0, 1.6);
    Keyboard: Line(&[(2.5, 6.0), (21.5, 6.0), (21.5, 18.0), (2.5, 18.0), (2.5, 6.0)]), Dot(6.5, 9.8, 1.1), Dot(10.2, 9.8, 1.1), Dot(13.8, 9.8, 1.1), Dot(17.5, 9.8, 1.1), Line(&[(7.5, 14.3), (16.5, 14.3)]);
    Sliders: Line(&[(3.0, 6.0), (21.0, 6.0)]), Line(&[(3.0, 12.0), (21.0, 12.0)]), Line(&[(3.0, 18.0), (21.0, 18.0)]), Dot(8.0, 6.0, 2.7), Dot(16.0, 12.0, 2.7), Dot(10.0, 18.0, 2.7);
    Exit: Line(&[(13.0, 4.0), (4.0, 4.0), (4.0, 20.0), (13.0, 20.0)]), Line(&[(9.0, 12.0), (20.0, 12.0)]), Line(&[(16.0, 7.5), (20.5, 12.0), (16.0, 16.5)]);
    Eye: Arc(12.0, 18.0, 11.0, 207.0, 333.0), Arc(12.0, 6.0, 11.0, 27.0, 153.0), Dot(12.0, 12.0, 3.0);
    Run: Dot(15.5, 4.5, 2.2), Line(&[(7.0, 9.0), (13.0, 8.0), (11.0, 14.0), (15.0, 17.0), (14.0, 21.5)]), Line(&[(11.0, 14.0), (8.5, 17.5), (4.0, 17.5)]), Line(&[(13.5, 9.0), (16.5, 12.0), (20.0, 11.0)]);
    Check: Line(&[(4.0, 12.5), (9.5, 18.0), (20.0, 6.5)]);
    Cross: Line(&[(5.5, 5.5), (18.5, 18.5)]), Line(&[(18.5, 5.5), (5.5, 18.5)]);
    Hourglass: Line(&[(5.0, 3.5), (19.0, 3.5)]), Line(&[(5.0, 20.5), (19.0, 20.5)]), Line(&[(7.0, 3.5), (7.0, 7.0), (17.0, 17.0), (17.0, 20.5)]), Line(&[(17.0, 3.5), (17.0, 7.0), (7.0, 17.0), (7.0, 20.5)]), Fill(&[(9.0, 19.5), (12.0, 15.5), (15.0, 19.5)]);
    Bolt: Fill(&[(13.5, 1.5), (4.5, 13.5), (11.0, 13.5), (9.5, 22.5), (19.5, 9.5), (12.5, 9.5)]);
    Ghost: Arc(12.0, 10.5, 7.0, 180.0, 360.0), Line(&[(5.0, 10.5), (5.0, 20.5), (8.5, 17.5), (12.0, 20.5), (15.5, 17.5), (19.0, 20.5), (19.0, 10.5)]), Dot(9.5, 10.5, 1.4), Dot(14.5, 10.5, 1.4);
    Path: Dot(5.0, 19.0, 2.4), Dot(19.0, 5.0, 2.4), Line(&[(5.0, 19.0), (14.0, 17.5), (9.0, 9.0), (19.0, 5.0)]);
    Swap: Line(&[(3.0, 8.0), (20.0, 8.0)]), Line(&[(16.0, 4.0), (20.5, 8.0), (16.0, 12.0)]), Line(&[(21.0, 16.5), (4.0, 16.5)]), Line(&[(8.0, 12.5), (3.5, 16.5), (8.0, 20.5)]);
    Gauge: Arc(12.0, 14.0, 9.0, 170.0, 370.0), Line(&[(12.0, 14.0), (16.5, 8.5)]), Dot(12.0, 14.0, 2.0);
    Clock: Arc(12.0, 12.0, 9.0, 0.0, 360.0), Line(&[(12.0, 6.5), (12.0, 12.0), (16.0, 14.5)]);
    Star: Fill(&[(12.0, 2.0), (14.8, 9.0), (22.0, 9.4), (16.4, 14.0), (18.3, 21.2), (12.0, 17.2), (5.7, 21.2), (7.6, 14.0), (2.0, 9.4), (9.2, 9.0)]);
    Warn: Line(&[(12.0, 3.5), (21.5, 20.0), (2.5, 20.0), (12.0, 3.5)]), Line(&[(12.0, 9.5), (12.0, 14.0)]), Dot(12.0, 17.0, 1.3);
    Info: Arc(12.0, 12.0, 9.0, 0.0, 360.0), Line(&[(12.0, 11.0), (12.0, 16.5)]), Dot(12.0, 7.5, 1.4);
    Person: Dot(12.0, 7.5, 4.0), Arc(12.0, 21.0, 7.5, 180.0, 360.0), Line(&[(4.5, 21.0), (19.5, 21.0)]);
    Camera: Line(&[(2.5, 7.0), (15.0, 7.0), (15.0, 18.0), (2.5, 18.0), (2.5, 7.0)]), Fill(&[(15.5, 12.5), (22.0, 7.5), (22.0, 17.5)]);
    Knife: Fill(&[(21.5, 2.5), (20.0, 10.0), (12.0, 15.5), (8.5, 12.0), (14.0, 4.0)]), Line(&[(8.0, 11.0), (13.0, 16.0)]), Line(&[(9.5, 14.5), (4.0, 20.0)]);
    Mouse: Arc(12.0, 9.0, 6.5, 180.0, 360.0), Arc(12.0, 15.0, 6.5, 0.0, 180.0), Line(&[(5.5, 9.0), (5.5, 15.0)]), Line(&[(18.5, 9.0), (18.5, 15.0)]), Line(&[(12.0, 6.5), (12.0, 10.5)]);
    Up: Line(&[(4.5, 16.0), (12.0, 8.0), (19.5, 16.0)]);
    Down: Line(&[(4.5, 8.0), (12.0, 16.0), (19.5, 8.0)]);
    Step: Line(&[(5.0, 5.0), (5.0, 19.0)]), Fill(&[(10.0, 5.0), (20.0, 12.0), (10.0, 19.0)]);
}

fn id(i: Icon) -> Uuid {
    Uuid::from_u128(0x6c75_7263_682d_4c69_a0f3_0000_0000_0000 + i as u128)
}

impl Icon {
    pub fn image(self) -> Handle<Image> {
        Handle::Uuid(id(self), std::marker::PhantomData)
    }
}

/// How far a point is from a segment.
fn off(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let k = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
    (p.0 - a.0 - dx * k).hypot(p.1 - a.1 - dy * k)
}

/// How far a point is outside a shape, below nothing inside it.
fn outside(s: &Shape, p: (f32, f32)) -> f32 {
    let edge = |v: &[(f32, f32)]| v.windows(2).map(|w| off(p, w[0], w[1])).fold(f32::MAX, f32::min);
    match *s {
        Line(v) => edge(v) - PEN,
        Fill(v) => {
            let sides = || v.iter().zip(v.iter().cycle().skip(1));
            let near = sides().map(|(a, b)| off(p, *a, *b)).fold(f32::MAX, f32::min);
            let inside = sides().filter(|(a, b)| (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0).count() % 2 == 1;
            if inside { -near } else { near }
        }
        Dot(x, y, r) => (p.0 - x).hypot(p.1 - y) - r,
        Arc(x, y, r, from, to) => {
            let a = (p.1 - y).atan2(p.0 - x).to_degrees();
            let on = (a - from).rem_euclid(360.0) <= to - from;
            let end = |d: f32| (p.0 - x - r * d.to_radians().cos()).hypot(p.1 - y - r * d.to_radians().sin());
            (if on { ((p.0 - x).hypot(p.1 - y) - r).abs() } else { end(from).min(end(to)) }) - PEN
        }
    }
}

pub fn draw_all(mut images: ResMut<Assets<Image>>) {
    let k = 24.0 / SIZE as f32;
    for (icon, shapes) in ALL {
        let mut data = Vec::with_capacity(SIZE * SIZE * 4);
        for i in 0..SIZE * SIZE {
            let p = (((i % SIZE) as f32 + 0.5) * k, ((i / SIZE) as f32 + 0.5) * k);
            let d = shapes.iter().map(|s| outside(s, p)).fold(f32::MAX, f32::min);
            data.extend([255, 255, 255, ((0.5 - d / k).clamp(0.0, 1.0) * 255.0) as u8]);
        }
        let size = Extent3d { width: SIZE as u32, height: SIZE as u32, depth_or_array_layers: 1 };
        let image = Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
        let _ = images.insert(AssetId::Uuid { uuid: id(*icon) }, image);
    }
}
