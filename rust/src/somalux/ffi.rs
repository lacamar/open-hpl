//! C ABI for the Lux game layer, mirrored in `soma/src/game/RustSomaLux.h`.

use super::game::{self};
use super::pause::{self, Pause};
use super::player::{Fade, MoveSpeeds, MoveVec};
use super::scriptable;
use super::transfer::{self, AfterLoad, Body, Rel, Restore};
use crate::string_ffi::units;
use crate::types::{Matrixf, Vector3f};

const _: () = {
    use std::mem::{offset_of, size_of};
    assert!(size_of::<Fade>() == 20);
    assert!(size_of::<MoveVec>() == 44 && offset_of!(MoveVec, moving) == 40);
    assert!(size_of::<MoveSpeeds>() == 48);
    assert!(size_of::<Pause>() == 8 && offset_of!(Pause, saving_disabled_time) == 4);
};

/// # Safety
/// `p` is valid for reads.
unsafe fn rd<T: Copy>(p: *const T) -> T {
    // SAFETY: caller contract.
    unsafe { *p }
}

/// # Safety
/// `p` is valid for writes.
unsafe fn wr<T>(p: *mut T, v: T) {
    // SAFETY: caller contract.
    unsafe { p.write(v) }
}

/// # Safety
/// `p` is valid and exclusively borrowed.
unsafe fn rw<'a, T>(p: *mut T) -> &'a mut T {
    // SAFETY: caller contract.
    unsafe { &mut *p }
}

/// # Safety
/// `p` points to `n` readable bytes.
unsafe fn bytes<'a>(p: *const u8, n: usize) -> &'a [u8] {
    // SAFETY: caller contract.
    unsafe { units(p, n) }
}

// scriptable

/// # Safety
/// `p` points to `n` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_gs3_hash64(p: *const u8, n: usize) -> u64 {
    // SAFETY: caller contract.
    scriptable::hash64(unsafe { bytes(p, n) })
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_gs3_easing(kind: i32, t: f32) -> f32 {
    scriptable::easing(kind, t)
}

// map change and preload

#[repr(C)]
pub struct Begin {
    pub use_transfer: bool,
    pub preloaded: bool,
    pub lookup_area: bool,
}

/// # Safety
/// Pointers cover their lengths; `out` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_gs3_map_begin(
    pending_transfer_empty: bool,
    has_map: bool,
    preload: *const u8,
    preload_n: usize,
    map: *const u8,
    map_n: usize,
    out: *mut Begin,
) {
    // SAFETY: caller contract.
    let b = unsafe {
        transfer::begin(
            pending_transfer_empty,
            has_map,
            bytes(preload, preload_n),
            bytes(map, map_n),
        )
    };
    // SAFETY: caller contract.
    unsafe {
        wr(
            out,
            Begin {
                use_transfer: b.use_transfer,
                preloaded: b.preloaded,
                lookup_area: b.lookup_area,
            },
        )
    }
}

/// # Safety
/// Pointers are valid; `out` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_gs3_capture(
    area: *const Matrixf,
    feet: *const Vector3f,
    yaw: f32,
    active_size: i32,
    has_camera: bool,
    pitch: f32,
    out: *mut Rel,
) {
    // SAFETY: caller contract.
    unsafe {
        let body = Body {
            feet: rd(feet),
            yaw,
            active_size,
        };
        wr(
            out,
            transfer::capture(&rd(area), &body, has_camera.then_some(pitch)),
        )
    }
}

/// # Safety
/// Pointers are readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_gs3_carries(
    inv: *const Matrixf,
    pos: *const Vector3f,
    size: *const Vector3f,
) -> bool {
    // SAFETY: caller contract.
    unsafe { transfer::carries(&rd(inv), rd(pos), rd(size)) }
}

#[repr(C)]
pub struct Arrival {
    pub feet: Vector3f,
    pub yaw: f32,
    pub crouching: bool,
}

/// # Safety
/// Pointers are valid; `out` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_gs3_arrive(
    new_area: *const Matrixf,
    rel: *const Rel,
    out: *mut Arrival,
) {
    // SAFETY: caller contract.
    let a = unsafe { transfer::arrive(&rd(new_area), &rd(rel)) };
    // SAFETY: caller contract.
    unsafe {
        wr(
            out,
            Arrival {
                feet: a.feet,
                yaw: a.yaw,
                crouching: a.crouching,
            },
        )
    }
}

/// 0 load failed, 1 start-area placement only, 2 restore the transferred state.
#[unsafe(no_mangle)]
pub extern "C" fn ohpl_gs3_after_load(loaded: bool, captured: bool, has_current_map: bool) -> i32 {
    match transfer::after_load(loaded, captured, has_current_map) {
        AfterLoad::LoadFailed => 0,
        AfterLoad::Done => 1,
        AfterLoad::Transfer => 2,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_gs3_transfer_applies(captured: bool, new_area_found: bool) -> bool {
    transfer::applies(captured, new_area_found)
}

/// 0 skip, 1 set the matrices, 2 make the prop dynamic first.
#[unsafe(no_mangle)]
pub extern "C" fn ohpl_gs3_restore_prop(found: bool, bodies_match: bool, is_static: bool) -> i32 {
    match transfer::restore_prop(found, bodies_match, is_static) {
        Restore::Skip => 0,
        Restore::Set => 1,
        Restore::MakeDynamicThenSet => 2,
    }
}

// pause

/// # Safety
/// `st` is exclusively borrowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_gs3_tick_saving(st: *mut Pause, dt: f32) {
    // SAFETY: caller contract.
    pause::tick_saving(unsafe { rw(st) }, dt)
}

/// Bits: 1 game input, 2 game update, 4 game paused, 8 map update, 16 update-when-paused meshes.
#[unsafe(no_mangle)]
pub extern "C" fn ohpl_gs3_frame_plan(
    has_game: bool,
    has_map: bool,
    map_active: bool,
    uses_real_player: bool,
    paused: bool,
) -> u32 {
    let f = pause::frame_plan(has_game, has_map, map_active, uses_real_player, paused);
    u32::from(f.game_input)
        | u32::from(f.game_update) << 1
        | u32::from(f.game_paused) << 2
        | u32::from(f.map_update) << 3
        | u32::from(f.update_when_paused) << 4
}

/// Bits: 1 game post-update, 2 map post-update.
#[unsafe(no_mangle)]
pub extern "C" fn ohpl_gs3_post_plan(
    updated: bool,
    scripts_held: bool,
    paused: bool,
    has_game: bool,
    has_map: bool,
    map_active: bool,
) -> u32 {
    let (g, m) = pause::post_plan(updated, scripts_held, paused, has_game, has_map, map_active);
    u32::from(g) | u32::from(m) << 1
}

// game

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_gs3_string_duration(
    min: f32,
    start: f32,
    per_char: f32,
    chars: usize,
) -> f32 {
    game::string_duration(min, start, per_char, chars)
}
