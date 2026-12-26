use super::*;

#[test]
fn half_floats_convert_exactly() {
    let cases = [(0x3c00, 1.0), (0xc000, -2.0), (0x0001, 2f32.powi(-24)), (0x7bff, 65504.0), (0x8000, -0.0)];
    for (h, want) in cases {
        assert_eq!(half(h).to_bits(), f32::to_bits(want), "{h:#06x}");
    }
    assert!(half(0x7c00).is_infinite() && half(0x7e00).is_nan());
}

#[test]
fn angle_quaternion_follows_the_euler_formula() {
    for a in [[0.0, 0.0, 0.0], [0.3, -1.2, 2.9], [-3.1, 0.7, -0.4], [6.0, -6.0, 12.5]] {
        let h = a.map(|x: f32| x as f64 * 0.5);
        let (sr, cr, sp, cp, sy, cy) = (h[0].sin(), h[0].cos(), h[1].sin(), h[1].cos(), h[2].sin(), h[2].cos());
        let want = [sr * cp * cy - cr * sp * sy, cr * sp * cy + sr * cp * sy, cr * cp * sy - sr * sp * cy, cr * cp * cy + sr * sp * sy];
        let got = angle_quaternion(a);
        assert!((0..4).all(|i| (got[i] as f64 - want[i]).abs() < 1e-6), "{a:?}: {got:?} want {want:?}");
    }
}

#[test]
fn clamp_cycle_wraps_loops_and_holds_the_rest() {
    assert_eq!(clamp_cycle(1.25, true), 0.25);
    assert_eq!(clamp_cycle(-0.25, true), 0.75);
    assert_eq!(clamp_cycle(1.5, false), f32::from_bits(0x3f7f_be77));
    assert_eq!(clamp_cycle(-0.1, false), 0.0);
    assert_eq!(clamp_cycle(0.5, false), 0.5);
}
