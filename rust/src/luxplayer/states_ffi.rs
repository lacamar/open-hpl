//! C ABI for the player and move states, mirrored in `amnesia/src/game/RustLuxPlayer.h`.

use super::move_normal::{
    self as mv, BobCfg, BobIn, BobState, FallCfg, JumpState, LedgeCfg, MoveLimits, MoveMulIn,
    SpeedCfg, SpeedMuls,
};
use super::states_base::Action;
use super::states_grab::{
    GrabEnterIn, GrabEnterOut, GrabPost, GrabPostOut, PushBegin, PushBeginOut, PushDrive,
    PushDriveOut, PushEnterIn, PushEnterOut, SlideIn, SlideOut,
};
use super::states_ladder::{
    self as sl, LadderAttachOut, LadderEnterIn, LadderEnterOut, LadderState,
};
use super::states_rotate::{JointGeom, RotateTorqueIn};
use super::states_vec::Pid3;
use crate::luxprop::ops::{rd, rw};
use crate::types::Vector3f;

const _: () = {
    use std::mem::size_of;
    assert!(size_of::<Pid3>() == 368);
    assert!(size_of::<MoveMulIn>() == 28);
    assert!(size_of::<SpeedCfg>() == 36);
    assert!(size_of::<SpeedMuls>() == 16);
    assert!(size_of::<MoveLimits>() == 16);
    assert!(size_of::<JumpState>() == 12);
    assert!(size_of::<FallCfg>() == 24);
    assert!(size_of::<BobCfg>() == 60);
    assert!(size_of::<BobState>() == 60);
    assert!(size_of::<BobIn>() == 28);
    assert!(size_of::<LedgeCfg>() == 12);
    assert!(size_of::<Action>() == 16);
    assert!(size_of::<GrabEnterIn>() == 156);
    assert!(size_of::<GrabEnterOut>() == 92);
    assert!(size_of::<GrabPost>() == 304);
    assert!(size_of::<GrabPostOut>() == 28);
    assert!(size_of::<PushEnterIn>() == 124);
    assert!(size_of::<PushEnterOut>() == 32);
    assert!(size_of::<PushBegin>() == 148);
    assert!(size_of::<PushBeginOut>() == 32);
    assert!(size_of::<PushDrive>() == 132);
    assert!(size_of::<PushDriveOut>() == 100);
    assert!(size_of::<SlideIn>() == 168);
    assert!(size_of::<SlideOut>() == 16);
    assert!(size_of::<RotateTorqueIn>() == 104);
    assert!(size_of::<JointGeom>() == 144);
    assert!(size_of::<LadderEnterIn>() == 40);
    assert!(size_of::<LadderEnterOut>() == 24);
    assert!(size_of::<LadderState>() == 56);
    assert!(size_of::<LadderAttachOut>() == 12);
};

macro_rules! ffi {
    ($(#[$m:meta])* fn $name:ident($($a:ident: $t:ty),* $(,)?) $(-> $r:ty)? $body:block) => {
        $(#[$m])*
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: $t),*) $(-> $r)? $body
    };
}

ffi!(
    /// # Safety
    /// `i` is readable.
    fn ohpl_ga2b_move_speed_mul(i: *const MoveMulIn) -> f32 {
        mv::move_speed_mul(rd(i))
    }
);

ffi!(
    /// # Safety
    /// `c` is readable, `out` writable.
    fn ohpl_ga2b_speed_multipliers(
        c: *const SpeedCfg,
        move_mul: f32,
        run_mul: f32,
        on_ground: bool,
        crouching: bool,
        running: bool,
        out: *mut SpeedMuls,
    ) {
        *rw(out) = mv::speed_multipliers(rd(c), move_mul, run_mul, on_ground, crouching, running);
    }
);

ffi!(
    /// # Safety
    /// `m` is readable, `out` writable.
    fn ohpl_ga2b_move_limits(
        max_fwd: f32,
        max_back: f32,
        max_side: f32,
        m: *const SpeedMuls,
        out: *mut MoveLimits,
    ) {
        *rw(out) = mv::move_limits(max_fwd, max_back, max_side, rd(m))
    }
);

ffi!(
    /// # Safety
    /// `was_moving` is valid and exclusively borrowed.
    fn ohpl_ga2b_movement_update(
        on_ground: bool,
        pressed_move: bool,
        was_moving: *mut bool,
        running: bool,
        crouch_disabled: bool,
        collapse_active: bool,
    ) -> bool {
        // SAFETY: caller contract.
        mv::movement_update(
            on_ground,
            pressed_move,
            rw(was_moving),
            running,
            crouch_disabled,
            collapse_active,
        )
    }
);

ffi!(
    /// # Safety
    /// Plain values.
    fn ohpl_ga2b_run_pressed_stands(
        crouch_disabled: bool,
        collapse_active: bool,
        on_ground: bool,
        pressed_move: bool,
    ) -> bool {
        mv::run_pressed_stands(crouch_disabled, collapse_active, on_ground, pressed_move)
    }
);

ffi!(
    /// # Safety
    /// Plain values.
    fn ohpl_ga2b_jump_starts(pressed: bool, jumping: bool, on_ground: bool) -> bool {
        mv::jump_starts(pressed, jumping, on_ground)
    }
);

ffi!(
    /// # Safety
    /// Plain values.
    fn ohpl_ga2b_jump_force(
        crouching: bool,
        crouch_force: f32,
        force: f32,
        script_mul: f32,
        mass: f32,
    ) -> f32 {
        mv::jump_force(crouching, crouch_force, force, script_mul, mass)
    }
);

ffi!(
    /// # Safety
    /// `s` is valid and exclusively borrowed.
    fn ohpl_ga2b_jump_tick(s: *mut JumpState, dt: f32) -> bool {
        mv::jump_tick(rw(s), dt)
    }
);

ffi!(
    /// # Safety
    /// Plain values.
    fn ohpl_ga2b_jump_gravity_force(count: f32, max: f32, gravity_y: f32, mass: f32) -> f32 {
        mv::jump_gravity_force(count, max, gravity_y, mass)
    }
);

ffi!(
    /// # Safety
    /// `was` is valid and exclusively borrowed.
    fn ohpl_ga2b_ground_check(on_ground: bool, force_vel_y: f32, was: *mut bool) {
        mv::ground_check(on_ground, force_vel_y, rw(was));
    }
);

ffi!(
    /// # Safety
    /// Plain values.
    fn ohpl_ga2b_bounce_starts(
        normal_y: f32,
        force_vel_y: f32,
        min_speed: f32,
        active: bool,
    ) -> bool {
        mv::bounce_starts(normal_y, force_vel_y, min_speed, active)
    }
);

ffi!(
    /// # Safety
    /// `c` is readable, `damage` writable.
    fn ohpl_ga2b_fall_damage(c: *const FallCfg, y_speed: f32, damage: *mut f32) -> i32 {
        let (tier, d) = mv::fall_damage(rd(c), y_speed);
        *rw(damage) = d;
        tier
    }
);

ffi!(
    /// # Safety
    /// All pointers are valid; `s` is exclusively borrowed.
    fn ohpl_ga2b_head_bob(s: *mut BobState, c: *const BobCfg, i: *const BobIn, dt: f32) -> bool {
        mv::head_bob(rw(s), rd(c), rd(i), dt)
    }
);

ffi!(
    /// # Safety
    /// All pointers are valid.
    fn ohpl_ga2b_ledge_update(
        c: *const LedgeCfg,
        head_add: *const Vector3f,
        pitch: f32,
        dt: f32,
        pitch_add: *mut f32,
    ) -> bool {
        match mv::ledge_update(rd(c), *rd(head_add), pitch, dt) {
            Some(a) => {
                *rw(pitch_add) = a;
                true
            }
            None => false,
        }
    }
);

ffi!(
    /// # Safety
    /// `out` holds four floats.
    fn ohpl_ga2b_ladder_head_limits(yaw: f32, pitch: f32, out: *mut f32) {
        // SAFETY: caller contract.
        unsafe {
            for (k, v) in sl::ladder_head_limits(yaw, pitch).into_iter().enumerate() {
                *out.add(k) = v;
            }
        }
    }
);
