use bevy::mesh::{Indices, VertexAttributeValues};
use bevy::prelude::*;
use lurch_game::ownarms::model::Model;
use lurch_game::ownarms::moves::Moves;
use lurch_game::ownarms::{solve, Reach, MODEL, MOVES, SKIN};

fn points(m: &Mesh) -> Vec<Vec3> {
    m.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap().iter().map(|&p| p.into()).collect()
}

/// Six times the volume a mesh encloses: negative when its faces look inward.
fn volume(m: &Mesh) -> f32 {
    let p = points(m);
    let Some(Indices::U32(i)) = m.indices() else { panic!("indices") };
    i.chunks(3).map(|t| p[t[0] as usize].dot(p[t[1] as usize].cross(p[t[2] as usize]))).sum()
}

#[test]
fn the_arms_are_whole_skins_that_look_outward_and_follow_their_bones() {
    let model = Model::parse(MODEL).unwrap();
    for left in [false, true] {
        let m = model.arm(SKIN, left).unwrap();
        assert!(volume(&m) > 0.0, "left {left}");
        // Its only hole is at the shoulder, behind the eye.
        let p = points(&m);
        let Some(Indices::U32(i)) = m.indices() else { panic!("indices") };
        let mut edges = std::collections::HashMap::new();
        for t in i.chunks(3) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        assert!(edges.iter().all(|(e, n)| *n == 2 || p[e.0 as usize].z > -0.15));
        let Some(VertexAttributeValues::Float32x4(w)) = m.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT) else { panic!("weights") };
        assert!(w.iter().all(|w| (w.iter().sum::<f32>() - 1.0).abs() < 1e-4));
    }
    assert!(model.arm(&SKIN[..SKIN.len() - 2], false).is_err());
    for name in ["knife", "rifle", "shotgun"] {
        let item = model.items.iter().find(|i| i.name == name).expect(name);
        assert!(volume(&model.item(item)) > 0.0, "{name}");
        assert_eq!(item.support.is_some(), name != "knife", "{name}");
        assert_eq!(item.hold.map(|h| h.is_some()), [true, name != "knife"], "{name}");
    }
}

#[test]
fn a_hand_gets_where_a_move_puts_it_and_no_bone_stretches() {
    let model = Model::parse(MODEL).unwrap();
    let moves = Moves::parse(MOVES).unwrap();
    let rest = |n: &str| model.bones[model.bone(n).unwrap()].at;
    for name in moves.names() {
        for k in 0..=50 {
            for hand in moves.get(name).unwrap().at(k as f32 / 50.0).into_iter().flatten() {
                let r = Reach::of(hand);
                let bones = solve(&model, &r);
                let at = |bone: &str, joint: &str| bones[model.bone(bone).unwrap()].transform_point3(rest(joint));
                assert!(at("hand", "hand").distance(r.at) < 1e-3, "{name} {k}");
                assert!(at("fore", "hand").distance(r.at) < 2e-3, "{name} {k}: the forearm ends away from the wrist");
                assert!(at("upper", "fore").distance(at("fore", "fore")) < 2e-3, "{name} {k}: the elbow comes apart");
            }
        }
    }
}

#[test]
fn a_move_that_goes_round_joins_up_and_none_jumps() {
    let moves = Moves::parse(MOVES).unwrap();
    for name in moves.names() {
        let c = moves.get(name).unwrap();
        for (a, b) in (0..500).map(|k| (c.at(k as f32 / 500.0), c.at((k + 1) as f32 / 500.0))) {
            for (a, b) in a.iter().zip(&b) {
                let (Some(a), Some(b)) = (a, b) else { continue };
                assert!(a.iter().zip(b).take(3).all(|(a, b)| (a - b).abs() < 1.2), "{name}");
            }
        }
        if name != "mantle" && matches!(c.pace, lurch_game::ownarms::moves::Pace::Loop(_) | lurch_game::ownarms::moves::Pace::Stride(_)) {
            assert_eq!(c.at(0.0), c.at(1.0), "{name}");
        }
    }
}

/// What goes on most of the time stays under the crosshair.
#[test]
fn the_hands_leave_the_middle_of_the_view_clear() {
    let moves = Moves::parse(MOVES).unwrap();
    for name in ["idle", "run", "sprint", "crouch", "slide", "air", "gunidle", "gunrun", "gunsprint", "gunslide", "gunair"] {
        for k in 0..40 {
            for h in moves.get(name).unwrap().at(k as f32 / 40.0).into_iter().flatten() {
                assert!(h[1] < -0.36 * h[2], "{name}: {h:?}");
            }
        }
    }
}

#[test]
fn a_broken_file_is_refused_with_its_line() {
    assert!(Model::parse("paint a 1 1 1\nbone b - 0 0 x").err().unwrap().contains("line 2"));
    assert!(Moves::parse("clip idle loop 1 0.1 0.1\nright 0 1 2").err().unwrap().contains("line 2"));
    assert!(Moves::parse("").is_err());
}
