use super::ctx::{Env, g, s};
use super::host::{Host, Io};
use super::manpig::{
    MUSIC_ATTACK, MUSIC_SEARCH, S_HUNT, S_HUNT_PAUSE, S_HUNT_WANDER, S_PATROL, S_WAIT,
};
use crate::math::{clamp, fma, rand_rectf, rand_rectl};

pub const OP_TESLA: u32 = 230;

pub const T_ENV: i32 = 0;
pub const T_MESH_VISIBLE: i32 = 1;
pub const T_SET_MESH_VISIBLE: i32 = 2;
pub const T_LIGHT_COUNT: i32 = 3;
pub const T_LIGHT_COLOR: i32 = 4;
pub const T_SET_LIGHT_COLOR: i32 = 5;
pub const T_SET_LIGHTS_VISIBLE: i32 = 6;
pub const T_ILLUMINATION: i32 = 7;
pub const T_FX_RESET: i32 = 8;
pub const T_FADE_ALPHA: i32 = 9;
pub const T_SND_LOOP: i32 = 11;
pub const T_SND_FADE_OUT: i32 = 12;

#[derive(Debug)]
pub struct Tesla {
    flicker_timer: f32,
    flicker_state: i32,
    mind_fuck_active: bool,
    pulse: f32,
    pulse_add: f32,
    black_out: f32,
    black_out_duration: f32,
    pub terror: bool,
    blink_count: f32,
    blink_amount: f32,
    blink_state: i32,
    force_sighting: bool,
    pub fade_disabled: bool,
    pub sound_disabled: bool,
    pub easy_escape_disabled: bool,
    default_colors: Vec<[f32; 4]>,
}

impl Default for Tesla {
    fn default() -> Self {
        Self {
            flicker_timer: 0.0,
            flicker_state: 0,
            mind_fuck_active: false,
            pulse: 0.0,
            pulse_add: 1.0,
            black_out: 0.0,
            black_out_duration: 0.0,
            terror: false,
            blink_count: 0.0,
            blink_amount: 0.0,
            blink_state: 0,
            force_sighting: false,
            fade_disabled: false,
            sound_disabled: false,
            easy_escape_disabled: false,
            default_colors: Vec::new(),
        }
    }
}

fn op(h: &mut dyn Host, sub: i32, i1: i32, f: [f32; 4]) -> (i32, Io) {
    let mut io = Io::default();
    io.i[0] = sub;
    io.i[1] = i1;
    io.f = f;
    let r = h.call(OP_TESLA, &mut io);
    (r, io)
}

fn mesh_visible(h: &mut dyn Host, on: bool) {
    op(h, T_SET_MESH_VISIBLE, i32::from(on), [0.0; 4]);
}

pub fn hide(h: &mut dyn Host) {
    mesh_visible(h, false);
}

impl Tesla {
    pub fn after_world_load(&mut self, h: &mut dyn Host) {
        let n = op(h, T_LIGHT_COUNT, 0, [0.0; 4]).0;
        self.default_colors = (0..n)
            .map(|i| op(h, T_LIGHT_COLOR, i, [0.0; 4]).1.f)
            .collect();
    }

    fn set_effects_amount(&self, h: &mut dyn Host, x: f32) {
        for (i, c) in (0..).zip(&self.default_colors) {
            op(h, T_SET_LIGHT_COLOR, i, c.map(|v| v * x));
        }
        op(h, T_ILLUMINATION, 0, [x, 0.0, 0.0, 0.0]);
    }

    pub fn fade_out_sound(h: &mut dyn Host) {
        op(h, T_SND_FADE_OUT, 0, [0.0; 4]);
    }

    pub fn reset_effects(&mut self, h: &mut dyn Host) {
        op(h, T_FX_RESET, 0, [0.0; 4]);
        self.mind_fuck_active = false;
        self.pulse = 0.0;
        self.pulse_add = 1.0;
        if !self.fade_disabled {
            op(h, T_FADE_ALPHA, 0, [0.0; 4]);
        }
        Self::fade_out_sound(h);
        self.black_out = 0.0;
        self.black_out_duration = 0.0;
        self.blink_count = 0.0;
        self.blink_amount = 0.0;
        self.blink_state = 0;
        mesh_visible(h, false);
    }

    pub fn set_active(&mut self, h: &mut dyn Host, on: bool, notice: *mut f32) {
        mesh_visible(h, false);
        op(h, T_SET_LIGHTS_VISIBLE, i32::from(on), [0.0; 4]);
        if !on {
            self.reset_effects(h);
            self.terror = false;
            s(notice, 0.0);
            h.music(false, MUSIC_ATTACK);
            h.music(false, MUSIC_SEARCH);
        }
    }

    #[cfg(test)]
    pub(super) fn sighting_forced(&self) -> bool {
        self.force_sighting
    }

    pub fn force_sighting(&mut self, h: &mut dyn Host) {
        if self.blink_state == 1 {
            if self.blink_amount >= 1.0 {
                mesh_visible(h, true);
            } else {
                self.force_sighting = true;
            }
        } else {
            self.blink_count = 0.0;
            self.force_sighting = true;
        }
    }

    pub fn update(&mut self, e: &mut Env, notice: *mut f32, wait_time: *mut f32, dt: f32) {
        let (r, env) = op(e.h, T_ENV, 0, [0.0; 4]);
        if r != 0 {
            if self.mind_fuck_active {
                self.reset_effects(e.h);
            }
            return;
        }
        let health = env.f[0];

        self.black_out -= dt;
        if self.black_out < 0.0 {
            self.black_out_duration = rand_rectf(2.0, 4.0);
            self.black_out = self.black_out_duration + rand_rectf(2.0, 8.0);
        }
        if self.black_out_duration > 0.0 {
            self.black_out_duration -= dt;
        }
        self.flicker_timer -= dt;
        if self.flicker_timer <= 0.0 {
            if self.flicker_state == 0 {
                self.flicker_state = 1;
                self.flicker_timer = rand_rectf(0.05, 0.2);
            } else {
                self.flicker_state = 0;
                self.flicker_timer = if rand_rectl(0, 8) == 0 {
                    rand_rectf(0.1, 0.2)
                } else {
                    rand_rectf(0.05, 0.15)
                };
            }
        }
        let visible = op(e.h, T_MESH_VISIBLE, 0, [0.0; 4]).0 != 0;
        self.set_effects_amount(
            e.h,
            if self.flicker_state == 1 || !visible {
                0.0
            } else {
                1.0
            },
        );

        let dist = e.dist_to_player_2d();
        let mut n = g(notice);
        if dist < 20.0 {
            n = clamp(1.0 - dist / 19.0, 0.0, 1.0);
        }
        n = fma(-dt, 0.5, n);
        if n < 0.0 {
            n = 0.0;
        }
        s(notice, n);

        if !self.easy_escape_disabled
            && n < 0.35
            && !g(e.c.can_see)
            && health < 75.0
            && matches!(g(e.c.cur), S_HUNT | S_HUNT_PAUSE | S_HUNT_WANDER)
        {
            s(wait_time, 0.5);
            e.h.player_remove_terror_enemy();
            e.change_state(S_WAIT);
            s(e.c.detected, false);
            s(e.c.can_see, false);
        }

        let n = g(notice);
        if n > 0.0 {
            self.mind_fuck_active = true;
            self.pulse = fma(dt * self.pulse_add * 3.0, n, self.pulse);
            if self.pulse > 1.0 && self.pulse_add > 0.0 {
                self.pulse = 1.0;
                self.pulse_add = -1.0;
            }
            if self.pulse < 0.0 && self.pulse_add < 0.0 {
                self.pulse = 0.0;
                self.pulse_add = 1.0;
            }
            self.blink(e, n, dt);
            if !self.sound_disabled {
                let vol = f64::from(n / 1.0).mul_add(0.9, f64::from(0.1f32)) as f32;
                op(e.h, T_SND_LOOP, 0, [vol, 0.0, 0.0, 0.0]);
            }
        } else if self.mind_fuck_active {
            self.reset_effects(e.h);
        }
    }

    fn blink(&mut self, e: &mut Env, n: f32, dt: f32) {
        let mut mul = 1.0f32;
        if self.blink_state == 0 {
            if self.blink_count < 0.3 {
                mul = n;
            }
        } else if n < 0.7 && self.blink_count > 0.2 {
            mul = fma(1.0 - n, 5.0, mul);
        }
        self.blink_count = fma(-dt, mul, self.blink_count);
        if self.blink_count < 0.0 {
            if self.blink_state == 0 {
                self.blink_state = 1;
                self.blink_count = if n < 0.5 && rand_rectl(0, 8) == 0 {
                    rand_rectf(0.75, 1.2)
                } else {
                    rand_rectf(0.1, 0.3)
                };
            } else {
                self.blink_state = 0;
                self.blink_count = if rand_rectl(0, 4) == 0 {
                    rand_rectf(0.75, 2.2)
                } else {
                    rand_rectf(0.1, 0.5)
                };
            }
        }
        if self.blink_state == 0 && self.blink_amount > 0.0 {
            self.blink_amount = fma(-dt, 6.0, self.blink_amount);
            if self.blink_amount < 0.0 {
                self.blink_amount = 0.0;
            }
        }
        if self.blink_state == 1 && self.blink_amount < 1.0 {
            self.blink_amount = fma(dt, 15.0, self.blink_amount);
            if self.blink_amount > 1.0 {
                self.blink_amount = 1.0;
                mesh_visible(e.h, false);
                let max = if n < 0.7 || g(e.c.cur) == S_PATROL {
                    2
                } else {
                    3
                };
                if self.force_sighting || rand_rectl(0, max) == 0 {
                    mesh_visible(e.h, true);
                }
                self.force_sighting = false;
            }
        }
        if !self.fade_disabled {
            op(e.h, T_FADE_ALPHA, 0, [self.blink_amount, 0.0, 0.0, 0.0]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Rec {
        subs: Vec<i32>,
    }

    impl Host for Rec {
        fn call(&mut self, op: u32, io: &mut Io) -> i32 {
            self.subs.push(if op == OP_TESLA {
                io.i[0]
            } else {
                -(op as i32)
            });
            0
        }
    }

    fn rec() -> Rec {
        Rec { subs: vec![] }
    }

    #[test]
    fn reset_runs_every_effect_in_order() {
        let mut t = Tesla {
            mind_fuck_active: true,
            pulse: 0.7,
            ..Default::default()
        };
        let mut h = rec();
        t.reset_effects(&mut h);
        assert_eq!(
            h.subs,
            [T_FX_RESET, T_FADE_ALPHA, T_SND_FADE_OUT, T_SET_MESH_VISIBLE]
        );
        assert!(!t.mind_fuck_active);
        assert_eq!((t.pulse, t.pulse_add), (0.0, 1.0));
    }

    #[test]
    fn disabled_fade_skips_the_fade_alpha() {
        let mut t = Tesla {
            fade_disabled: true,
            ..Default::default()
        };
        let mut h = rec();
        t.reset_effects(&mut h);
        assert_eq!(h.subs, [T_FX_RESET, T_SND_FADE_OUT, T_SET_MESH_VISIBLE]);
    }

    #[test]
    fn force_sighting_shows_a_fully_blinked_mesh_at_once() {
        let mut h = rec();
        let mut t = Tesla {
            blink_state: 1,
            blink_amount: 1.0,
            ..Default::default()
        };
        t.force_sighting(&mut h);
        assert_eq!(h.subs, [T_SET_MESH_VISIBLE]);
        assert!(!t.force_sighting);
        t.blink_amount = 0.5;
        t.force_sighting(&mut h);
        assert!(t.force_sighting);
        t.blink_state = 0;
        t.blink_count = 2.0;
        t.force_sighting(&mut h);
        assert_eq!(t.blink_count, 0.0);
    }

    #[test]
    fn set_active_false_clears_notice_and_music() {
        let mut t = Tesla {
            terror: true,
            ..Default::default()
        };
        let mut notice = 0.8f32;
        let mut h = rec();
        t.set_active(&mut h, false, &mut notice);
        assert_eq!(notice, 0.0);
        assert!(!t.terror);
        assert_eq!(h.subs.first(), Some(&T_SET_MESH_VISIBLE));
        assert_eq!(h.subs.last(), Some(&-34));
    }
}
