//! C ABI of the enemy core, mirrored in `amnesia/src/game/RustLuxEnemy.h`.
#![allow(unused_unsafe)]

use super::a4_state::{Ga3Via, H, Table};
use super::ctx::{Ctx, Env};
use super::host::{Io, v_of};
use super::machine::Msg;
use super::mover::MoverState;
use super::pathfinder::PfWin;
use crate::math::Vector3f;

const _: () = {
    use std::mem::{offset_of, size_of};
    assert!(size_of::<Msg>() == 36 && offset_of!(Msg, state) == 32);
    assert!(size_of::<Io>() == 88 && offset_of!(Io, v) == 48);
    assert!(size_of::<MoverState>() == 32);
    assert!(size_of::<PfWin>() == 612);
};

macro_rules! env {
    ($e:ident, $c:expr, $h:expr) => {
        // SAFETY: both pointers are live for the call.
        let __h = H(unsafe { &*$h });
        let mut __ch = Ga3Via(&__h);
        let $e = &mut Env::new(unsafe { &*$c }, &mut __ch);
    };
}

unsafe fn v3p(p: *const f32) -> Vector3f {
    // SAFETY: `p` points at three floats.
    unsafe { v_of([*p, *p.add(1), *p.add(2)]) }
}

/// Index of the picked node in the host's last iteration, or -1.
///
/// # Safety
/// `c`, `h` are live; `p` is four floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ga3_search_for_player_node(
    c: *const Ctx,
    h: *const Table,
    iters: i32,
    a: f32,
    b: f32,
    d: f32,
    p: *const [f32; 4],
) -> i32 {
    // SAFETY: caller contract.
    env!(e, c, h);
    e.search_for_player_node(iters, a, b, d, unsafe { &*p })
        .unwrap_or(-1)
}

/// # Safety
/// `c`, `h` are live; `p` is three floats; `start` is three floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ga3_patrol_around_player_node(
    c: *const Ctx,
    h: *const Table,
    iters: i32,
    a: f32,
    b: f32,
    d: f32,
    p: *const [f32; 3],
    start: *const f32,
) -> i32 {
    // SAFETY: caller contract.
    env!(e, c, h);
    e.patrol_around_player_node(iters, a, b, d, unsafe { &*p }, unsafe { v3p(start) })
        .unwrap_or(-1)
}

/// # Safety
/// `c`, `h` are live; `pos`, `size` are three floats; `src` is null or three floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ga3_line_of_sight(
    c: *const Ctx,
    h: *const Table,
    pos: *const f32,
    size: *const f32,
    check_fov: bool,
    src: *const f32,
) -> bool {
    // SAFETY: caller contract.
    let source = if src.is_null() {
        None
    } else {
        Some(unsafe { v3p(src) })
    };
    env!(e, c, h);
    e.line_of_sight(unsafe { v3p(pos) }, unsafe { v3p(size) }, check_fov, source)
}
