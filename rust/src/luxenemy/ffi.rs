//! C ABI of the enemy core, mirrored in `amnesia/src/game/RustLuxEnemy.h`.
#![allow(unused_unsafe)]

use super::a4_state::{Ga3Via, H, Table};
use super::ctx::{Ctx, Env};
use super::grunt;
use super::host::{Io, v_of};
use super::machine::Msg;
use super::mover::{MoverParams, MoverState};
use super::pathfinder::PfWin;
use crate::math::Vector3f;

const _: () = {
    use std::mem::{offset_of, size_of};
    assert!(size_of::<Msg>() == 36 && offset_of!(Msg, state) == 32);
    assert!(size_of::<Io>() == 88 && offset_of!(Io, v) == 48);
    assert!(size_of::<MoverState>() == 32);
    assert!(size_of::<PfWin>() == 612);
};

macro_rules! host {
    ($h:expr) => {
        // SAFETY: the pointer is a live table for the call.
        &mut Ga3Via(&H(unsafe { &*$h }))
    };
}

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

/// # Safety
/// `c` and `h` are live; `v` is three floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ga3_send_message(
    c: *const Ctx,
    h: *const Table,
    ty: i32,
    time: f32,
    local: bool,
    v: *const f32,
    f: f32,
    i: i32,
) {
    env!(e, c, h);
    // SAFETY: caller contract.
    let v = unsafe { v3p(v) };
    e.send(ty, time, local, v, f, i);
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_ga3_grunt_damage_mul(cur: i32) -> f32 {
    grunt::damage_mul(cur)
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ga3_mover_speed_mul(c: *const Ctx, h: *const Table) -> f32 {
    let c = unsafe { &*c };
    let mover = unsafe { c.mover.as_ref() };
    mover.map_or(1.0, |m| {
        m.calculate_speed_mul(&MoverParams::of(c), host!(h))
    })
}

/// # Safety
/// `h` is live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ga3_mover_move_speed(h: *const Table) -> f32 {
    MoverState::move_speed(host!(h))
}

/// # Safety
/// `h` is live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ga3_mover_wanted_speed_amount(h: *const Table) -> f32 {
    MoverState::wanted_speed_amount(host!(h))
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
