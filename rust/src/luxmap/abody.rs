#![allow(clippy::missing_safety_doc)]

use super::a7_area::{self as k, A7Area, Pod};
use super::a7_ffi::Ctx;
use super::a7_shell::V;
use super::ashell::{setup, with_vt};
use super::aupd::{aop, body_at, host};
use super::mhost::{A, S, op};
use crate::luxsave::layout_ar as lay;
use crate::types::{Matrixf, Vector3f};
use std::ffi::c_void;

pub const NEW: i32 = 0;
pub const BODY: i32 = 1;
pub const ADD: i32 = 3;
pub const DESTROY: i32 = 5;
pub const MOVE: i32 = 6;
pub const ROPE_TYPE: i32 = -1;
const ENTITY_PROP: i32 = 0;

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
    if area_type == ROPE_TYPE {
        let [x, y, z] = [at.mtx.m[0][3], at.mtx.m[1][3], at.mtx.m[2][3]];
        with_vt(shell, loader, world, |v| unsafe {
            (*a).load_rope(Vector3f { x, y, z }, v)
        });
    } else {
        create_body(shell, at);
        unsafe {
            (*a).base.size = at.size;
            (*a).base.mtx = at.mtx;
        }
        with_vt(shell, loader, world, |v| unsafe { (*a).load_vars(v) });
    }
    area_op(ADD, |x| x.p[0] = shell);
    host(aop::SET_ACTIVE, |x| {
        x.p[0] = shell;
        x.i[0] = i32::from(active);
    });
    unsafe { setup(a, shell) };
}

fn create_body(shell: usize, at: &Placement) {
    area_op(BODY, |x| {
        x.p[..2].copy_from_slice(&[shell, at.world]);
        x.f[..3].copy_from_slice(&[at.size.x, at.size.y, at.size.z]);
        x.m.copy_from_slice(at.mtx.m.as_flattened());
    });
}

pub unsafe fn respawn(a: *mut A7Area, shell: usize, world: usize, active: bool) {
    let (size, mtx) = unsafe { ((*a).base.size, (*a).base.mtx) };
    create_body(shell, &Placement { world, size, mtx });
    unsafe { ohpl_a7_area_set_active(a, active) };
    unsafe { setup(a, shell) };
}

pub unsafe fn load_area(a: *mut A7Area, data: *const u8, shell: usize, world: usize, v: &V) {
    unsafe {
        if !matches!((*a).pod, Pod::Rope(_)) {
            let d = &*data.cast::<lay::iLuxArea_SaveData>();
            (*a).load_base(d);
            respawn(a, shell, world, d.mbActive != 0);
        }
        (*a).load(data, v);
    }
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
        pod: std::ptr::null_mut(),
        body: std::ptr::null_mut(),
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_a7_area_close(m: *mut Ctx, a: *mut A7Area, shell: *mut c_void) {
    unsafe { close(m, a, shell as usize) };
}

fn prop_body(entity: usize, index: i32) -> usize {
    if entity == 0 || host(op::ENT_KIND, |x| x.p[0] = entity).i[0] != ENTITY_PROP {
        return 0;
    }
    let count = host(op::COLLIDER, |x| x.p[0] = entity).i[0];
    if !(0..count).contains(&index) {
        return 0;
    }
    host(op::COLLIDER, |x| {
        x.p[0] = entity;
        x.i[..2].copy_from_slice(&[1, index]);
    })
    .r
}

pub unsafe fn attach_to_body(a: *mut A7Area, ctx: *mut Ctx, prop: &[u8], index: i32) {
    let entity = unsafe { (*ctx).map.find_name(prop) };
    let parent = prop_body(entity, index);
    let s = unsafe { &mut *a };
    s.parent_body = parent;
    if parent == 0 {
        s.prop_name.clear();
        return;
    }
    s.prop_name = prop.to_vec();
    s.base.body_id = index;
    s.attach(
        body_at(s.body).world_position(),
        body_at(parent).world_position(),
    );
}

pub unsafe fn attach_entity(entity: usize, prop: &[u8], index: i32) {
    let r = host(aop::DUMP_AREA, |x| x.p[0] = entity);
    unsafe { attach_to_body(r.p[2] as *mut A7Area, r.p[3] as *mut Ctx, prop, index) };
}

pub unsafe fn follow_parent(a: *mut A7Area) {
    let s = unsafe { &*a };
    if s.parent_body == 0 {
        return;
    }
    let step = s.follow(
        body_at(s.parent_body).world_position(),
        body_at(s.body).world_position(),
    );
    let body = s.body;
    area_op(MOVE, |x| {
        x.p[1] = body;
        x.f[..3].copy_from_slice(&[step.x, step.y, step.z]);
    });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_a7_area_reattach(a: *mut A7Area, ctx: *mut Ctx) {
    let s = unsafe { &*a };
    if s.prop_name.is_empty() {
        return;
    }
    let (prop, index, offset) = (s.prop_name.clone(), s.base.body_id, s.base.rel_offset);
    unsafe {
        attach_to_body(a, ctx, &prop, index);
        (*a).base.rel_offset = offset;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_a7_area_set_active(a: *mut A7Area, active: bool) {
    let body = unsafe { (*a).body };
    if body != 0 {
        body_at(body).ent().set_active(active);
    }
}
