//! The player fields the simulation models, to diff, carry and adopt.

use super::*;

/// Every modelled player field but `ground`, in one list for diffing, carrying and adopting.
macro_rules! modelled_fields {
    ($m:ident) => {
        $m!(flags);
        $m!(movetype);
        $m!(up);
        $m!(surface_friction);
        $m!(sprinting);
        $m!(sprint_intent);
        $m!(sprint_until);
        $m!(sprint_started_fresh);
        $m!(traversal_state);
        $m!(duck_timer);
        $m!(ducked_in_air);
        $m!(jump_suppressed);
        $m!(duck_held);
        $m!(duck_state);
        $m!(left_ground_time);
        $m!(left_ground_up);
        $m!(jumped_since_ground);
        $m!(jumped_recently);
        $m!(last_jump_time);
        $m!(slide_boost_pending);
        $m!(slide_start);
        $m!(slide_boost);
        $m!(stamina);
        $m!(sliding);
        $m!(push);
        $m!(last_plane);
        $m!(last_ground_time);
        $m!(land_time);
        $m!(land_height);
        $m!(ground_normal);
        $m!(ground_plane);
        $m!(ledge_origin);
        $m!(step_height);
        $m!(prev_velocity);
        $m!(floor_height);
        $m!(prev_up);
        $m!(wall_start);
        $m!(wall_count);
        $m!(same_wall);
        $m!(push_away_since);
        $m!(wall_time);
        $m!(wall_leave_time);
        $m!(retry_time);
        $m!(retry_origin);
        $m!(retry_normal);
        $m!(repel_normal);
        $m!(repel_time);
        $m!(repel_count);
        $m!(hanging);
        $m!(climb_arms);
        $m!(first_person_anim);
        $m!(view_entity);
        $m!(view_entity_lerp_in);
        $m!(view_entity_lerp_out);
        $m!(view_entity_flag);
        $m!(view_entity_blend);
        $m!(dodge_lock);
        $m!(dodged);
        $m!(sprint_tilt);
        $m!(sprint_tilt_vel);
        $m!(sprint_tilt_yaw);
        $m!(punch_angle);
        $m!(punch_vel);
        $m!(weapon_punch_angle);
        $m!(weapon_punch_vel);
        $m!(fall_velocity);
        $m!(slide_tilt);
        $m!(fov_start);
        $m!(fov_duration);
        $m!(fov_from);
        $m!(fov_to);
        $m!(sprint_start_time);
        $m!(sprint_start_frac);
        $m!(sprint_end_time);
        $m!(sprint_end_frac);
        $m!(sprint_intent_time);
        $m!(view_offset);
        $m!(step_smoothing);
        $m!(traversal_kind);
        $m!(traversal_type);
        $m!(traversal_begin);
        $m!(traversal_mid);
        $m!(traversal_end);
        $m!(traversal_mid_frac);
        $m!(traversal_forward);
        $m!(traversal_ref);
        $m!(traversal_progress);
        $m!(traversal_start_time);
        $m!(traversal_release_time);
        $m!(traversal_blend_time);
        $m!(traversal_blend_offset);
        $m!(traversal_jump_time);
        $m!(traversal_hang);
        $m!(traversal_backoff);
        $m!(traversal_push);
        $m!(traversal_rest);
        $m!(traversal_gun);
        $m!(traversal_cycle);
        $m!(context_action);
        $m!(zipline);
        $m!(last_zipline);
        $m!(zipline_detach_time);
        $m!(zipline_state);
        $m!(zipline_mount_time);
        $m!(zipline_mount_alpha);
        $m!(zipline_start_time);
        $m!(zipline_end_time);
        $m!(zipline_from);
        $m!(zipline_from_velocity);
        $m!(zipline_target);
        $m!(zipline_use_point);
        $m!(zipline_param);
        $m!(zipline_reverse);
        $m!(step_time);
        $m!(step_side);
        $m!(land_speed);
        $m!(heavy_land_speed);
        $m!(melee_push);
        $m!(lunge_start_offset);
        $m!(lunge_end_offset);
        $m!(lunge_start);
        $m!(lunge_abort);
        $m!(lunge_flying);
        $m!(lunge_duration);
        $m!(lunge_max_time);
        $m!(lunge_max_end_speed);
    };
}

fn unsign_zeros(s: String) -> String {
    let s = s.replace("-0.0,", "0.0,").replace("-0.0]", "0.0]");
    if s == "-0.0" { "0.0".to_string() } else { s }
}

/// Every modelled player field that differs between the simulation and the oracle's result.
pub fn diff_player(ours: &Player, theirs: &Player) -> Vec<String> {
    diff_player_as(ours, theirs, |s| s)
}

/// The same, blind to the sign of zero: what changes between calls when the game restores
/// networked state.
pub fn diff_player_values(ours: &Player, theirs: &Player) -> Vec<String> {
    diff_player_as(ours, theirs, unsign_zeros)
}

fn diff_player_as(ours: &Player, theirs: &Player, norm: fn(String) -> String) -> Vec<String> {
    let mut out = Vec::new();
    macro_rules! field {
        ($f:ident) => {
            let (a, b) = (norm(format!("{:?}", ours.$f)), norm(format!("{:?}", theirs.$f)));
            if a != b {
                out.push(format!("{} {} want {}", stringify!($f), a, b));
            }
        };
    }
    modelled_fields!(field);
    macro_rules! present {
        ($f:ident) => {
            if ours.$f.is_some() != theirs.$f.is_some() {
                out.push(format!("{} {} want {}", stringify!($f), ours.$f.is_some(), theirs.$f.is_some()));
            }
        };
    }
    present!(ground);
    present!(surface);
    present!(step_probe);
    present!(land_probe);
    present!(lunge_target);
    out
}

pub fn diff_move(ours: &MoveData, theirs: &MoveData) -> Vec<String> {
    let mut out = Vec::new();
    macro_rules! field {
        ($f:ident) => {
            let (a, b) = (format!("{:?}", ours.$f), format!("{:?}", theirs.$f));
            if a != b {
                out.push(format!("mv.{} {} want {}", stringify!($f), a, b));
            }
        };
    }
    field!(origin);
    field!(velocity);
    field!(oldbuttons);
    field!(maxspeed);
    out
}

/// `base` with every modelled field taken from `state`: the simulation's own state carried
/// into a call whose other inputs come from the oracle.
pub fn with_state(mut base: Player, state: &Player) -> Player {
    macro_rules! take {
        ($f:ident) => {
            base.$f = state.$f;
        };
    }
    modelled_fields!(take);
    base.ground = state.ground;
    base.surface = state.surface;
    base.step_probe = state.step_probe;
    base.land_probe = state.land_probe;
    base.lunge_target = state.lunge_target;
    base
}

/// Takes the named fields from `theirs`: what the game changed between calls.
pub fn adopt(ours: &mut Player, theirs: &Player, names: &[&str]) {
    macro_rules! one {
        ($f:ident) => {
            if names.contains(&stringify!($f)) {
                ours.$f = theirs.$f;
            }
        };
    }
    modelled_fields!(one);
}
