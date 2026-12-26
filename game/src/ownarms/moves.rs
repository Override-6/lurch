//! The moves of the arms (`assets/arms/arms.moves`, whose head tells the format): each a few key
//! poses of each hand, gone through smoothly.

use std::collections::HashMap;

/// A hand: its wrist from the eye (outward, up, forward, in cm), its turn (up, inward, and the
/// palm inward, in degrees), how far the fingers and the thumb are closed (0 to 1).
pub type Hand = [f32; 8];

/// What moves a clip on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pace {
    /// Goes round once in this many seconds.
    Loop(f32),
    /// Goes round once in this many units of way made.
    Stride(f32),
    /// Plays once over whatever goes on, in this many seconds.
    Once(f32),
    /// Follows how far a mantle is.
    Mantle,
}

#[derive(Clone, Debug)]
pub struct Clip {
    pub pace: Pace,
    /// How long it takes to come in and to go, in seconds.
    pub fade: (f32, f32),
    /// Right then left; a hand with no key is left to the clip below.
    keys: [Vec<(f32, Hand)>; 2],
}

pub struct Moves(HashMap<String, Clip>);

/// The clips the arms cannot do without.
pub const NEEDED: [&str; 9] = ["idle", "run", "sprint", "crouch", "slide", "air", "climb", "zipline", "mantle"];

impl Moves {
    pub fn parse(text: &str) -> Result<Moves, String> {
        let mut all: HashMap<String, Clip> = HashMap::new();
        let mut name = String::new();
        for (n, line) in text.lines().enumerate() {
            let w: Vec<&str> = line.split('#').next().unwrap_or("").split_whitespace().collect();
            if w.is_empty() {
                continue;
            }
            let wrong = |what: &str| format!("line {}: {what}", n + 1);
            let nums = |from: usize| w[from.min(w.len())..].iter().map(|v| v.parse::<f32>().ok().filter(|v| v.is_finite())).collect::<Option<Vec<f32>>>().ok_or_else(|| wrong("not a number"));
            match w[0] {
                "clip" => {
                    let (at, pace) = match (w.get(2).copied(), w.get(3).and_then(|v| v.parse::<f32>().ok()).filter(|v| *v > 0.0)) {
                        (Some("loop"), Some(v)) => (4, Pace::Loop(v)),
                        (Some("stride"), Some(v)) => (4, Pace::Stride(v)),
                        (Some("once"), Some(v)) => (4, Pace::Once(v)),
                        (Some("mantle"), _) => (3, Pace::Mantle),
                        _ => return Err(wrong("a clip is loop, stride or once with its length, or mantle")),
                    };
                    let &[come, go] = &nums(at)?[..] else { return Err(wrong("a clip ends with the seconds it takes to come and to go")) };
                    name = w[1].to_string();
                    all.insert(name.clone(), Clip { pace, fade: (come.max(1e-3), go.max(1e-3)), keys: [Vec::new(), Vec::new()] });
                }
                "right" | "left" | "both" => {
                    let v = nums(1)?;
                    let Ok(v) = <[f32; 9]>::try_from(v) else { return Err(wrong("a key is a time and 8 numbers")) };
                    let hand: Hand = std::array::from_fn(|i| v[i + 1]);
                    let c = all.get_mut(&name).ok_or_else(|| wrong("a key before its clip"))?;
                    for (k, track) in c.keys.iter_mut().enumerate() {
                        if w[0] == "both" || (w[0] == "left") == (k == 1) {
                            if !(0.0..=1.0).contains(&v[0]) || track.last().is_some_and(|l| l.0 >= v[0]) {
                                return Err(wrong("times go up from 0 to 1"));
                            }
                            track.push((v[0], hand));
                        }
                    }
                }
                other => return Err(wrong(&format!("{other} is not known here"))),
            }
        }
        for n in NEEDED {
            if !all.get(n).is_some_and(|c| c.keys.iter().all(|k| !k.is_empty())) {
                return Err(format!("no clip {n} with both hands"));
            }
        }
        Ok(Moves(all))
    }

    pub fn get(&self, name: &str) -> Option<&Clip> {
        self.0.get(name)
    }

    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.0.keys()
    }
}

impl Clip {
    fn round(&self) -> bool {
        matches!(self.pace, Pace::Loop(_) | Pace::Stride(_))
    }

    /// The hands at `t`, 0 to 1.
    pub fn at(&self, t: f32) -> [Option<Hand>; 2] {
        [0, 1].map(|h| sample(&self.keys[h], t, self.round()))
    }
}

fn sample(keys: &[(f32, Hand)], t: f32, round: bool) -> Option<Hand> {
    let n = keys.len();
    if n < 2 {
        return keys.first().map(|k| k.1);
    }
    let t = if round { t.rem_euclid(1.0) } else { t.clamp(keys[0].0, keys[n - 1].0) };
    // The key before `t`, its time taken past an end of the round when needed.
    let key = |i: isize| {
        if round {
            let (turn, k) = (i.div_euclid(n as isize), i.rem_euclid(n as isize) as usize);
            (keys[k].0 + turn as f32, keys[k].1)
        } else {
            keys[i.clamp(0, n as isize - 1) as usize]
        }
    };
    let before = keys.partition_point(|k| k.0 <= t) as isize - 1;
    let before = if round { before } else { before.clamp(0, n as isize - 2) };
    let [a, b, c, d] = [-1, 0, 1, 2].map(|i| key(before + i));
    let span = c.0 - b.0;
    let u = ((t - b.0) / span).clamp(0.0, 1.0);
    let (u2, u3) = (u * u, u * u * u);
    Some(std::array::from_fn(|i| {
        let tangent = |p: &(f32, Hand), q: &(f32, Hand)| if q.0 > p.0 { (q.1[i] - p.1[i]) / (q.0 - p.0) * span } else { 0.0 };
        let (m0, m1) = (tangent(&a, &c), tangent(&b, &d));
        // A move that starts or ends stands still there.
        let m0 = if a.0 == b.0 { 0.0 } else { m0 };
        let m1 = if c.0 == d.0 { 0.0 } else { m1 };
        (2.0 * u3 - 3.0 * u2 + 1.0) * b.1[i] + (u3 - 2.0 * u2 + u) * m0 + (3.0 * u2 - 2.0 * u3) * c.1[i] + (u3 - u2) * m1
    }))
}

pub fn mix(a: Hand, b: Hand, k: f32) -> Hand {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}
