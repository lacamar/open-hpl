#![allow(clippy::missing_safety_doc)]

use super::a7_area::{self as k, A7Area, Base};
use super::a7_ffi::Ctx;
use super::aupd::{aop, host};
use super::mhost::{A, S};
use crate::types::{Matrixf, Vector3f};
use std::ffi::c_void;

pub const NEW: i32 = 0;
pub const BODY: i32 = 1;
pub const LOAD_VARS: i32 = 2;
pub const ADD: i32 = 3;
pub const SETUP: i32 = 4;
pub const DESTROY: i32 = 5;
pub const ROPE_TYPE: i32 = -1;

fn area_op(sub: i32, f: impl FnOnce(&mut A)) -> A {
    host(aop::AREA, |a| {
        a.i[0] = sub;
        f(a);
    })
}

pub struct Placement {
    pub world: usize,
    pub size: Vector3f,
    pub mtx: Matrixf,
}

pub unsafe fn load(
    loader: usize,
    area_type: i32,
    name: &[u8],
    id: i32,
    active: bool,
    at: &Placement,
) {
    let r = area_op(NEW, |x| {
        x.i[1..3].copy_from_slice(&[area_type, id]);
        x.s[0] = S::of(name);
    });
    let (shell, a, world) = (r.r, r.p[1] as *mut A7Area, at.world);
    if shell == 0 {
        return;
    }
    area_op(BODY, |x| {
        x.p[..2].copy_from_slice(&[shell, world]);
        x.f[..3].copy_from_slice(&[at.size.x, at.size.y, at.size.z]);
        x.m.copy_from_slice(at.mtx.m.as_flattened());
    });
    unsafe {
        (*a).base.size = at.size;
        (*a).base.mtx = at.mtx;
    }
    area_op(LOAD_VARS, |x| {
        x.p[..3].copy_from_slice(&[shell, world, loader])
    });
    area_op(ADD, |x| x.p[0] = shell);
    host(aop::SET_ACTIVE, |x| {
        x.p[0] = shell;
        x.i[0] = i32::from(active);
    });
    area_op(SETUP, |x| x.p[..2].copy_from_slice(&[shell, world]));
}

#[allow(clippy::too_many_arguments)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_a7_area_loader_load(
    loader: *mut c_void,
    world: *mut c_void,
    area_type: i32,
    name: *const u8,
    n: usize,
    id: i32,
    active: bool,
    size: *const Vector3f,
    mtx: *const Matrixf,
) {
    unsafe {
        let at = Placement {
            world: world as usize,
            size: *size,
            mtx: *mtx,
        };
        let name = std::slice::from_raw_parts(name, n);
        load(loader as usize, area_type, name, id, active, &at);
    }
}

#[repr(C)]
pub struct Open {
    pub area: *mut A7Area,
    pub base: *mut Base,
    pub pod: *mut c_void,
    pub body: *mut usize,
}

pub fn kind_of(area_type: i32) -> i32 {
    match area_type {
        ROPE_TYPE => k::T_ROPE,
        0 => k::T_SCRIPT,
        1 => k::T_FLASHBACK,
        2 => k::T_LADDER,
        3 => k::T_LIQUID,
        4 => k::T_STICKY,
        5 => k::T_INSANITY,
        6 => k::T_EXAMINE,
        7 => k::T_SIGN,
        _ => k::T_SLIME,
    }
}

pub unsafe fn open(ctx: *mut Ctx, area_type: i32) -> Option<Open> {
    let a = unsafe { (*ctx).areas.alloc(kind_of(area_type))? };
    let s = unsafe { &mut *a };
    if area_type != ROPE_TYPE {
        s.base.area_type = area_type;
    }
    Some(Open {
        area: a,
        base: s.base_ptr(),
        pod: s.pod_ptr(),
        body: &raw mut s.body,
    })
}

pub unsafe fn close(ctx: *mut Ctx, a: *mut A7Area, shell: usize) {
    if a.is_null() {
        return;
    }
    let body = unsafe { (*a).body };
    if body != 0 {
        area_op(DESTROY, |x| x.p[..2].copy_from_slice(&[shell, body]));
    }
    unsafe { (*ctx).areas.free(a) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_a7_area_open(m: *mut Ctx, area_type: i32) -> Open {
    unsafe { open(m, area_type) }.unwrap_or(Open {
        area: std::ptr::null_mut(),
        base: std::ptr::null_mut(),
        pod: std::ptr::null_mut(),
        body: std::ptr::null_mut(),
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_a7_area_close(m: *mut Ctx, a: *mut A7Area, shell: *mut c_void) {
    unsafe { close(m, a, shell as usize) };
}
