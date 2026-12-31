//! C ABI for the Lux game layer, mirrored in `soma/src/game/RustSomaLux.h`.

use super::game::{self};
use super::pause::Pause;
use super::player::{Fade, MoveSpeeds, MoveVec};
use super::scriptable;
use super::transfer;
use crate::string_ffi::units;
use crate::types::Matrixf;

const _: () = {
    use std::mem::{offset_of, size_of};
    assert!(size_of::<Fade>() == 20);
    assert!(size_of::<MoveVec>() == 44 && offset_of!(MoveVec, moving) == 40);
    assert!(size_of::<MoveSpeeds>() == 48);
    assert!(size_of::<Pause>() == 8 && offset_of!(Pause, saving_disabled_time) == 4);
};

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

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_slx_start_yaw(area: *const Matrixf) -> f32 {
    transfer::start_yaw(unsafe { &*area })
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_gs3_string_duration(
    min: f32,
    start: f32,
    per_char: f32,
    chars: usize,
) -> f32 {
    game::string_duration(min, start, per_char, chars)
}
