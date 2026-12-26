//! The shape of the arms and of what they hold: the bones and the held things are written in
//! `assets/arms/arms.model`, whose head tells the format, and the arm's skin is a sculpt that
//! `tools/arms.py` dressed and gave its bones.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

const CM: f32 = 0.01;
/// The bytes of a vertex of the skin.
const VERTEX: usize = 20;

pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    /// Where it turns, in the resting arm, in metres.
    pub at: Vec3,
}

/// A loft's cross-section: its middle and its half sizes, across and thick (along y).
struct Ring {
    at: Vec3,
    half: Vec2,
}

struct Loft {
    paint: usize,
    sides: usize,
    /// Which way its rings follow each other: x or z.
    along: Vec3,
    /// Square, rather than a diamond.
    square: bool,
    rings: Vec<Ring>,
}

/// Something held in the resting right hand.
pub struct Item {
    pub name: String,
    lofts: Vec<Loft>,
    /// Where the left hand holds it, if it does, and that place in the left hand's own rest.
    pub support: Option<[Vec3; 2]>,
    /// Its grip's middle in the hand, and its turn there about y.
    place: (Vec3, Quat),
    /// How the right hand and the left close on it.
    pub hold: [Option<Curl>; 2],
}

/// The turns of a hand's joints, in degrees: three for each finger from the index out, then three
/// about x, y and z for the thumb's root and one for each of its other joints.
pub type Curl = [f32; 17];

/// The middle of a grip as the items are drawn.
const GRIP: Vec3 = Vec3::new(0.0, -2.7 * CM, -62.0 * CM);


pub struct Model {
    pub bones: Vec<Bone>,
    paints: Vec<(String, [f32; 4])>,
    pub items: Vec<Item>,
}

impl Model {
    pub fn parse(text: &str) -> Result<Model, String> {
        let mut m = Model { bones: Vec::new(), paints: Vec::new(), items: Vec::new() };
        for (n, line) in text.lines().enumerate() {
            let w: Vec<&str> = line.split('#').next().unwrap_or("").split_whitespace().collect();
            if !w.is_empty() {
                m.line(&w).map_err(|e| format!("line {}: {e}", n + 1))?;
            }
        }
        if m.bones.is_empty() {
            return Err("no bones in it".into());
        }
        Ok(m)
    }

    fn line(&mut self, w: &[&str]) -> Result<(), String> {
        let num = |i: usize| w.get(i).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).ok_or_else(|| format!("{}: number {i} is missing or wrong", w[0]));
        let word = |i: usize| w.get(i).copied().ok_or_else(|| format!("{}: word {i} is missing", w[0]));
        let point = |i: usize| Ok::<_, String>(Vec3::new(num(i)?, num(i + 1)?, num(i + 2)?) * CM);
        let paint = |name: &str| self.paints.iter().position(|p| p.0 == name).ok_or_else(|| format!("no paint {name}"));
        match w[0] {
            "paint" => {
                let c = Color::srgb(num(2)?, num(3)?, num(4)?).to_linear();
                self.paints.push((word(1)?.into(), [c.red, c.green, c.blue, 1.0]));
            }
            "bone" => {
                let parent = match word(2)? {
                    "-" => None,
                    p => Some(self.bone(p).ok_or_else(|| format!("no bone {p}"))?),
                };
                self.bones.push(Bone { name: word(1)?.into(), parent, at: point(3)? });
            }
            "item" => self.items.push(Item { name: word(1)?.into(), lofts: Vec::new(), support: None, place: (GRIP, Quat::IDENTITY), hold: [None; 2] }),
            "support" => {
                let at = [point(1)?, point(4)?];
                self.items.last_mut().ok_or("a support before its item")?.support = Some(at);
            }
            "place" => {
                let place = (point(1)?, Quat::from_rotation_y(num(4)?.to_radians()));
                self.items.last_mut().ok_or("a place before its item")?.place = place;
            }
            "hold" => {
                let side = match word(1)? {
                    "right" => 0,
                    "left" => 1,
                    _ => return Err("a hold is by the right or the left hand".into()),
                };
                let (from, joints) = match word(2)? {
                    "index" => (0, 3),
                    "middle" => (3, 3),
                    "ring" => (6, 3),
                    "little" => (9, 3),
                    "thumb" => (12, 5),
                    other => return Err(format!("no finger {other}")),
                };
                let turns = (0..joints).map(|i| num(3 + i)).collect::<Result<Vec<_>, _>>()?;
                let hold = &mut self.items.last_mut().ok_or("a hold before its item")?.hold[side];
                hold.get_or_insert([0.0; 17])[from..from + joints].copy_from_slice(&turns);
            }
            "loft" | "block" => {
                let square = w[0] == "block";
                let sides = if square { 4 } else { num(3)? as usize };
                if !(3..=32).contains(&sides) {
                    return Err("a loft has 3 to 32 sides".into());
                }
                let along = match word(2)? {
                    "x" => Vec3::X,
                    "z" => Vec3::Z,
                    _ => return Err("a loft goes along x or z".into()),
                };
                let loft = Loft { paint: paint(word(1)?)?, sides, along, square, rings: Vec::new() };
                self.items.last_mut().ok_or("a loft before its item")?.lofts.push(loft);
            }
            "ring" => {
                let r = Ring { at: point(1)?, half: Vec2::new(num(4)?, num(5)?) * CM };
                self.items.last_mut().and_then(|i| i.lofts.last_mut()).ok_or("a ring before its loft")?.rings.push(r);
            }
            other => return Err(format!("{other} is not known here")),
        }
        Ok(())
    }

    pub fn bone(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.name == name)
    }

    /// The right arm in its skin (`assets/arms/arms.mesh`, whose format `tools/arms.py` tells), or
    /// the left: its mirror image.
    pub fn arm(&self, skin: &[u8], left: bool) -> Result<Mesh, String> {
        let head = skin.strip_prefix(b"ARMS").and_then(|s| s.split_at_checked(8)).ok_or("not an arm's mesh")?;
        let size = |at: usize| u32::from_le_bytes([0, 1, 2, 3].map(|k| head.0[at + k])) as usize;
        let (vertices, indices) = head.1.split_at_checked(size(0).saturating_mul(VERTEX)).ok_or("cut short")?;
        if indices.len() != size(4).saturating_mul(2) || size(4) % 3 != 0 {
            return Err("its triangles are not whole".into());
        }
        let turn = if left { Vec3::new(-1.0, 1.0, 1.0) } else { Vec3::ONE };
        let (mut points, mut normals, mut colors, mut joints, mut weights) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for v in vertices.chunks_exact(VERTEX) {
            let place = |k: usize| i16::from_le_bytes([v[2 * k], v[2 * k + 1]]) as f32 / 400.0;
            points.push(Vec3::new(place(0), place(1), place(2)) * CM * turn);
            normals.push((Vec3::from([6, 7, 8].map(|k| v[k] as i8 as f32)) * turn).normalize_or(Vec3::Y));
            colors.push(Color::srgb_u8(v[9], v[10], v[11]).to_linear().to_f32_array());
            joints.push([12, 13, 14, 15].map(|k| v[k] as u16));
            weights.push([16, 17, 18, 19].map(|k| v[k] as f32 / 255.0));
        }
        let mut corners: Vec<u32> = indices.chunks_exact(2).map(|i| u16::from_le_bytes([i[0], i[1]]) as u32).collect();
        if corners.iter().any(|&i| i as usize >= points.len()) || joints.iter().flatten().any(|&j| j as usize >= self.bones.len()) {
            return Err("a triangle or a weight points at nothing".into());
        }
        if left {
            corners.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
        }
        Ok(mesh(points, normals, colors, corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, VertexAttributeValues::Uint16x4(joints))
            .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights))
    }

    /// An item in the resting right hand, its faces flat.
    pub fn item(&self, item: &Item) -> Mesh {
        let (mut points, mut normals, mut colors) = (Vec::new(), Vec::new(), Vec::new());
        for l in &item.lofts {
            let corner = |r: &Ring, k: usize| {
                let (turn, size) = if l.square { (0.5, std::f32::consts::SQRT_2) } else { (0.0, 1.0) };
                let (s, c) = (std::f32::consts::TAU * (k as f32 + turn) / l.sides as f32).sin_cos();
                let across = if l.along == Vec3::X { Vec3::Z } else { Vec3::X };
                item.placed(r.at + (Vec3::Y * s * r.half.y + across * c * r.half.x) * size)
            };
            let mut face = |a: Vec3, b: Vec3, c: Vec3, out: Vec3| {
                let n = (b - a).cross(c - a);
                if n.length_squared() < 1e-16 {
                    return;
                }
                let turned = n.dot(out) < 0.0;
                points.extend(if turned { [a, c, b] } else { [a, b, c] });
                normals.extend([(if turned { -n } else { n }).normalize(); 3]);
                colors.extend([self.paints[l.paint].1; 3]);
            };
            for pair in l.rings.windows(2) {
                let middle = item.placed((pair[0].at + pair[1].at) * 0.5);
                for k in 0..l.sides {
                    let [a, b, c, d] = [corner(&pair[0], k), corner(&pair[0], k + 1), corner(&pair[1], k), corner(&pair[1], k + 1)];
                    let out = (a + b + c + d) * 0.25 - middle;
                    face(a, b, c, out);
                    face(b, d, c, out);
                }
            }
            if let [first, .., last] = &l.rings[..] {
                for (r, out) in [(first, item.place.1 * (first.at - last.at)), (last, item.place.1 * (last.at - first.at))] {
                    for k in 0..l.sides {
                        face(item.placed(r.at), corner(r, k), corner(r, k + 1), out);
                    }
                }
            }
        }
        let indices = (0..points.len() as u32).collect();
        mesh(points, normals, colors, indices)
    }
}

impl Item {
    /// A point of it, as drawn, in the hand.
    pub fn placed(&self, p: Vec3) -> Vec3 {
        self.place.0 + self.place.1 * (p - GRIP)
    }
}

fn mesh(points: Vec<Vec3>, normals: Vec<Vec3>, colors: Vec<[f32; 4]>, indices: Vec<u32>) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices))
}
