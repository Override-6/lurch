//! The course: every lesson and the yard it is practised on, read from data files. `course/`
//! holds the built-in ones; a shell may add its own or put others in their place (`CourseFiles`).
//! The format is described in `course/README.md`.

use std::collections::BTreeMap;
use std::sync::Arc;

use lurch::sim::math::V3;
use lurch::sim::zipline::{Zipline, VERTICAL};
use lurch::testmap::{Spot, TestMap};
use lurch::world::Tri;

use crate::lesson::{Goal, Lesson, Step, When, A, D, DUCK, JUMP, S, USE, W};
use crate::ports::CourseFiles;

macro_rules! built_in {
    ($($path:literal)*) => { &[$(($path, include_str!(concat!("../course/", $path)))),*] };
}

pub const BUILT_IN: &[(&str, &str)] = built_in! {
    "chains/neo-back.chain" "chains/neo-hook.chain" "chains/neutral-slide-jump.chain" "chains/run-up.chain" "chains/side-slide-jump.chain"
    "chains/slide.chain" "chains/slide-jump.chain" "chains/superglide.chain" "chains/wallbounce.chain"
    "lessons/01-slide-jump.lesson" "lessons/02-slide-hop.lesson" "lessons/03-air-strafe.lesson" "lessons/04-tap-strafe-90.lesson"
    "lessons/05-momentum-shift.lesson" "lessons/06-wallbounce.lesson" "lessons/07-superglide.lesson" "lessons/08-sideways-superglide.lesson"
    "lessons/09-ras-strafe.lesson" "lessons/10-neo-strafe.lesson" "lessons/11-superglide-tap-strafe.lesson" "lessons/12-wallbounce-tap-strafe.lesson"
    "lessons/13-superglide-neo-strafe.lesson" "lessons/14-superjump.lesson" "lessons/15-neo-strafe-both-sides.lesson" "lessons/16-free-run.lesson"
    "yards/corner.yard" "yards/flat.yard" "yards/ledge.yard" "yards/playground.yard" "yards/wall.yard" "yards/zipline.yard"
};

/// The files in `course/`, as they were when this was built.
pub struct BuiltIn;

impl CourseFiles for BuiltIn {
    fn files(&self) -> Vec<(String, String)> {
        BUILT_IN.iter().map(|(p, t)| (p.to_string(), t.to_string())).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece {
    Block(V3, V3),
    /// A slope up along x, from the first corner's height to the second's.
    Ramp(V3, V3),
    /// A vertical zipline at x, y, from the one height to the other.
    Zipline(f32, f32, f32, f32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Course {
    /// Easiest first: in the order of their files' names. Never empty.
    pub lessons: Vec<Lesson>,
    yards: BTreeMap<String, Vec<Piece>>,
}

/// The lines that say something, with their number.
fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines().enumerate().map(|(i, l)| (i + 1, l.trim())).filter(|(_, l)| !l.is_empty() && !l.starts_with('#'))
}

fn number(s: &str) -> Result<f32, String> {
    s.trim().parse::<f32>().ok().filter(|x| x.is_finite()).ok_or_else(|| format!("{s:?} is not a number"))
}

fn numbers<const N: usize>(s: &str) -> Result<[f32; N], String> {
    let v = s.split_whitespace().map(number).collect::<Result<Vec<_>, _>>()?;
    v.try_into().map_err(|v: Vec<f32>| format!("{N} numbers wanted, {} given", v.len()))
}

fn keys(s: &str) -> Result<u32, String> {
    s.split_whitespace().try_fold(0, |bits, k| {
        Ok(bits | match k {
            "forward" => W,
            "back" => S,
            "left" => A,
            "right" => D,
            "crouch" => DUCK,
            "jump" => JUMP,
            "use" => USE,
            _ => return Err(format!("no key {k:?}: forward, back, left, right, crouch, jump, use")),
        })
    })
}

fn when(s: &str) -> Result<When, String> {
    let (word, rest) = s.split_once(' ').unwrap_or((s, ""));
    Ok(match (word, rest) {
        ("now", "") => When::Now,
        ("after", t) => When::After(number(t)?),
        ("speed", v) => When::Speed(number(v)?),
        ("along", x) => When::Along(number(x)?),
        ("next", "frame") => When::NextFrame,
        ("slide", "ready") => When::SlideReady,
        ("landed", "") => When::Landed,
        ("on", "wall") => When::OnWall,
        ("on", "zipline") => When::OnZip,
        ("mantling", "") => When::Mantling,
        ("glide", "window") => When::GlideWindow,
        _ => return Err(format!("no moment {s:?}: now, after S, next frame, speed V, along X, slide ready, landed, on wall, on zipline, mantling, glide window")),
    })
}

/// A line of a chain, `steps` what the chain has so far.
fn chain_line(word: &str, rest: &str, steps: &mut Vec<Step>, chains: &BTreeMap<String, Vec<Step>>) -> Result<(), String> {
    match word {
        "do" => steps.extend(chains.get(rest).ok_or_else(|| format!("no chain {rest:?}"))?.iter().cloned()),
        "step" => steps.push(Step { say: Arc::from(rest), keys: 0, tap: 0, count: 1, when: When::Now, window: 0.1, yaw: 0.0, air: false }),
        "hold" | "tap" | "due" | "within" | "look" | "airborne" => {
            let step = steps.last_mut().ok_or_else(|| format!("{word:?} before any step"))?;
            match word {
                "hold" => step.keys = keys(rest)?,
                "tap" => {
                    let (key, count) = rest.split_once(" x").unwrap_or((rest, "1"));
                    step.tap = keys(key)?;
                    step.count = count.parse().ok().filter(|n| (1..=20).contains(n)).ok_or_else(|| format!("{count:?} taps: 1 to 20"))?;
                }
                "due" => step.when = when(rest)?,
                "within" => step.window = number(rest).and_then(|x| if 0.0 < x { Ok(x) } else { Err("a window is longer than 0".into()) })?,
                "look" => step.yaw = number(rest)?,
                _ => step.air = true,
            }
        }
        _ => return Err(format!("no such line: {word:?}")),
    }
    Ok(())
}

/// Reads `text` line by line; an error says where it is.
fn read(path: &str, text: &str, mut line: impl FnMut(&str, &str) -> Result<(), String>) -> Result<(), String> {
    for (n, l) in lines(text) {
        let (word, rest) = l.split_once(char::is_whitespace).unwrap_or((l, ""));
        line(word, rest.trim()).map_err(|e| format!("{path}:{n}: {e}"))?;
    }
    Ok(())
}

fn lesson(path: &str, text: &str, chains: &BTreeMap<String, Vec<Step>>) -> Result<Lesson, String> {
    let mut l = Lesson { name: String::new(), tier: String::new(), about: String::new(), yard: "flat".into(), goal: Goal::Speed, turn: 600.0, steps: Vec::new(), cycle: Vec::new(), swaps: false, laps: 3 };
    let mut looping = false;
    read(path, text, |word, rest| {
        match word {
            "loop" if looping || l.steps.is_empty() => return Err("one loop, after the steps that lead into it".into()),
            "loop" => {
                looping = true;
                l.swaps = match rest {
                    "" => false,
                    "other side" => true,
                    _ => return Err(format!("{rest:?} after loop: nothing, or \"other side\"")),
                };
            }
            "laps" => l.laps = rest.parse().ok().filter(|n| (1..=9).contains(n)).ok_or_else(|| format!("{rest:?} laps: 1 to 9"))?,
            "name" => l.name = rest.into(),
            "tier" => l.tier = rest.into(),
            "about" => l.about = rest.into(),
            "yard" => l.yard = rest.into(),
            "turn" => l.turn = number(rest)?,
            "goal" => {
                l.goal = match rest {
                    "speed" => Goal::Speed,
                    "turn" => Goal::Turn,
                    "height" => Goal::Height,
                    "travel" => Goal::Travel,
                    "stay" => Goal::Stay,
                    "free" => Goal::Free,
                    _ => return Err(format!("no goal {rest:?}: speed, turn, height, travel, stay, free")),
                }
            }
            _ => return chain_line(word, rest, if looping { &mut l.cycle } else { &mut l.steps }, chains),
        }
        Ok(())
    })?;
    if l.name.is_empty() {
        return Err(format!("{path}: no name"));
    }
    if looping != matches!(l.goal, Goal::Travel | Goal::Stay) || looping && l.cycle.is_empty() {
        return Err(format!("{path}: a loop has inputs, and the goal travel or stay"));
    }
    if l.steps.is_empty() != (l.goal == Goal::Free) || l.steps.len() == 1 {
        return Err(format!("{path}: a lesson has a run-up and a chain, one with the goal free has neither"));
    }
    Ok(l)
}

fn yard(path: &str, text: &str) -> Result<Vec<Piece>, String> {
    let mut out = Vec::new();
    read(path, text, |word, rest| {
        out.push(match word {
            "block" | "ramp" => {
                let [a, b, c, d, e, f] = numbers(rest)?;
                if !(a < d && b < e && c < f) {
                    return Err("the second corner is above and beyond the first".into());
                }
                if word == "block" { Piece::Block([a, b, c], [d, e, f]) } else { Piece::Ramp([a, b, c], [d, e, f]) }
            }
            "zipline" => {
                let [x, y, lo, hi] = numbers(rest)?;
                Piece::Zipline(x, y, lo, hi)
            }
            _ => return Err(format!("no piece {word:?}: block, ramp, zipline")),
        });
        Ok(())
    })?;
    Ok(out)
}

/// Half the floor. A lesson starts near one end and faces the other, with room to travel.
pub const FLOOR: f32 = 16384.0;
pub const START: V3 = [-12288.0, 0.0, 0.0];

impl Course {
    /// The course the files make. A file that cannot be read fails the whole, saying where.
    pub fn read(from: &[&dyn CourseFiles]) -> Result<Course, String> {
        let files: BTreeMap<String, String> = from.iter().flat_map(|f| f.files()).collect();
        let of = |dir: &'static str, ext: &'static str| files.iter().filter_map(move |(p, t)| Some((p.strip_prefix(dir)?.strip_suffix(ext)?, p.as_str(), t.as_str())));
        let mut chains = BTreeMap::new();
        for (name, path, text) in of("chains/", ".chain") {
            let mut steps = Vec::new();
            // A chain is made of steps alone: chains within chains would hide what is pressed.
            read(path, text, |word, rest| if word == "do" { Err("a chain holds steps only".into()) } else { chain_line(word, rest, &mut steps, &BTreeMap::new()) })?;
            chains.insert(name.to_string(), steps);
        }
        let yards = of("yards/", ".yard").map(|(name, path, text)| Ok((name.to_string(), yard(path, text)?))).collect::<Result<BTreeMap<_, _>, String>>()?;
        let mut lessons = Vec::<Lesson>::new();
        for (_, path, text) in of("lessons/", ".lesson") {
            let l = lesson(path, text, &chains)?;
            if !yards.contains_key(&l.yard) {
                return Err(format!("{path}: no yard {:?}", l.yard));
            }
            if lessons.iter().any(|x| x.name.eq_ignore_ascii_case(&l.name)) {
                return Err(format!("{path}: another lesson is named {:?}", l.name));
            }
            lessons.push(l);
        }
        if lessons.is_empty() {
            return Err("no lessons".into());
        }
        Ok(Course { lessons, yards })
    }

    pub fn built_in() -> Course {
        Course::read(&[&BuiltIn]).expect("the built-in course is tested")
    }

    pub fn find(&self, name: &str) -> Option<usize> {
        self.lessons.iter().position(|l| l.name.eq_ignore_ascii_case(name))
    }

    /// A floor with one lesson's yard on it and nothing else. Every lesson is a spawn point of it.
    pub fn map(&self, lesson: usize) -> TestMap {
        let (f, o) = (FLOOR, START);
        let mut t = Vec::new();
        quad(&mut t, [-f, -f, 0.0], [f, -f, 0.0], [f, f, 0.0], [-f, f, 0.0]);
        let spots = self.lessons.iter().map(|l| Spot { name: l.name.clone(), origin: o, yaw: 0.0 }).collect();
        let mut ziplines = Vec::<Zipline>::new();
        for piece in &self.yards[&self.lessons[lesson].yard] {
            match *piece {
                Piece::Block(lo, hi) => block(&mut t, o, lo, hi),
                Piece::Ramp(lo, hi) => {
                    let at = |x: f32, y: f32, z: f32| [o[0] + x, o[1] + y, o[2] + z];
                    quad(&mut t, at(lo[0], lo[1], lo[2]), at(hi[0], lo[1], hi[2]), at(hi[0], hi[1], hi[2]), at(lo[0], hi[1], lo[2]));
                }
                Piece::Zipline(x, y, lo, hi) => {
                    let id = ziplines.len() as u32 + 1;
                    let points = vec![[o[0] + x, o[1] + y, lo], [o[0] + x, o[1] + y, hi]];
                    let mut z = Zipline::line(id, points.clone(), id + 1, 0.0);
                    z.kind = VERTICAL;
                    ziplines.push(z);
                    ziplines.push(Zipline::end(id + 1, points[1], id, 0.0));
                }
            }
        }
        TestMap { tris: t, spots, ziplines, props: Vec::new() }
    }
}

fn quad(t: &mut Vec<Tri>, a: V3, b: V3, c: V3, d: V3) {
    t.push([a, b, c]);
    t.push([a, c, d]);
}

fn block(t: &mut Vec<Tri>, o: V3, lo: V3, hi: V3) {
    let [x0, y0, z0] = [o[0] + lo[0], o[1] + lo[1], o[2] + lo[2]];
    let [x1, y1, z1] = [o[0] + hi[0], o[1] + hi[1], o[2] + hi[2]];
    quad(t, [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]);
    quad(t, [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]);
    quad(t, [x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]);
    quad(t, [x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1]);
    quad(t, [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]);
}
