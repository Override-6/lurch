//! The shape of the arms and the knife (`assets/arms/arms.model`, whose head tells the format),
//! made into meshes: the arms are rounded cones melted into one skin, found on a grid by
//! surface nets, and each vertex follows the bones it is near.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

const CM: f32 = 0.01;

pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    /// Where it turns, in the resting arm, in metres.
    pub at: Vec3,
}

struct Cone {
    bone: usize,
    paint: usize,
    ends: [Vec3; 2],
    radii: [f32; 2],
}

struct Part {
    grid: f32,
    melt: f32,
    cones: Vec<Cone>,
    /// Each cone's digit, 0 for the arm and the palm.
    digits: Vec<usize>,
    /// Paint round the arm between two places along it.
    bands: Vec<(usize, f32, f32)>,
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
    /// Where the left palm holds it, if it does.
    pub support: Option<Vec3>,
}

pub struct Model {
    pub bones: Vec<Bone>,
    paints: Vec<(String, [f32; 4])>,
    parts: Vec<Part>,
    pub items: Vec<Item>,
}

impl Model {
    pub fn parse(text: &str) -> Result<Model, String> {
        let mut m = Model { bones: Vec::new(), paints: Vec::new(), parts: Vec::new(), items: Vec::new() };
        for (n, line) in text.lines().enumerate() {
            let w: Vec<&str> = line.split('#').next().unwrap_or("").split_whitespace().collect();
            if !w.is_empty() {
                m.line(&w).map_err(|e| format!("line {}: {e}", n + 1))?;
            }
        }
        if m.bones.is_empty() || m.parts.iter().all(|p| p.cones.is_empty()) {
            return Err("no arm in it".into());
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
            "part" => {
                let (grid, melt) = (num(1)? * CM, num(2)? * CM);
                if grid < 0.001 {
                    return Err("a part's grid is at least 0.1".into());
                }
                self.parts.push(Part { grid, melt, cones: Vec::new(), digits: Vec::new(), bands: Vec::new() });
            }
            "cone" => {
                let bone = self.bone(word(1)?).ok_or_else(|| format!("no bone {}", w[1]))?;
                let c = Cone { bone, paint: paint(word(2)?)?, ends: [point(3)?, point(7)?], radii: [num(6)? * CM, num(10)? * CM] };
                // `index2` is a joint of the digit `index`, whose first joint stands for it.
                let digit = w[1].strip_suffix(|c: char| c.is_ascii_digit()).and_then(|d| self.bones.iter().position(|b| b.name.starts_with(d))).unwrap_or(0);
                let part = self.parts.last_mut().ok_or("a cone before its part")?;
                part.cones.push(c);
                part.digits.push(digit);
            }
            "band" => {
                let band = (paint(word(1)?)?, num(2)? * CM, num(3)? * CM);
                self.parts.last_mut().ok_or("a band before its part")?.bands.push(band);
            }
            "item" => self.items.push(Item { name: word(1)?.into(), lofts: Vec::new(), support: None }),
            "support" => {
                let at = point(1)?;
                self.items.last_mut().ok_or("a support before its item")?.support = Some(at);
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

    /// The right arm's meshes, or the left's: its mirror image.
    pub fn arm(&self, left: bool) -> Vec<Mesh> {
        self.parts.iter().filter(|p| !p.cones.is_empty()).map(|p| self.skin(p, left)).collect()
    }

    fn skin(&self, part: &Part, left: bool) -> Mesh {
        let (mut points, triangles) = nets(part);
        let mut normals: Vec<Vec3> = points.iter().map(|&p| slope(part, p)).collect();
        let mut colors = Vec::with_capacity(points.len());
        let (mut joints, mut weights) = (Vec::with_capacity(points.len()), Vec::with_capacity(points.len()));
        for &p in &points {
            let near = part.cones.iter().min_by(|a, b| a.distance(p).total_cmp(&b.distance(p))).unwrap();
            // A little of each paint near its edge, so that it is not a saw's.
            let least = near.distance(p);
            let (mut color, mut whole) = (Vec4::ZERO, 0.0);
            for c in &part.cones {
                let share = (-(c.distance(p) - least) / (part.grid * 0.22)).exp();
                color += Vec4::from(self.paints[c.paint].1) * share;
                whole += share;
            }
            color /= whole;
            for &(paint, a, b) in &part.bands {
                let inside = (p.z - a.min(b)).min(a.max(b) - p.z);
                color = color.lerp(Vec4::from(self.paints[paint].1), (inside / part.grid + 0.5).clamp(0.0, 1.0));
            }
            colors.push(color.to_array());
            // Only the bones next to the nearest one: a finger never pulls on its neighbour.
            let away = |bone: usize| part.cones.iter().filter(|c| c.bone == bone).map(|c| c.distance(p)).min_by(f32::total_cmp);
            let mut pull: Vec<(u16, f32)> = (0..self.bones.len())
                .filter(|&b| b == near.bone || self.bones[b].parent == Some(near.bone) || self.bones[near.bone].parent == Some(b))
                .filter_map(|b| Some((b as u16, (-(away(b)? - least) / (part.grid * 1.1)).exp())))
                .collect();
            pull.sort_by(|a, b| b.1.total_cmp(&a.1));
            pull.resize(4, (0, 0.0));
            let sum: f32 = pull.iter().map(|w| w.1).sum();
            joints.push([0, 1, 2, 3].map(|i| pull[i].0));
            weights.push([0, 1, 2, 3].map(|i| pull[i].1 / sum));
        }
        if left {
            for v in points.iter_mut().chain(&mut normals) {
                v.x = -v.x;
            }
        }
        let indices = triangles.into_iter().flat_map(|[a, b, c]| if left { [a, c, b] } else { [a, b, c] }).collect();
        mesh(points, normals, colors, indices)
            .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, VertexAttributeValues::Uint16x4(joints))
            .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights)
    }

    /// An item in the resting right hand, its faces flat.
    pub fn item(&self, item: &Item) -> Mesh {
        let (mut points, mut normals, mut colors) = (Vec::new(), Vec::new(), Vec::new());
        for l in &item.lofts {
            let corner = |r: &Ring, k: usize| {
                let (turn, size) = if l.square { (0.5, std::f32::consts::SQRT_2) } else { (0.0, 1.0) };
                let (s, c) = (std::f32::consts::TAU * (k as f32 + turn) / l.sides as f32).sin_cos();
                let across = if l.along == Vec3::X { Vec3::Z } else { Vec3::X };
                r.at + (Vec3::Y * s * r.half.y + across * c * r.half.x) * size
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
                let middle = (pair[0].at + pair[1].at) * 0.5;
                for k in 0..l.sides {
                    let [a, b, c, d] = [corner(&pair[0], k), corner(&pair[0], k + 1), corner(&pair[1], k), corner(&pair[1], k + 1)];
                    let out = (a + b + c + d) * 0.25 - middle;
                    face(a, b, c, out);
                    face(b, d, c, out);
                }
            }
            if let [first, .., last] = &l.rings[..] {
                for (r, out) in [(first, first.at - last.at), (last, last.at - first.at)] {
                    for k in 0..l.sides {
                        face(r.at, corner(r, k), corner(r, k + 1), out);
                    }
                }
            }
        }
        let indices = (0..points.len() as u32).collect();
        mesh(points, normals, colors, indices)
    }
}

fn mesh(points: Vec<Vec3>, normals: Vec<Vec3>, colors: Vec<[f32; 4]>, indices: Vec<u32>) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices))
}

impl Cone {
    fn distance(&self, p: Vec3) -> f32 {
        let [a, b] = self.ends;
        let along = b - a;
        let t = ((p - a).dot(along) / along.length_squared().max(1e-12)).clamp(0.0, 1.0);
        p.distance(a + along * t) - self.radii[0].lerp(self.radii[1], t)
    }
}

/// The distance to the part's skin: its cones melted together where they are closer than `melt`,
/// but for two digits, which only touch.
fn field(part: &Part, p: Vec3) -> f32 {
    let melted = |digit: usize, from: f32| {
        part.cones.iter().zip(&part.digits).filter(|c| *c.1 == digit).fold(from, |d, (c, _)| {
            let e = c.distance(p);
            let h = (part.melt - (d - e).abs()).max(0.0) / part.melt.max(1e-6);
            d.min(e) - h * h * part.melt * 0.25
        })
    };
    let palm = melted(0, f32::INFINITY);
    let mut least = palm;
    let mut last = 0;
    for &d in &part.digits {
        if d != last && d != 0 {
            least = least.min(melted(d, palm));
        }
        last = d;
    }
    least
}

fn slope(part: &Part, p: Vec3) -> Vec3 {
    let e = part.grid * 0.35;
    let side = |d: Vec3| field(part, p + d) - field(part, p - d);
    Vec3::new(side(Vec3::X * e), side(Vec3::Y * e), side(Vec3::Z * e)).normalize_or(Vec3::Y)
}

/// Surface nets: one vertex in each cell the skin crosses, a face across each edge it crosses.
fn nets(part: &Part) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let ends = || part.cones.iter().flat_map(|c| c.ends.into_iter().zip(c.radii));
    let low = ends().fold(Vec3::INFINITY, |m, (p, r)| m.min(p - r)) - part.grid * 2.0;
    let high = ends().fold(Vec3::NEG_INFINITY, |m, (p, r)| m.max(p + r)) + part.grid * 2.0;
    let n = ((high - low) / part.grid).ceil().as_uvec3() + 1;
    let at = |x: u32, y: u32, z: u32| (x + n.x * (y + n.y * z)) as usize;
    let place = |x: u32, y: u32, z: u32| low + Vec3::new(x as f32, y as f32, z as f32) * part.grid;
    let mut values = Vec::with_capacity((n.x * n.y * n.z) as usize);
    for z in 0..n.z {
        for y in 0..n.y {
            for x in 0..n.x {
                values.push(field(part, place(x, y, z)));
            }
        }
    }
    let mut points = Vec::new();
    let mut vertex = vec![u32::MAX; values.len()];
    for z in 0..n.z - 1 {
        for y in 0..n.y - 1 {
            for x in 0..n.x - 1 {
                let corner = |k: u32| (x + (k & 1), y + (k >> 1 & 1), z + (k >> 2 & 1));
                let (mut sum, mut count) = (Vec3::ZERO, 0.0);
                for k in 0..8u32 {
                    for bit in [1, 2, 4] {
                        if k & bit != 0 {
                            continue;
                        }
                        let (a, b) = (corner(k), corner(k | bit));
                        let (va, vb) = (values[at(a.0, a.1, a.2)], values[at(b.0, b.1, b.2)]);
                        if (va < 0.0) != (vb < 0.0) {
                            sum += place(a.0, a.1, a.2).lerp(place(b.0, b.1, b.2), va / (va - vb));
                            count += 1.0;
                        }
                    }
                }
                if count > 0.0 {
                    vertex[at(x, y, z)] = points.len() as u32;
                    points.push(sum / count);
                }
            }
        }
    }
    let mut triangles = Vec::new();
    for z in 1..n.z - 1 {
        for y in 1..n.y - 1 {
            for x in 1..n.x - 1 {
                let inside = values[at(x, y, z)] < 0.0;
                let faces = [
                    ((x + 1, y, z), [(x, y - 1, z - 1), (x, y, z - 1), (x, y, z), (x, y - 1, z)]),
                    ((x, y + 1, z), [(x - 1, y, z - 1), (x - 1, y, z), (x, y, z), (x, y, z - 1)]),
                    ((x, y, z + 1), [(x - 1, y - 1, z), (x, y - 1, z), (x, y, z), (x - 1, y, z)]),
                ];
                for (next, cells) in faces {
                    if inside != (values[at(next.0, next.1, next.2)] < 0.0) {
                        let [a, b, c, d] = cells.map(|c| vertex[at(c.0, c.1, c.2)]);
                        triangles.extend(if inside { [[a, b, c], [a, c, d]] } else { [[a, c, b], [a, d, c]] });
                    }
                }
            }
        }
    }
    (points, triangles)
}
