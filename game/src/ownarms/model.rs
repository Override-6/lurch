//! The shape of the arms and of what they hold: the bones and the grips are written in
//! `assets/arms/arms.model`, whose head tells the format. The arm's skin is a sculpt that
//! `tools/arms.py` dressed and gave its bones; the knife and the guns are `tools/held.py`'s.

use bevy::asset::RenderAssetUsages;
use bevy::math::Affine3A;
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

/// Something held in the resting right hand.
pub struct Item {
    pub name: String,
    /// Its grip's middle in the hand, and its turn there.
    pub place: Affine3A,
    /// Where the left hand holds it, under its barrel and by its magazine: from the grip, then in
    /// the left hand's own rest.
    pub left: [Option<[Vec3; 2]>; 2],
    /// How the right hand closes on it, the left under it, and the left on its magazine.
    pub hold: [Option<Curl>; 3],
}

/// A piece of an item that moves by itself, in the order `tools/held.py` numbers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Body,
    Magazine,
    Slide,
    Flash,
    /// What shines by itself.
    Glow,
}

pub const PARTS: [Part; 5] = [Part::Body, Part::Magazine, Part::Slide, Part::Flash, Part::Glow];

/// The turns of a hand's joints, in degrees: three for each finger from the index out, then three
/// about x, y and z for the thumb's root and one for each of its other joints.
pub type Curl = [f32; 17];


pub struct Model {
    pub bones: Vec<Bone>,
    pub items: Vec<Item>,
}

impl Model {
    pub fn parse(text: &str) -> Result<Model, String> {
        let mut m = Model { bones: Vec::new(), items: Vec::new() };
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
        match w[0] {
            "bone" => {
                let parent = match word(2)? {
                    "-" => None,
                    p => Some(self.bone(p).ok_or_else(|| format!("no bone {p}"))?),
                };
                self.bones.push(Bone { name: word(1)?.into(), parent, at: point(3)? });
            }
            "item" => self.items.push(Item { name: word(1)?.into(), place: Affine3A::IDENTITY, left: [None; 2], hold: [None; 3] }),
            "support" | "magazine" => {
                let at = [point(1)?, point(4)?];
                self.items.last_mut().ok_or("a place to hold before its item")?.left[(w[0] == "magazine") as usize] = Some(at);
            }
            "place" => {
                let place = Affine3A::from_rotation_translation(Quat::from_rotation_y(num(4)?.to_radians()), point(1)?);
                self.items.last_mut().ok_or("a place before its item")?.place = place;
            }
            "hold" => {
                let side = match word(1)? {
                    "right" => 0,
                    "left" => 1,
                    "magazine" => 2,
                    _ => return Err("a hold is by the right or the left hand, or by the magazine".into()),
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
        let mut s = Shape::read(skin)?;
        if s.joints.iter().flatten().any(|&j| j as usize >= self.bones.len()) {
            return Err("a weight is for no bone".into());
        }
        if left {
            for v in s.points.iter_mut().chain(&mut s.normals) {
                v.x = -v.x;
            }
            s.corners.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
        }
        let (joints, weights) = (std::mem::take(&mut s.joints), std::mem::take(&mut s.weights));
        Ok(s.mesh()
            .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, VertexAttributeValues::Uint16x4(joints))
            .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights))
    }
}

/// One of an item's meshes: which part it is of, and whether it is bare metal.
pub type Piece = (Part, bool, Mesh);

/// An item's meshes, from its grip.
pub fn item(shape: &[u8]) -> Result<Vec<Piece>, String> {
    let s = Shape::read(shape)?;
    let mut out = Vec::new();
    for (k, part) in PARTS.into_iter().enumerate() {
        for metal in [false, true] {
            let mine = (2 * k + metal as usize) as u16;
            let (mut some, mut number) = (Shape::default(), vec![u32::MAX; s.points.len()]);
            for t in s.corners.chunks_exact(3).filter(|t| s.joints[t[0] as usize][0] == mine) {
                for &c in t {
                    let c = c as usize;
                    if number[c] == u32::MAX {
                        number[c] = some.points.len() as u32;
                        some.points.push(s.points[c]);
                        some.normals.push(s.normals[c]);
                        some.colors.push(s.colors[c]);
                    }
                    some.corners.push(number[c]);
                }
            }
            if !some.corners.is_empty() {
                out.push((part, metal, some.mesh()));
            }
        }
    }
    if out.is_empty() {
        return Err("nothing in it".into());
    }
    Ok(out)
}

#[derive(Default)]
struct Shape {
    points: Vec<Vec3>,
    normals: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
    joints: Vec<[u16; 4]>,
    weights: Vec<[f32; 4]>,
    corners: Vec<u32>,
}

impl Shape {
    fn read(bytes: &[u8]) -> Result<Shape, String> {
        let head = bytes.strip_prefix(b"ARMS").and_then(|s| s.split_at_checked(8)).ok_or("not a mesh of ours")?;
        let size = |at: usize| u32::from_le_bytes([0, 1, 2, 3].map(|k| head.0[at + k])) as usize;
        let (vertices, indices) = head.1.split_at_checked(size(0).saturating_mul(VERTEX)).ok_or("cut short")?;
        if indices.len() != size(4).saturating_mul(2) || size(4) % 3 != 0 {
            return Err("its triangles are not whole".into());
        }
        let mut s = Shape::default();
        for v in vertices.chunks_exact(VERTEX) {
            let place = |k: usize| i16::from_le_bytes([v[2 * k], v[2 * k + 1]]) as f32 / 400.0;
            s.points.push(Vec3::new(place(0), place(1), place(2)) * CM);
            s.normals.push(Vec3::from([6, 7, 8].map(|k| v[k] as i8 as f32)).normalize_or(Vec3::Y));
            s.colors.push(Color::srgb_u8(v[9], v[10], v[11]).to_linear().to_f32_array());
            s.joints.push([12, 13, 14, 15].map(|k| v[k] as u16));
            s.weights.push([16, 17, 18, 19].map(|k| v[k] as f32 / 255.0));
        }
        s.corners = indices.chunks_exact(2).map(|i| u16::from_le_bytes([i[0], i[1]]) as u32).collect();
        if s.corners.iter().any(|&i| i as usize >= s.points.len()) {
            return Err("a triangle points at nothing".into());
        }
        Ok(s)
    }

    fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.corners))
    }
}
