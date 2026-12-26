//! A traversal once started: its calls along the path, and how it lets go.

use super::*;

impl Move<'_> {
    /// 0x8139e0: one call of a traversal. `first` is the call that started it.
    pub fn traversal_move(&mut self, first: bool) {
        let frame = WORLD_FRAME;
        if self.p.ground.is_none() {
            let o = self.mv.origin;
            if self.p.movetype == MOVETYPE_TRAVERSE {
                self.p.movetype = MOVETYPE_WALK;
            }
            self.p.flags &= !1;
            self.end_traversal(&frame);
            self.p.traversal_release_time = self.g.curtime;
            self.mv.origin = o;
            return;
        }
        let m = self.s.mantle.clone();
        let now = self.g.curtime;
        let ft = self.g.frametime;
        let h = m.height;
        let kind = self.p.traversal_kind;
        let ty = self.p.traversal_type;
        let mut base = ty;
        let mut rest = 0.0f32;
        if kind == 0 {
            base = if (ty - 7) as u32 > 3 { ty } else { ty - 4 };
            rest = if (ty - 3) & !4 == 0 { m.rest_frac_below } else { m.rest_frac };
        }
        let progress = self.p.traversal_progress;
        self.p.traversal_release_time = 0.0;
        self.mv.velocity = ZERO;
        let mid_frac = self.p.traversal_mid_frac;
        let f = frame.dir(self.p.traversal_forward);
        let w = self.mv.view_wish;
        let push_in = (w[1] * f[1] + f[0] * w[0]) + w[2] * f[2];
        let pushing = push_in > 0.1;
        let pulling = -0.3 > push_in;
        let jump = self.mv.pressed & IN_JUMP != 0;
        let duck_held = self.mv.buttons & (IN_DUCK | IN_TOGGLE_DUCK) != 0;
        if pushing {
            self.p.traversal_push = true;
        } else if pulling {
            self.p.traversal_push = false;
        }
        let eye_z = self.p.view_offset[2];
        let mut fwd;
        let mut back;
        let rate;
        if kind == 0 {
            if jump && !self.p.traversal_backoff && (!pushing || !(progress < mid_frac)) && self.p.traversal_jump_time == 0.0 {
                self.p.traversal_jump_time = now;
            }
            let idle = self.p.traversal_jump_time == 0.0;
            fwd = idle && pushing;
            back = idle && pulling;
            if progress > rest && !fwd && !back && !jump {
                fwd = if progress > mid_frac { true } else { self.p.traversal_push };
            }
            if self.p.traversal_backoff {
                back = true;
                fwd = false;
            }
            let (zref, i) = match base {
                4 => (m.height_below - eye_z, 1),
                5 => (m.height_level - eye_z, 2),
                6 => (m.height_above - eye_z, 3),
                _ => (-h, 0),
            };
            rate = (1.0 - ((zref + h) / h) * mid_frac) / m.duration[i];
        } else {
            fwd = true;
            back = pulling;
            rate = 0.0;
        }
        let mut target;
        let mut newp = progress;
        if self.p.traversal_jump_time == 0.0 {
            let floor = self.p.traversal_rest;
            target = if kind != 0 {
                1.0
            } else if fwd {
                if floor > 1.0 { floor } else { 1.0 }
            } else if back || !self.p.traversal_hang || !(((frame.0[2][2] as f64).abs() as f32) > 0.99) {
                if floor > 0.0 { floor } else { 0.0 }
            } else if floor > rest {
                floor
            } else {
                rest
            };
            if target > progress {
                let x = rate * ft + progress;
                newp = if target < x { target } else { x };
            } else if progress > target {
                let x = progress - rate * ft;
                newp = if target > x { target } else { x };
            }
            if kind == 0 && newp == target && target == rest {
                rest = m.rest_frac;
                target = rest;
                newp = rest;
            }
        } else {
            target = progress;
        }
        self.p.traversal_gun = if kind == 0 {
            let frac = ((m.gun_enable_height - eye_z) + h) / (h + self.mv.hull_half_width);
            (!(target >= frac) || !(newp >= frac)) as i32
        } else {
            0
        };
        let mut changed = first;
        let mut new_type = base;
        if first && kind == 0 {
            let o = self.mv.origin;
            let vo = self.p.view_offset;
            let r = frame.point(self.p.traversal_ref);
            let dx = (vo[0] + o[0]) - r[0];
            let dy = (vo[1] + o[1]) - r[1];
            let dz = (vo[2] + o[2]) - r[2];
            let behind = (dy * f[1] + dx * f[0]) + dz * f[2];
            new_type = if m.height_below > dz && behind > -self.mv.hull_half_width - 4.0 {
                3
            } else if m.height_level > dz {
                4
            } else if m.height_above <= dz {
                6
            } else {
                5
            };
        }
        if kind == 0 {
            if target == rest && 0.001 > ((newp - m.rest_frac) as f64).abs() as f32 {
                new_type = REST;
            } else if self.p.traversal_hang && ((!fwd && newp > rest) || new_type == REST) {
                new_type = 4;
            }
            if self.p.traversal_state == 2 && (new_type - REST) as u32 > 1 {
                new_type += 4;
            }
            if self.p.traversal_jump_time > now {
                new_type = JUMP_OFF;
            }
        }
        if first || new_type != self.p.traversal_type {
            changed = true;
            self.p.traversal_type = new_type;
        }
        let p0 = if kind == 0 {
            let zref = match self.p.traversal_type {
                4 => m.height_below - eye_z,
                5 => m.height_level - eye_z,
                6 => m.height_above - eye_z,
                _ => -h,
            };
            ((zref + h) / h) * mid_frac
        } else {
            0.0
        };
        let aim = (newp - p0) / (1.0 - p0);
        let aim = if aim > 0.0 { aim } else { 0.0 };
        let aim = if aim < 1.0 { aim } else { 1.0 };
        let catch = 1.0 / (1.0 - p0);
        if changed && !first {
            self.p.traversal_cycle = aim;
        }
        let step = rate * ft * 1.5 * catch;
        let c = self.p.traversal_cycle;
        if aim > c {
            let x = step + c;
            self.p.traversal_cycle = if x > aim { aim } else { x };
        } else {
            let x = c - step;
            self.p.traversal_cycle = if aim > x { aim } else { x };
        }
        let c = self.p.traversal_cycle;
        let c = if c > 0.0 { c } else { 0.0 };
        self.p.traversal_cycle = if c < 1.0 { c } else { 1.0 };

        if newp == 1.0 {
            self.p.traversal_progress = 1.0;
            self.end_traversal(&frame);
            self.mv.origin = frame.point(self.p.traversal_end);
            if self.p.ground.is_none() {
                self.p.movetype = MOVETYPE_WALK;
            }
            if pushing {
                let speed = self.exit_speed();
                let w = self.mv.flat_wish;
                self.mv.velocity = [speed * w[0], speed * w[1], speed * w[2]];
            }
            return;
        }

        let r = frame.point(self.p.traversal_ref);
        let placed = if (self.p.traversal_type - REST) as u32 > 1 {
            self.root.place(self.p.traversal_type, self.p.traversal_cycle, r, f)
        } else {
            None
        };
        match placed {
            Some(a) => {
                if changed {
                    let o = self.mv.origin;
                    let mut off = [o[0] - a[0], o[1] - a[1], o[2] - a[2]];
                    let d = (f[1] * off[1] + f[0] * off[0]) + f[2] * off[2];
                    if 0.0 < d {
                        off = [off[0] - f[0] * d, off[1] - f[1] * d, off[2] - f[2] * d];
                    }
                    self.p.traversal_blend_offset = off;
                    self.p.traversal_blend_time = now;
                }
                let k = (now - self.p.traversal_blend_time) / BLEND_OUT;
                let k = if 0.0 >= k { 0.0 } else { k };
                let k = if 1.0 <= k { 1.0 } else { k };
                let left = 1.0 - k;
                let off = self.p.traversal_blend_offset;
                self.mv.origin = [left * off[0] + a[0], left * off[1] + a[1], left * off[2] + a[2]];
            }
            None => self.mv.origin = traversal_pos(self.p, &frame),
        }

        if kind == 0 {
            let jt = self.p.traversal_jump_time;
            if jt != 0.0 && (jt + m.jumpoff_duration <= now || m.jumpoff_anim_maxfrac < newp) {
                self.end_traversal(&frame);
                self.p.traversal_release_time = now;
                self.p.jumped_since_ground = true;
                if newp < mid_frac {
                    let out = -m.jump_outward_speed;
                    let u = self.mv.jump_dir;
                    let lift = m.jump_up_speed - ((u[0] * f[0] * out + u[1] * f[1] * out) + u[2] * f[2] * out);
                    self.mv.velocity = [lift * u[0] + f[0] * out, lift * u[1] + f[1] * out, lift * u[2] + f[2] * out];
                    return;
                }
                let speed = self.exit_speed();
                let g = self.mv.ground_wish;
                self.mv.velocity = [speed * g[0], speed * g[1], speed * g[2]];
                self.check_jump();
                return;
            }
            let cycle = self.p.traversal_cycle;
            let let_go = (back && (mid_frac <= newp || m.backoff_anim_maxfrac <= newp))
                || ((newp <= self.p.traversal_rest || (target == 0.0 && cycle <= 0.0)) && (!pushing || self.p.traversal_backoff));
            if let_go {
                self.release_traversal(&frame);
                return;
            }
            if back || (self.p.traversal_type == REST && duck_held) {
                if base == REST {
                    self.p.traversal_backoff = true;
                } else if !self.p.traversal_backoff {
                    self.release_traversal(&frame);
                    return;
                }
            }
        }
        self.p.traversal_progress = newp;
    }

    fn release_traversal(&mut self, frame: &Frame) {
        self.end_traversal(frame);
        self.p.traversal_release_time = self.g.curtime;
    }

    /// Run or sprint speed for this stance, as a traversal leaves at.
    fn exit_speed(&self) -> f32 {
        let st = self.stance();
        self.p.speed_scale * if self.p.sprint_intent { st.sprint_speed } else { st.speed }
    }

    /// 0x815210: back on the procedural path at the stored progress, walking.
    fn end_traversal(&mut self, frame: &Frame) {
        let pos = traversal_pos(self.p, frame);
        self.p.traversal_cycle = 0.0;
        self.p.traversal_gun = 0;
        self.mv.origin = pos;
        self.p.movetype = MOVETYPE_WALK;
        self.categorize(false);
    }
}
