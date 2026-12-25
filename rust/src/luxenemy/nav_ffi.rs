//! C ABI of the enemy mover/pathfinder state (`RustLuxEnemy.h`, `ohpl_a4b_*`): create/destroy, the shell's
//! save-data and node accessors and the debug draw.

use super::ffi::{CHost, OhplGa3Host};
use super::nav::{self, Nav};
use crate::math::v3;

fn with<R>(bits: u64, d: R, f: impl FnOnce(*mut Nav) -> R) -> R {
    let n = nav::ptr(bits);
    if n.is_null() { d } else { f(n) }
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_a4b_nav_cand(nav: u64, idx: i32) -> usize {
    // SAFETY: `n` is live for the call.
    with(nav, 0, |n| unsafe { nav::cand(n, idx) })
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_a4b_nav_path_front(nav: u64) -> usize {
    // SAFETY: `n` is live for the call.
    with(nav, 0, |n| unsafe {
        (*n).path.first().copied().unwrap_or(0)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_a4b_nav_stop(nav: u64) {
    // SAFETY: `n` is live for the call.
    with(nav, (), |n| unsafe {
        (*n).moving = false;
        (*n).path.clear();
        (*n).win.len = 0;
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_a4b_nav_win_len(nav: u64) -> i32 {
    // SAFETY: `n` is live for the call.
    with(nav, 0, |n| unsafe { (*n).win.len })
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_a4b_mover_set_move_state(nav: u64, s: i32) {
    // SAFETY: `n` is live for the call.
    with(nav, (), |n| unsafe { (*n).mover.move_state = s });
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_a4b_mover_stuck(nav: u64) -> f32 {
    // SAFETY: `n` is live for the call.
    with(nav, 0.0, |n| unsafe { (*n).mover.stuck_counter })
}

/// # Safety
/// `h` is a live host table; `body_pos` is three floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_a4b_nav_render(
    nav: u64,
    h: *const OhplGa3Host,
    body_pos: *const f32,
) {
    // SAFETY: caller contract.
    let p = unsafe { v3(*body_pos, *body_pos.add(1), *body_pos.add(2)) };
    // SAFETY: caller contract; `n` is live for the call.
    with(nav, (), |n| unsafe {
        nav::render_debug(n, &mut CHost(&*h), p)
    });
}
