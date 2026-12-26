//! Reading a sequence's compressed bone tracks.

use super::*;

/// Where the next run of values starts, in bytes from this one (the table at 0x172d9f0).
fn next_run(d: &Blob, at: usize) -> usize {
    let (valid, total) = (d.u8(at) as usize, d.u8(at + 1) as i32);
    let [base, add, per] = SEEK[valid.min(19)];
    let v = per as i32 * total + add as i32;
    (((v + (v >> 31 & 15)) >> 4) + base as i32) as usize * 2
}

/// The run holding `frame`, and the frame within it.
fn seek(d: &Blob, mut at: usize, mut frame: i32) -> (usize, i32) {
    while d.u8(at + 1) as i32 <= frame {
        frame -= d.u8(at + 1) as i32;
        at += next_run(d, at);
    }
    (at, frame)
}

/// One value of a run at `frame` (0x1c8c30).
fn extract(d: &Blob, at: usize, frame: i32, scale: f32) -> f32 {
    let valid = d.u8(at);
    let word = |i: usize| d.i16(at + 2 + 2 * i);
    match valid {
        0 => word(frame as usize) as i32 as f32 * scale,
        1 => {
            let mut v = word(0);
            if 0 < frame {
                v = v.wrapping_add(d.u8(at + frame as usize + 3) as i8 as i16);
            }
            v as i32 as f32 * scale
        }
        _ => {
            let n = valid as i32 - 2;
            let (bits, extra) = ((n / 6) as usize, (n % 6) as usize);
            let inv = 1.0 / (d.u8(at + 1) as i32 - 1) as f32;
            let mut value = word(0) as i32 as f32;
            if extra != 0 {
                let c = frame as f32 * inv;
                let mut f = 1.0f32;
                for k in 1..=extra {
                    f *= c;
                    value += word(k) as i32 as f32 * f;
                }
            }
            if bits != 0 {
                let nb = FRAME_BITS[bits] as i32;
                let off = nb * frame;
                let w = d.u16(at + 4 + 2 * (extra + (off >> 4) as usize)) as u32;
                let v = (w >> (off & 15)) & ((1u32 << nb) - 1);
                value = (v * 2) as i32 as f32 + (value - FRAME_BIAS[bits]);
            }
            value * scale
        }
    }
}

/// The values at `frame` and the frame after, the second from the next run at a run's end
/// (0x1c8e50).
fn extract2(d: &Blob, at: usize, frame: i32, scale: f32) -> (f32, f32) {
    let (at, k) = seek(d, at, frame);
    let total = d.u8(at + 1) as i32;
    if total - 1 <= k {
        return (extract(d, at, k, scale), extract(d, at + next_run(d, at), 0, scale));
    }
    if d.u8(at) == 1 {
        let base = d.i16(at + 2);
        let v2 = (d.u8(at + k as usize + 4) as i8 as i32 + base as i32) as f32 * scale;
        return (extract(d, at, k, scale), v2);
    }
    (extract(d, at, k, scale), extract(d, at, k + 1, scale))
}

fn extract1(d: &Blob, at: usize, frame: i32, scale: f32) -> f32 {
    let (at, k) = seek(d, at, frame);
    extract(d, at, k, scale)
}

/// Half-precision to single, exactly (the SSE conversion in 0x1c97b0 and 0x1c9b40).
pub fn half(h: u16) -> f32 {
    let sign = (h as u32 & 0x8000) << 16;
    let em = h as u32 & 0x7fff;
    let bits = if em < 0x400 {
        (f32::from_bits((em << 13) + 0x3880_0000) - f32::from_bits(0x3880_0000)).to_bits()
    } else if em >= 0x7c00 {
        (em << 13) + 0x7000_0000
    } else {
        (em << 13) + 0x3800_0000
    };
    f32::from_bits(bits | sign)
}

/// The game's SIMD sine and cosine of half an angle (inside 0x42e940): Cody-Waite reduction by
/// quarter turns and two polynomials.
fn sincos_half(a: f32) -> (f32, f32) {
    let h = a * 0.5;
    let q = (f32::from_bits(0x3f22_f983) * h).round_ties_even() as i32;
    let qf = q as f32;
    let r = ((h - f32::from_bits(0x3fc9_1000) * qf) - f32::from_bits(0xb695_7000) * qf) - f32::from_bits(0xb06f_4b9e) * qf;
    let r2 = r * r;
    let sin = ((f32::from_bits(0xb94d_6102) * r2 + f32::from_bits(0x3c08_85d2)) * r2 + f32::from_bits(0xbe2a_aaa8)) * (r2 * r) + r;
    let cos =
        (((f32::from_bits(0x37cf_14c2) * r2 + f32::from_bits(0xbab6_0b22)) * r2 + f32::from_bits(0x3d2a_aaa9)) * r2 + -0.5) * r2 + 1.0;
    let even = q & 1 == 0;
    let s = if even { sin } else { cos };
    let c = if even { cos } else { sin };
    let s = f32::from_bits(s.to_bits() ^ (((q & 2) as u32) << 30));
    let c = f32::from_bits(c.to_bits() ^ ((((q + 1) & 2) as u32) << 30));
    (s, c)
}

/// AngleQuaternion (0x42e940): RadianEuler (roll, pitch, yaw) to a quaternion.
pub fn angle_quaternion(a: V3) -> Quat {
    let (sr, cr) = sincos_half(a[0]);
    let (sp, cp) = sincos_half(a[1]);
    let (sy, cy) = sincos_half(a[2]);
    let sr_cp = cp * sr;
    let cr_sp = cr * sp;
    let cr_cp = cp * cr;
    let sr_sp = sp * sr;
    [cy * sr_cp - sy * cr_sp, cy * cr_sp + sy * sr_cp, sy * cr_cp - cy * sr_sp, cy * cr_cp + sy * sr_sp]
}

/// rsqrtps: the hardware's approximate reciprocal square root, as the game gets it.
#[cfg(target_arch = "x86_64")]
fn rsqrt4(v: [f32; 4]) -> [f32; 4] {
    use std::arch::x86_64::{_mm_loadu_ps, _mm_rsqrt_ps, _mm_storeu_ps};
    let mut out = [0.0f32; 4];
    // SAFETY: SSE is part of the x86_64 baseline; both pointers are to four floats.
    unsafe { _mm_storeu_ps(out.as_mut_ptr(), _mm_rsqrt_ps(_mm_loadu_ps(v.as_ptr()))) };
    out
}

#[cfg(not(target_arch = "x86_64"))]
fn rsqrt4(v: [f32; 4]) -> [f32; 4] {
    v.map(|x| 1.0 / x.sqrt())
}

/// The four lanes of a horizontal sum as the SIMD code forms them: pairs, then reversed pairs.
pub(super) fn hsum(p: [f32; 4]) -> [f32; 4] {
    let a = [p[1] + p[0], p[0] + p[1], p[3] + p[2], p[2] + p[3]];
    [a[3] + a[0], a[2] + a[1], a[1] + a[2], a[0] + a[3]]
}

/// q scaled to unit length with one Newton step on rsqrtps; `zero_keeps` leaves a zero-length
/// quaternion alone (0x1c9450), otherwise the length is floored at FLT_MIN (0x1d2dc0).
pub(super) fn normalize(q: Quat, zero_keeps: bool) -> Quat {
    let mut len = hsum([q[0] * q[0], q[1] * q[1], q[2] * q[2], q[3] * q[3]]);
    if !zero_keeps {
        len = len.map(|l| l.max(f32::MIN_POSITIVE));
    }
    let r = rsqrt4(len);
    let mut out = [0.0; 4];
    for i in 0..4 {
        let n = (3.0 - r[i] * len[i] * r[i]) * (r[i] * 0.5) * q[i];
        out[i] = if zero_keeps && len[i] == 0.0 { q[i] } else { n };
    }
    out
}

/// `±a * q1 + b * q2` with the sign of `a` taken per lane from dot(q2, q1), then normalised:
/// the blend in 0x1c9450 and 0x1d2dc0.
pub(super) fn blend(q1: Quat, a: f32, q2: Quat, b: f32, zero_keeps: bool) -> Quat {
    let dot = hsum([q2[0] * q1[0], q2[1] * q1[1], q2[2] * q1[2], q2[3] * q1[3]]);
    let mut out = [0.0; 4];
    for i in 0..4 {
        let sa = f32::from_bits((dot[i].to_bits() & 0x8000_0000) ^ a.to_bits());
        out[i] = sa * q1[i] + b * q2[i];
    }
    normalize(out, zero_keeps)
}

/// CalcBoneQuaternion (0x1c9450): a bone's rotation at `frame` + `s`.
fn calc_bone_quaternion(frame: i32, s: f32, d: &Blob, rle: usize, cur: &mut usize, base: V3, q: &mut Quat) {
    let at = *cur;
    if d.u16(rle) >> 14 & 1 == 0 {
        let bits = d.u64(at);
        let c = |v: u64| ((v & 0x1f_ffff) as i32 - 0x10_0000) as f32 * QUAT64_SCALE;
        let (x, y, z) = (c(bits), c(bits >> 21), c(bits >> 42));
        let mut w = (1.0 - (y * y + x * x + z * z)).sqrt();
        if (bits as i64) < 0 {
            w = -w;
        }
        *q = [x, y, z, w];
        *cur = at + 8;
        return;
    }
    let vp = d.u16(at);
    let base_at = at + (vp & 0x1fff) as usize;
    let tracks = [base_at, base_at + d.u8(at + 2) as usize * 2, base_at + d.u8(at + 3) as usize * 2];
    *cur = at + 4;
    if s == 0.0 {
        let mut a = [0.0; 3];
        for j in 0..3 {
            a[j] = if vp >> (15 - j) & 1 != 0 { extract1(d, tracks[j], frame, ROT_SCALE) } else { base[j] };
        }
        *q = angle_quaternion(a);
        return;
    }
    let (mut a1, mut a2) = ([0.0; 3], [0.0; 3]);
    for j in 0..3 {
        if vp >> (15 - j) & 1 != 0 {
            (a1[j], a2[j]) = extract2(d, tracks[j], frame, ROT_SCALE);
        } else {
            (a1[j], a2[j]) = (base[j], base[j]);
        }
    }
    if a1 == a2 {
        *q = angle_quaternion(a1);
        return;
    }
    let q1 = angle_quaternion(a1);
    let q2 = angle_quaternion(a2);
    *q = blend(q2, s, q1, 1.0 - s, true);
}

/// CalcBonePosition (0x1c97b0) and CalcBoneScale (0x1c9b40): animated tracks add to what is
/// there, a fixed value replaces it.
#[allow(clippy::too_many_arguments)] // the oracle's own arguments, which both callers share
fn calc_bone_vector(frame: i32, s: f32, d: &Blob, rle: usize, cur: &mut usize, flag_bit: u32, scaled: bool, out: &mut V3) {
    let at = *cur;
    if (d.u16(rle) as u32) >> flag_bit & 1 == 0 {
        *out = [half(d.u16(at)), half(d.u16(at + 2)), half(d.u16(at + 4))];
        *cur = at + 6;
        return;
    }
    let (scale, vp_at) = if scaled { (d.f32(at), at + 4) } else { (SCALE_SCALE, at) };
    let vp = d.u16(vp_at);
    let base_at = vp_at + (vp & 0x1fff) as usize;
    let tracks = [base_at, base_at + d.u8(vp_at + 2) as usize * 2, base_at + d.u8(vp_at + 3) as usize * 2];
    *cur = vp_at + 4;
    for j in 0..3 {
        if vp >> (15 - j) & 1 == 0 {
            continue;
        }
        if s == 0.0 {
            out[j] += extract1(d, tracks[j], frame, scale);
        } else {
            let (v1, v2) = extract2(d, tracks[j], frame, scale);
            out[j] += (1.0 - s) * v1 + v2 * s;
        }
    }
}

/// CalcAnimation for a rig's sequence (0x1ca3b0): one animation of `seq` at `cycle` into
/// `pose`, for the bones in `bones`.
pub fn calc_animation(sk: &Skeleton, g: &Group, seq: &Seq, anim: usize, cycle: f32, bones: &BoneList, pose: &mut Pose) {
    let d = &seq.desc;
    let numframes = d.i32(anim + 0x10);
    let flags = d.u32(anim + 0xc);
    let f = (numframes - 1) as f32 * cycle;
    let mut frame = f as i32;
    let s = f - frame as f32;
    let st = &g.studio.0;
    let lin = st.i32(hdr::LINEARBONEINDEX) as usize;
    for &b in &bones.bones {
        let b = b as usize;
        if flags & STUDIO_DELTA != 0 {
            pose.q[b] = [0.0, 0.0, 0.0, 1.0];
            pose.pos[b] = [0.0; 3];
            pose.scale[b] = [1.0; 3];
            pose.rot[b] = [0.0; 3];
            continue;
        }
        let gb = g.to_group[b] as usize;
        if lin != 0 {
            let (pos_at, quat_at, rot_at) = (lin + st.i32(lin + 0xc) as usize, lin + st.i32(lin + 0x10) as usize, lin + st.i32(lin + 0x14) as usize);
            pose.q[b] = [st.f32(quat_at + gb * 16), st.f32(quat_at + gb * 16 + 4), st.f32(quat_at + gb * 16 + 8), st.f32(quat_at + gb * 16 + 12)];
            pose.pos[b] = st.v3(pos_at + gb * 12);
            pose.scale[b] = [1.0; 3];
            pose.rot[b] = st.v3(rot_at + gb * 12);
        } else {
            let o = st.i32(hdr::BONEINDEX) as usize + gb * hdr::BONE_SIZE;
            pose.q[b] = [st.f32(o + 0x2c), st.f32(o + 0x30), st.f32(o + 0x34), st.f32(o + 0x38)];
            pose.pos[b] = st.v3(o + 0x20);
            pose.scale[b] = st.v3(o + 0x48);
            pose.rot[b] = st.v3(o + 0x3c);
        }
    }
    if flags & STUDIO_ANIM_DATA == 0 {
        return;
    }
    let (sectionframes, mut index) = (d.i32(anim + 0x30), d.i32(anim + 0x20));
    if sectionframes != 0 {
        let section = if sectionframes < numframes && frame == numframes - 1 {
            let s = (numframes - 1) / sectionframes + 1;
            frame = 0;
            s
        } else {
            let s = frame / sectionframes;
            frame -= s * sectionframes;
            s
        };
        index = d.i32(anim + d.i32(anim + 0x2c) as usize + section as usize * 4);
    }
    let data = (anim as i64 + index as i64) as usize;
    let nbones = st.i32(hdr::NUMBONES);
    let mut rle = data + ((((nbones * 4 + 7) >> 3) + 1) & !1) as usize;
    let _ = sk;
    for gb in 0..nbones as usize {
        let nib = d.u8(data + gb / 2) >> ((gb & 1) * 4) & 7;
        if nib == 0 {
            continue;
        }
        let mb = g.to_model[gb];
        if bones.has(mb) {
            let mb = mb as usize;
            let mut cur = rle + 2;
            if nib & 1 != 0 {
                calc_bone_vector(frame, s, d, rle, &mut cur, 15, true, &mut pose.pos[mb]);
            }
            if nib & 2 != 0 {
                let base = pose.rot[mb];
                calc_bone_quaternion(frame, s, d, rle, &mut cur, base, &mut pose.q[mb]);
            }
            if nib & 4 != 0 {
                calc_bone_vector(frame, s, d, rle, &mut cur, 13, false, &mut pose.scale[mb]);
            }
        }
        rle += (d.u16(rle) & 0x1fff) as usize;
    }
}

/// The bones a sequence touches: those of `bones` with a weight above zero in it (0x1db160).
pub fn seq_bone_list(bones: &BoneList, g: &Group, seq: &Seq) -> BoneList {
    let d = &seq.desc;
    let weights = d.i32(0x9c) as usize;
    let mut out = BoneList::default();
    for &b in &bones.bones {
        let gb = g.to_group[b as usize];
        if gb >= 0 && 0.0 < d.f32(weights + gb as usize * 4) {
            out.push(b);
        }
    }
    out
}
