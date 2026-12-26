//! The pilot class as the oracle plays it: player settings and ConVars, a player as it
//! spawns, and the loop that runs it one command at a time. Every recording agrees on these,
//! except `land_slowdown_height_min` in the four earliest walking takes, which never land.

use super::setup::{setup_move, UserCmd};
use super::*;

pub const SV_OPTIMIZEDMOVEMENT: bool = true;

/// Every surface stood on in the recordings (indices 20, 22, 87) gives the cap, 1.0, so one
/// default stands in for the game's surface property table until that is extracted.
pub const SURFACE_FRICTION: f32 = 0.8;

pub fn settings() -> Settings {
    Settings {
        stances: [
            Stance {
                hull_min: [-16.0, -16.0, 0.0],
                hull_max: [16.0, 16.0, 72.0],
                view_offset: [0.0, 0.0, 60.0],
                low_speed: 120.0,
                speed: 173.5,
                sprint_speed: 260.0,
                acceleration: 450.0,
                deceleration: 1250.0,
                low_acceleration: 2500.0,
                sprint_acceleration: 100.0,
                sprint_deceleration: 1250.0,
                footstep_interval: 400,
                footstep_interval_sprint: 275,
                footstep_min_speed: 30.0,
            },
            Stance {
                hull_min: [-16.0, -16.0, 0.0],
                hull_max: [16.0, 16.0, 47.0],
                view_offset: [0.0, 0.0, 32.0],
                low_speed: -1.0,
                speed: 80.0,
                sprint_speed: 0.0,
                acceleration: 2500.0,
                deceleration: -1.0,
                low_acceleration: -1.0,
                sprint_acceleration: -1.0,
                sprint_deceleration: -1.0,
                footstep_interval: 450,
                footstep_interval_sprint: 475,
                footstep_min_speed: 20.0,
            },
            Stance {
                hull_min: [-16.0, -16.0, 0.0],
                hull_max: [16.0, 16.0, 72.0],
                view_offset: [0.0, 0.0, 14.0],
                low_speed: -1.0,
                speed: 120.0,
                sprint_speed: 0.0,
                acceleration: 2500.0,
                deceleration: -1.0,
                low_acceleration: -1.0,
                sprint_acceleration: -1.0,
                sprint_deceleration: -1.0,
                footstep_interval: 400,
                footstep_interval_sprint: 475,
                footstep_min_speed: 10.0,
            },
        ],
        speed_scale_side: 1.0,
        speed_scale_back: 1.0,
        gravity_scale: 1.0,
        air_drag: 0.0,
        air_drag_constant: 0.0,
        air_strafe_disabled: false,
        boost_enabled: false,
        land_slowdown_duration: 1.0,
        land_slowdown_frac: 0.0,
        land_slowdown_time_power: 2.0,
        land_slowdown_height_min: 300.0,
        land_slowdown_height_max: 800.0,
        land_slowdown_no_sprint_frac: 0.7,
        sprint: true,
        jump_enabled: true,
        crouch: true,
        slide: true,
        slide_while_in_air: false,
        slide_auto_stand: false,
        slide_max_angle_dot: 0.6,
        slide_required_start_speed: 200.0,
        slide_required_start_speed_air: 90.0,
        slide_boost_enabled: true,
        slide_boost_cooldown: 2.0,
        slide_speed_boost: 150.0,
        slide_speed_boost_cap: 400.0,
        slide_max_stop_speed: 350.0,
        slide_stop_speed: 125.0,
        slide_accel: 50.0,
        slide_decel: 100.0,
        slide_want_to_stop_decel: 400.0,
        slide_velocity_decay: 0.7,
        slide_step_velocity_reduction: 10.0,
        jump_height: 56.0,
        slide_jump_height: 50.0,
        slide_max_jump_speed: 350.0,
        can_jump_crouched: false,
        anti_multi_jump_time_min: 0.15,
        anti_multi_jump_time_max: 0.75,
        anti_multi_jump_height_frac: 0.3,
        jump_grace_period: 0.2,
        skip_replenish: true,
        lurch: jump::Lurch {
            period_min: 0.2,
            period_max: 0.5,
            strength: 0.7,
            max: 0.7,
        },
        skip: jump::Skip {
            time: 1.0,
            height_speed: 450.0,
            height_fraction: 1.0,
            speed_retain: -1.0,
            speed_reduce: 100.0,
        },
        wallrun: false,
        climb: climb::Climb {
            enabled: true,
            height: 100.0,
            final_jump_up_height: 28.0,
            speed_start: 200.0,
            speed_end: 50.0,
            accel: 500.0,
            decel: 300.0,
            horz_speed: 100.0,
            horz_accel: 100.0,
            horz_decel: 500.0,
            vertical_gain_cutoff: 175.0,
            allowed_wall_distance: 17.0,
            ceiling_limit: 0.5,
            gravity_ramp_up_time: 1.0,
            duck_causes_fall_off: true,
            same_wall_allowed: true,
            same_wall_height: 0.0,
            no_gravity_ramp: false,
            mantle_angle_scale: 1.0,
            jump_outward_speed: 188.0,
            wall_max_speed_vertical: 112.0,
            wall_accel_vertical: 450.0,
            wall_decel_vertical: 300.0,
            wall_max_speed_horizontal: 225.0,
            wall_max_speed_horizontal_back: 50.0,
            wall_accel_horizontal: 200.0,
            wall_decel_horizontal: 500.0,
            retry_interval: 0.07,
            same_wall_dot: 0.9,
            same_wall_dist: 100.0,
            same_wall_slope: 0.0,
            min_angle_air: 180.0,
            rotate_max_rate: 3.0,
            upward_auto_push: 0.65,
            slip_start_time: 1.5,
            slip_duration: 1.0,
            no_input_slip_frac: 0.7,
            strength_loss_start: 1000.0,
            strength_loss_end: 1000.0,
            fall_away_speed: 70.0,
            push_away_fall_off_time: 0.05,
            avoid_wall_top_decel: 3000.0,
            vertical_gain_reduction: 128.0,
            angle_change_min_cos: 0.8,
            mantle_max_angle_push: 50.0,
            mantle_max_angle_view: 50.0,
            mantle_wallrun_max_angle_view: 45.0,
        },
        mantle: mantle::Mantle {
            enabled: true,
            height: 80.0,
            duration: [0.7, 0.6, 0.5, 0.35],
            jump_up_speed: 240.0,
            jump_outward_speed: 188.0,
            ..crate::oracle::MANTLE_CONVARS
        },
        zipline: zipline::Tuning {
            mount_time: 0.5,
            use_cooldown: 0.4,
            speed: 600.0,
            acceleration: 400.0,
            jump_off_speed: 400.0,
            jump_off_damp: 1.0,
            view_offset: [-16.0, -6.0, 0.0],
            roll_strength: 0.7,
            roll_max: 25.0,
            roll_view_angle_min: 30.0,
            roll_view_angle_max: 50.0,
            context_action_can_use: true,
        },
        sv_gravity: 750.0,
        sv_maxvelocity: 34000.0,
        extra_air_accel: 2.0,
        view: view::ViewTuning {
            sprint_tilt_accel: 35.0,
            sprint_tilt_max_vel: 2.0,
            sprint_tilt_turn_range: 120.0,
            punch_spring: view::Spring { constant: [65.0; 3], damping: [9.0; 3] },
            slide_tilt_side: 15.0,
            slide_tilt_player_speed: 400.0,
            slide_tilt_increase: 5.0,
            slide_tilt_decrease: 2.5,
        },
        viewkick_fall_dist_min: 10.0,
        viewkick_fall_dist_max: 70.0,
        viewkick_fall_dist_max_scale: 12.0,
        sprint_tilt_max_roll: 2.0,
        slide_fov_scale: 1.1,
        slide_fov_lerp_in: 0.25,
        slide_fov_lerp_out: 0.25,
        sprint_start_fast_duration: 0.2,
        sprint_start_duration: 0.8,
        sprint_start_delay: 0.2,
        sprint_end_duration: 0.15,
        sprint_view_offset: -6.0,
        fov: 70.0,
        pitch_offset_scale: 9.2,
        wall_start_kick: view::Kick { base: [-1.5, 0.0, 5.0], random: [0.5, 0.5, 0.5] },
        impact_speed: 380.0,
        hard_fall_dist: 20.0,
        land_dist_low: 3.0,
        land_dist_medium: 11.0,
        land_dist_high: 33.0,
    }
}

/// A player standing at `origin` on world-up ground, as a pilot spawns.
pub fn spawn(origin: V3) -> Player {
    let s = settings();
    let (stand, duck) = (&s.stances[0], &s.stances[1]);
    Player {
        flags: 0x41,
        ground: Some(1),
        movetype: 2,
        up: [0.0, 0.0, 1.0],
        stance_gate: 100,
        collision_group: 11,
        mask: 0x201_400b,
        hull_min: stand.hull_min,
        hull_max: stand.hull_max,
        view_offset: stand.view_offset,
        hull_duck_min: duck.hull_min,
        hull_duck_max: duck.hull_max,
        step_height: 22.0,
        can_step: true,
        speed_scale: 1.15,
        accel_scale: 1.0,
        surface_friction: 1.0,
        friction_scale: 1.0,
        lagged: 1.0,
        gravity: 1.0,
        stamina: 100.0,
        sprint_started_fresh: true,
        air_speed: 60.0,
        air_acceleration: 500.0,
        ramp_end: -100.0,
        left_ground_up: [0.0, 0.0, 1.0],
        ground_normal: [0.0, 0.0, 1.0],
        ground_plane: [0.0, 0.0, 1.0],
        abs_origin: origin,
        floor_height: origin[2],
        prev_up: [0.0, 0.0, 1.0],
        same_wall: true,
        wall_decel_scale: 1.0,
        precise_view: true,
        zipline_allowed: true,
        fov_from: 1.0,
        fov_to: 1.0,
        lunge_abort: -1.0,
        lunge_duration: 0.5,
        lunge_max_time: -1.0,
        ..Default::default()
    }
}

/// How far off the floor the engine's traces leave a hull (`DIST_EPSILON`).
pub const DIST_EPSILON: f32 = 0.03125;

/// A pilot standing at `origin`, with the hulls `s` gives its stances.
pub fn standing(s: &Settings, origin: V3, yaw: f32, oldbuttons: u32) -> Pilot {
    let mut p = Pilot::new([origin[0], origin[1], origin[2] + DIST_EPSILON]).with_oldbuttons(oldbuttons);
    p.player.view_angles = [0.0, yaw, 0.0];
    let (stand, duck) = (&s.stances[0], &s.stances[1]);
    (p.player.hull_min, p.player.hull_max, p.player.hull_duck_min, p.player.hull_duck_max) = (stand.hull_min, stand.hull_max, duck.hull_min, duck.hull_max);
    p
}

/// A pilot driven by commands, one movement call each, as RunCommand drives the player.
#[derive(Clone, Debug)]
pub struct Pilot {
    pub player: Player,
    pub origin: V3,
    pub velocity: V3,
    oldbuttons: u32,
    /// The zipline ridden after the last command, for the camera.
    pub rope: Option<zipline::RopeView>,
    /// What the last command asked the client to play.
    pub cues: Vec<Cue>,
}

impl Pilot {
    /// The spawned player's event times are all zero, so a clock starting at zero would
    /// read the first seconds as just after a jump, a landing and a slide: start it later.
    pub fn new(origin: V3) -> Self {
        Pilot { player: spawn(origin), origin, velocity: [0.0; 3], oldbuttons: 0, rope: None, cues: Vec::new() }
    }

    pub fn oldbuttons(&self) -> u32 {
        self.oldbuttons
    }

    /// Carries held buttons over to a new pilot, so keys held through a respawn make no edge.
    pub fn with_oldbuttons(mut self, oldbuttons: u32) -> Self {
        self.oldbuttons = oldbuttons;
        self
    }

    /// The camera at game time `now`, for the player's `cl_fovScale` option.
    pub fn eye(&self, s: &Settings, cl_fov_scale: f32, now: f32) -> Eye {
        let p = &self.player;
        Eye {
            origin: p.eye_position(s, self.origin, p.view_angles, now),
            angles: p.camera_angles(s, p.view_angles),
            fov: p.view_fov(s, cl_fov_scale, now),
        }
    }

    /// Runs `cmd` at game time `curtime`, with collision answered by `world`.
    pub fn step(&mut self, s: &Settings, cmd: &UserCmd, curtime: f32, world: &mut dyn Tracer) {
        self.step_with(s, cmd, curtime, world, &mantle::RECOVERED);
    }

    /// The same with a traversal's animation placed by `root`.
    pub fn step_with(&mut self, s: &Settings, cmd: &UserCmd, curtime: f32, world: &mut dyn Tracer, root: &dyn mantle::RootMotion) {
        let mut mv = setup_move(s, cmd, self.oldbuttons, self.origin, self.velocity);
        let p = &mut self.player;
        p.prev_velocity = self.velocity;
        p.abs_origin = self.origin;
        p.view_angles = mv.angles;
        let g = Globals { curtime, frametime: cmd.frametime * p.lagged };
        let surface = |_: u32| SURFACE_FRICTION;
        let mut m = Move { p, mv: &mut mv, s, g, tr: world, surface: &surface, scratch: Scratch::default(), stance_index: None, root, cues: Vec::new() };
        m.player_use();
        m.pre_think();
        m.process_movement(SV_OPTIMIZEDMOVEMENT);
        self.cues = m.cues;
        self.origin = mv.origin;
        self.velocity = mv.velocity;
        self.oldbuttons = mv.buttons;
        self.rope = zipline::RopeView::of(world.ziplines(), self.player.zipline);
        self.player.zipline_sway(s, self.origin, curtime, cmd.frametime, self.rope.map(|r| r.kind));
    }

    /// A punch pressed in a command starts after its move, in the weapon's turn: the script's
    /// `AttackerCanStartMelee` as far as ours goes (alive, no attack on), then
    /// PlayerMelee_StartAttack.
    pub fn melee(&mut self, curtime: f32) -> bool {
        let p = &mut self.player;
        if p.dead || p.melee_state != 0 {
            return false;
        }
        p.start_melee(super::melee::HUMAN_KICK_ATTACK, curtime);
        true
    }

    /// `CodeCallback_OnMeleeStartActivity` (`sh_melee.gnut`) for a punch just started: the first
    /// entity the lunge's cone trace finds becomes the lunge's target. The script's `move_slow`
    /// check and the pitch lock on the ground are not modelled.
    pub fn melee_start_activity(&mut self, s: &Settings, curtime: f32, world: &mut dyn Tracer) -> bool {
        let p = &mut self.player;
        if !p.melee_active {
            return false;
        }
        let eye = p.eye_position(s, self.origin, p.view_angles, curtime);
        match super::melee::lunge_cone_trace(world, eye, p.view_angles) {
            Some(target) => p.lunge_set_target(&target, self.origin, curtime),
            None => false,
        }
    }

    /// `CodeCallback_OnMeleeAttackAnimEvent` (`sh_melee.gnut`), the punch's blow: what
    /// `PlayerMelee_AttackTrace` hits within `range` takes it, and the player is knocked back
    /// from it at half of `MELEE_KNOCKBACK_SCALE`, level, unless the blow is at the feet or the
    /// player already moves away; the attack and the lunge end. Nothing
    /// happens without an attack on or with nothing in reach.
    pub fn melee_blow(&mut self, s: &Settings, curtime: f32, range: f32, world: &mut dyn Tracer) -> Option<super::melee::Blow> {
        const MELEE_KNOCKBACK_SCALE: f32 = 350.0;
        const GROUND_OFFSET: f32 = 10.0;
        let p = &mut self.player;
        if !p.melee_active || p.melee_hit {
            return None;
        }
        let eye = p.eye_position(s, self.origin, p.view_angles, curtime);
        let lunge = p.lunge_target.and_then(|id| world.body(id));
        let blow = super::melee::attack_trace(world, eye, p.view_angles, range, lunge)?;
        p.melee_hit = true;
        let look = math::angle_vectors(p.view_angles).0;
        let mut push = math::scale(look, MELEE_KNOCKBACK_SCALE);
        if let Some(b) = blow.entity.and_then(|id| world.body(id)) {
            let (lo, hi) = (p.hull_min, p.hull_max);
            let ours = [self.origin[0] + (lo[0] + hi[0]) * 0.5, self.origin[1] + (lo[1] + hi[1]) * 0.5, self.origin[2] + (lo[2] + hi[2]) * 0.5];
            if math::dot(look, math::sub(super::melee::body_center(&b), ours)) < 0.0 {
                push = math::scale(push, -1.0);
            }
        }
        p.end_melee();
        p.lunge_clear();
        let mut back = math::scale(push, -1.0);
        let at_ground = blow.at[2] - GROUND_OFFSET <= self.origin[2];
        back[2] = 0.0;
        back = math::scale(back, 0.5);
        if 0.0 < math::dot(back, back)
            && !at_ground
            && math::dot(squirrel_normalize(back), squirrel_normalize(self.velocity)) <= 0.0
            && let Some(v) = p.knock_back(back, 0.25)
        {
            self.velocity = v;
        }
        Some(blow)
    }

    /// Where the use prompt points, asked with the view as it stands: the point on the
    /// zipline the use search finds, as the client's prompt runs that search each frame
    /// (`0x681aa0`, docs/ui-elements.md). None when it finds no zipline.
    pub fn use_point(&self, s: &Settings, curtime: f32, world: &mut dyn Tracer) -> Option<V3> {
        let mut mv = MoveData { origin: self.origin, velocity: self.velocity, ..Default::default() };
        let mut player = self.player.clone();
        let p = &mut player;
        p.abs_origin = self.origin;
        let surface = |_: u32| SURFACE_FRICTION;
        let g = Globals { curtime, frametime: 0.0 };
        let mut m = Move { p, mv: &mut mv, s, g, tr: world, surface: &surface, scratch: Scratch::default(), stance_index: None, root: &mantle::RECOVERED, cues: Vec::new() };
        m.use_target().map(|(_, point)| point)
    }

    /// The view setup's once-a-frame update at game time `curtime`, after the frame's
    /// commands: the player's own (slide tilt, FOV ease) and the lean a zipline asks for.
    pub fn view_frame(&mut self, s: &Settings, curtime: f32, frametime: f32) {
        self.player.view_frame(s, self.velocity, curtime, frametime);
        let p = &self.player;
        let eye = || p.eye_position(s, self.origin, p.view_angles, curtime);
        let target = match self.rope {
            Some(r) if r.kind != zipline::VERTICAL && r.kind != zipline::VINE => p.zipline_roll_target(s, eye(), p.punched(p.view_angles), r.ends[0], r.ends[1]),
            _ => 0.0,
        };
        self.player.zipline_roll_frame(target, frametime);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub origin: V3,
    pub angles: V3,
    pub fov: f32,
}

/// Our offline clock: an f64 sum of frametimes read as f32, as tests/testmap.rs drives, not
/// the game's tick-and-remainder rule (docs/oracle.md, Client input). It starts late because a
/// spawned player's event times are zero; the longest window measured from them is
/// `slide_boost_cooldown` (2 s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock(f64);

impl Clock {
    pub const START: f64 = 100.0;

    pub fn now(&self) -> f32 {
        self.0 as f32
    }

    pub fn advance(&mut self, frametime: f32) {
        self.0 += frametime as f64;
    }

    pub fn secs(&self) -> f64 {
        self.0
    }

    pub fn from_secs(secs: f64) -> Self {
        Clock(secs)
    }
}

impl Default for Clock {
    fn default() -> Self {
        Clock(Self::START)
    }
}

/// Squirrel's `Normalize`: a zero vector stays zero.
fn squirrel_normalize(v: V3) -> V3 {
    let l = math::len(v);
    if l == 0.0 { v } else { math::scale(v, 1.0 / l) }
}
