#![allow(clippy::missing_safety_doc)]

use super::a7_area::A7Area;
use super::aupd::{aop, host};
use super::mhost::{A, S};
use crate::types::{Matrixf, Vector3f};
use std::ffi::c_void;

pub const NEW: i32 = 0;
pub const BODY: i32 = 1;
pub const LOAD_VARS: i32 = 2;
pub const ADD: i32 = 3;
pub const SETUP: i32 = 4;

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
