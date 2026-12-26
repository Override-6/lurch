//! The rope's geometry: lengths, the nearest point, and how far a rider moves along it.

use super::*;

pub(super) fn span(a: V3, b: V3) -> f32 {
    ((b[1] - a[1]) * (b[1] - a[1]) + (b[0] - a[0]) * (b[0] - a[0]) + (b[2] - a[2]) * (b[2] - a[2])).sqrt()
}

fn span_at(pts: &[V3], spans: &[f32], i: usize) -> f32 {
    match spans.get(i) {
        Some(&d) if d >= 0.0 => d,
        _ => span(pts[i], pts[i + 1]),
    }
}

fn rope_length(pts: &[V3], spans: &[f32]) -> f32 {
    (0..pts.len().saturating_sub(1)).fold(0.0, |l, i| l + span_at(pts, spans, i))
}

/// Where along the rope, 0 to 1 by length, the point nearest `q` lies.
pub fn rope_param(q: V3, pts: &[V3], spans: &[f32]) -> f32 {
    let total = rope_length(pts, spans);
    let (mut best, mut best_t, mut best_along) = (f32::MAX, f32::MAX, 0.0f32);
    let (mut a, mut b) = (0, 1);
    let mut along = 0.0f32;
    for i in 1..pts.len() {
        let p = pts[i - 1];
        let d = sub(pts[i], p);
        let l2 = (d[1] * d[1] + d[0] * d[0]) + d[2] * d[2];
        let t = if 1e-5 <= l2 {
            let t = (((d[1] * q[1] + d[0] * q[0]) + d[2] * q[2]) - ((d[0] * p[0] + d[1] * p[1]) + d[2] * p[2])) / l2;
            if 0.0 <= t { if 1.0 < t { 1.0 } else { t } } else { 0.0 }
        } else {
            0.0
        };
        let c = [d[0] * t + p[0], d[1] * t + p[1], d[2] * t + p[2]];
        let e = sub(q, c);
        let d2 = (e[1] * e[1] + e[0] * e[0]) + e[2] * e[2];
        if d2 <= best {
            best = d2;
            best_t = t;
            best_along = along;
            a = i - 1;
            b = i;
        }
        along += span_at(pts, spans, i - 1);
    }
    let d = sub(pts[b], pts[a]);
    let (x, y, z) = (d[0] * best_t, d[1] * best_t, d[2] * best_t);
    let r = (((y * y + x * x) + z * z).sqrt() + best_along) / total;
    let r = if r > 0.0 { r } else { 0.0 };
    if r < 1.0 { r } else { 1.0 }
}

/// One call's travel along the rope from `param`: the speed along it grows by `accel` from
/// what `vel` carries along the current span (at least 0.01), to at most `max_speed`, and
/// stops at the far end (the near end riding in reverse; 30 short of a vine's tail). Returns
/// the point reached, the velocity along the span there and the new parameter.
#[allow(clippy::too_many_arguments)]
pub fn rope_advance(reverse: bool, vine: bool, accel: f32, max_speed: f32, pts: &[V3], spans: &[f32], param: f32, vel: V3, dt: f32) -> (V3, V3, f32) {
    let n = pts.len();
    let total = rope_length(pts, spans);
    let segment = |at: f32| {
        let mut rem = at;
        for i in 0..n - 1 {
            let s = span_at(pts, spans, i);
            if s >= rem {
                return (i, i + 1, rem, s);
            }
            rem -= s;
        }
        (n - 2, n - 1, rem, -1.0)
    };
    let (a, b, _, _) = segment(total * param);
    let target = if reverse {
        0.0
    } else if vine {
        let x = total - VINE_STOP;
        (if 0.0 > x { 0.0 } else { x }) / total
    } else {
        1.0
    };
    let mut dir = unit(sub(pts[b], pts[a]));
    if target < param {
        dir = neg(dir);
    }
    let along = (dir[1] * vel[1] + dir[0] * vel[0]) + dir[2] * vel[2];
    let s = dt * accel + if 0.01 > along { 0.01 } else { along };
    let speed = if max_speed < s { max_speed } else { s };
    let step = dt * speed / total;
    let p = if param <= target {
        let x = step + param;
        if target < x { target } else { x }
    } else {
        let x = param - step;
        if target > x { target } else { x }
    };
    let total = rope_length(pts, spans);
    let (a, b, rem, s) = segment(total * p);
    let pos = if s < 0.0 {
        pts[n - 1]
    } else if 0.0 < s {
        let t = rem / s;
        let (u, v) = (pts[a], pts[b]);
        [(v[0] - u[0]) * t + u[0], (v[1] - u[1]) * t + u[1], (v[2] - u[2]) * t + u[2]]
    } else {
        pts[a]
    };
    let d = sub(pts[b], pts[a]);
    let l = ((d[0] * d[0] + d[1] * d[1]) + d[2] * d[2]).sqrt();
    let inv = 1.0 / if l > TINY { l } else { TINY };
    let mut dir = [d[0] * inv, d[1] * inv, d[2] * inv];
    if reverse {
        dir = neg(dir);
    }
    (pos, scale(dir, speed), p)
}

fn unit(d: V3) -> V3 {
    let l = ((d[1] * d[1] + d[0] * d[0]) + d[2] * d[2]).sqrt();
    let inv = 1.0 / if l > TINY { l } else { TINY };
    [inv * d[0], inv * d[1], inv * d[2]]
}

/// The squared distance from `q` to the polyline.
pub(super) fn polyline_distance2(q: V3, pts: &[V3]) -> f32 {
    let e = sub(q, pts[0]);
    let mut best = (e[1] * e[1] + e[0] * e[0]) + e[2] * e[2];
    for w in pts.windows(2) {
        let (p, d) = (w[0], sub(w[1], w[0]));
        let l2 = (d[1] * d[1] + d[0] * d[0]) + d[2] * d[2];
        let t = if 1e-5 <= l2 {
            let t = (((d[1] * q[1] + d[0] * q[0]) + d[2] * q[2]) - ((d[0] * p[0] + d[1] * p[1]) + d[2] * p[2])) / l2;
            if 0.0 <= t { if 1.0 < t { 1.0 } else { t } } else { 0.0 }
        } else {
            0.0
        };
        let c = [t * d[0] + p[0], t * d[1] + p[1], t * d[2] + p[2]];
        let e = sub(c, q);
        let d2 = (e[1] * e[1] + e[0] * e[0]) + e[2] * e[2];
        if d2 < best {
            best = d2;
        }
    }
    best
}

/// Keeps the part of segment `a`..`b` on the side of the plane (normal `n` through `q`) it
/// faces; false when none of it does.
fn clip_to_plane(n: V3, q: V3, a: &mut V3, b: &mut V3) -> bool {
    let side = |p: V3| (((p[1] - q[1]) * n[1] + (p[0] - q[0]) * n[0]) + (p[2] - q[2]) * n[2]) + 0.0;
    let (da, db) = (side(*a), side(*b));
    if da >= 0.0 {
        if db < 0.0 {
            let k = 1.0 / (da - db);
            *b = std::array::from_fn(|i| (b[i] - a[i]) * da * k + a[i]);
        }
        true
    } else if db < 0.0 {
        false
    } else {
        let k = 1.0 / (db - da);
        *a = std::array::from_fn(|i| (a[i] - b[i]) * db * k + b[i]);
        true
    }
}

fn max_abs3(v: V3) -> f32 {
    let m = if v[0].abs() > v[1].abs() { v[0].abs() } else { v[1].abs() };
    if m > v[2].abs() { m } else { v[2].abs() }
}

/// Where along line `p1`..`p2` it passes closest to line `p3`..`p4`.
fn line_line(p1: V3, p2: V3, p3: V3, p4: V3) -> Option<f32> {
    let d43 = sub(p4, p3);
    let d13 = sub(p1, p3);
    if 1e-6 > max_abs3(d43) {
        return None;
    }
    let d21 = sub(p2, p1);
    if 1e-6 > max_abs3(d21) {
        return None;
    }
    let d1343 = (d43[1] * d13[1] + d43[0] * d13[0]) + d43[2] * d13[2];
    let d4321 = (d21[0] * d43[0] + d21[1] * d43[1]) + d21[2] * d43[2];
    let d4343 = (d43[1] * d43[1] + d43[0] * d43[0]) + d43[2] * d43[2];
    let d2121 = (d21[1] * d21[1] + d21[0] * d21[0]) + d21[2] * d21[2];
    let denom = d2121 * d4343 - d4321 * d4321;
    if 1e-6 > denom.abs() {
        return None;
    }
    let d1321 = (d21[1] * d13[1] + d21[0] * d13[0]) + d21[2] * d13[2];
    Some((d4321 * d1343 - d1321 * d4343) / denom)
}

/// The point of segment `a`..`b` the view ray from `p0` along `d` passes nearest, and how far
/// from the ray it is, measured from `near` along it.
pub(super) fn nearest_to_ray(p0: V3, d: V3, near: f32, a: V3, b: V3) -> Option<(V3, f32)> {
    let r0 = [d[0] * near + p0[0], d[1] * near + p0[1], d[2] * near + p0[2]];
    let (mut ca, mut cb) = (a, b);
    if !clip_to_plane(d, r0, &mut ca, &mut cb) {
        return None;
    }
    let a1 = sub(ca, p0);
    let b1 = sub(cb, p0);
    let k = (d[1] * r0[1] + d[0] * r0[0]) + d[2] * r0[2];
    let pd = || (p0[1] * d[1] + p0[0] * d[0]) + p0[2] * d[2];
    let da = (d[1] * a1[1] + d[0] * a1[0]) + d[2] * a1[2];
    let ta = if da == 0.0 { 0.0 } else { (k - pd()) * (1.0 / da) };
    let db = (d[1] * b1[1] + d[0] * b1[0]) + d[2] * b1[2];
    let tb = if db == 0.0 { 0.0 } else { (k - pd()) * (1.0 / db) };
    let clamp01 = |t: f32| {
        let t = if t > 0.0 { t } else { 0.0 };
        if t < 1.0 { t } else { 1.0 }
    };
    let (ta, tb) = (clamp01(ta), clamp01(tb));
    let pa = [a1[0] * ta + p0[0], a1[1] * ta + p0[1], a1[2] * ta + p0[2]];
    let pb = [b1[0] * tb + p0[0], b1[1] * tb + p0[1], b1[2] * tb + p0[2]];
    let e = sub(pb, pa);
    let l2 = (e[1] * e[1] + e[0] * e[0]) + e[2] * e[2];
    let t = if 1e-5 > l2 {
        0.0
    } else {
        let t = (((r0[1] * e[1] + r0[0] * e[0]) + r0[2] * e[2]) - ((e[1] * pa[1] + e[0] * pa[0]) + e[2] * pa[2])) / l2;
        if 0.0 > t { 0.0 } else if 1.0 < t { 1.0 } else { t }
    };
    let p = [e[0] * t + pa[0], e[1] * t + pa[1], e[2] * t + pa[2]];
    let s = line_line(a, b, p0, p)?;
    let s = clamp01(s);
    let point = [(b[0] - a[0]) * s + a[0], (b[1] - a[1]) * s + a[1], (b[2] - a[2]) * s + a[2]];
    let f = sub(p, r0);
    Some((point, ((f[1] * f[1] + f[0] * f[0]) + f[2] * f[2]).sqrt()))
}

/// The part of segment `a`..`b` within 130 of `c`, as parameters along it.
pub(super) fn within_reach(c: V3, a: V3, b: V3) -> Option<(f32, f32)> {
    let d = sub(b, a);
    let ca = sub(a, c);
    let aa = (d[1] * d[1] + d[0] * d[0]) + d[2] * d[2];
    let cc = (ca[0] * ca[0] + ca[1] * ca[1]) + ca[2] * ca[2];
    let (t0, t1) = if aa == 0.0 {
        if cc > SEGMENT_REACH2 {
            return None;
        }
        (0.0, 0.0)
    } else {
        let bb = (ca[1] * d[1] + ca[0] * d[0]) + ca[2] * d[2];
        let bb = bb + bb;
        let disc = bb * bb - (cc - SEGMENT_REACH2) * aa * 4.0;
        if !(0.0 <= disc) {
            return None;
        }
        let r = disc.sqrt();
        let (t0, t1) = ((-bb - r) * (0.5 / aa), (r - bb) * (0.5 / aa));
        if !(t0 <= 1.0 && 0.0 <= t1) {
            return None;
        }
        (t0, t1)
    };
    Some((if 0.0 <= t0 { t0 } else { 0.0 }, if t1 <= 1.0 { t1 } else { 1.0 }))
}
