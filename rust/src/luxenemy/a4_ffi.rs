//! C ABI of the A4 enemy logic, mirrored in `amnesia/src/game/RustLuxEnemyA4.h`.
#![allow(
    clippy::missing_safety_doc,
    reason = "every entry shares the contract below"
)]

use super::a4_enemy as e;
use super::a4_state::{Base, H, Io, Table};
use crate::math::{Vector3f, v3};
#[cfg(test)]
use std::ffi::{c_char, c_void};

const _: () = {
    use std::mem::size_of;
    assert!(size_of::<Base>() == 136);
    assert!(size_of::<Io>() == 88);
};

#[cfg(test)]
fn name(p: *const c_char) -> *mut c_void {
    p.cast_mut().cast()
}

unsafe fn vec3(p: *const f32) -> Vector3f {
    // SAFETY: `p` points at three floats.
    unsafe { v3(*p, *p.add(1), *p.add(2)) }
}

macro_rules! entry {
    ($($(#[$m:meta])* fn $n:ident($b:ident, $h:ident $(, $a:ident : $t:ty)*) $(-> $r:ty)? $body:block)*) => {$(
        $(#[$m])*
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n($b: *mut Base, $h: *const Table $(, $a: $t)*) $(-> $r)? {
            // SAFETY: caller contract.
            let ($b, $h) = unsafe { (&mut *$b, H(&*$h)) };
            $body
        }
    )*};
}

entry! {
    #[cfg(test)]
    fn ohpl_a4_on_update(b, h, dt: f32) { e::on_update(b, &h, dt) }
    #[cfg(test)]
    fn ohpl_a4_give_damage(b, h, amount: f32, strength: i32) { e::give_damage(b, &h, amount, strength) }
    #[cfg(test)]
    fn ohpl_a4_alert_of_player_presence(b, h) { e::alert_of_player_presence(b, &h) }
    #[cfg(test)]
    fn ohpl_a4_show_player_position(b, h) { e::show_player_position(b, &h) }
    #[cfg(test)]
    fn ohpl_a4_play_anim(b, h, n: *const c_char, looped: bool, fade: f32, speed_dep: bool, speed_mul: f32, sync: bool, override_move: bool, use_move: bool) -> bool {
        e::play_anim(b, &h, name(n), looped, fade, speed_dep, speed_mul, sync, override_move, use_move)
    }
    #[cfg(test)]
    fn ohpl_a4_play_anim_impl(b, h, n: *const c_char, looped: bool, fade: f32, speed_dep: bool, speed_mul: f32, sync: bool, use_move: bool) -> bool {
        e::play_anim_impl(b, &h, name(n), looped, fade, speed_dep, speed_mul, sync, use_move)
    }
    #[cfg(test)]
    fn ohpl_a4_fade_out_current_anim(b, h, fade: f32) { e::fade_out_current_anim(b, &h, fade) }
    #[cfg(test)]
    fn ohpl_a4_fade_out_current_anim_impl(b, h, fade: f32) -> bool { e::fade_out_current_anim_impl(b, &h, fade) }
    fn ohpl_a4_anim_absolute_time(b, h, rel: f32) -> f32 { e::anim_absolute_time(b, &h, rel) }
    #[cfg(test)]
    fn ohpl_a4_reset_properties(b, h) { e::reset_properties(b, &h) }
    #[cfg(test)]
    fn ohpl_a4_change_sound_state(b, h, state: i32) { e::change_sound_state(b, &h, state) }
    fn ohpl_a4_update_sound_state(b, h, dt: f32) { e::update_sound_state(b, &h, dt) }
    #[cfg(test)]
    fn ohpl_a4_update_animation(b, h, dt: f32) { e::update_animation(b, &h, dt) }
    fn ohpl_a4_update_darkness_glow(b, h, dt: f32) { e::update_darkness_glow(b, &h, dt) }
    fn ohpl_a4_update_hallucination(b, h) { e::update_hallucination(b, &h) }
    fn ohpl_a4_update_align_ground_ray(b, h, dt: f32) { e::update_align_ground_ray(b, &h, dt) }
    #[cfg(test)]
    fn ohpl_a4_attack(b, h, size: *const c_void, damage: *const c_void, mul: f32) -> bool {
        e::attack(b, &h, size.cast_mut(), damage.cast_mut(), mul)
    }
    fn ohpl_a4_dist_2d(b, h, pos: *const f32) -> f32 {
        let _ = b;
        // SAFETY: caller contract.
        e::dist_2d(&h, unsafe { vec3(pos) })
    }
    fn ohpl_a4_dist_to_char(b, h, feet: *const f32) -> f32 {
        let _ = b;
        // SAFETY: caller contract.
        e::dist_to_char(&h, unsafe { vec3(feet) })
    }
    fn ohpl_a4_dist_to_char_2d(b, h, feet: *const f32) -> f32 {
        let _ = b;
        // SAFETY: caller contract.
        e::dist_2d(&h, unsafe { vec3(feet) })
    }
    fn ohpl_a4_abs_height_dist(b, h, feet: *const f32) -> f32 {
        let _ = b;
        // SAFETY: caller contract.
        e::abs_height_dist(&h, unsafe { vec3(feet) })
    }
    fn ohpl_a4_outside_start_radius(b, h) -> bool { e::outside_start_radius(b, &h) }
}

#[cfg(test)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_a4_change_state(b: *mut Base, state: i32) {
    // SAFETY: caller contract.
    unsafe { e::change_state(&*b, state) };
}

#[cfg(test)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_a4_set_move_speed(b: *mut Base, speed: i32) {
    // SAFETY: caller contract.
    unsafe { e::set_move_speed(&*b, speed) };
}
