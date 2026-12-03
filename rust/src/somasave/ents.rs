#![allow(
    clippy::missing_safety_doc,
    reason = "every pointer is a live engine object or record array from the host"
)]

use super::rec::{Anim, Body, Str};
use crate::engine_api::body::Body as EngineBody;
use crate::engine_api::mesh::{AnimState, Mesh};
use crate::ffi::{slice, slice_mut};
use crate::types::Matrixf;
use std::ffi::c_void;

const FIRST_ACTIVE_VERSION: i32 = 5;
const FIRST_STATIC_FIX_VERSION: i32 = 17;

fn flat(m: &Matrixf) -> [f32; 16] {
    let mut out = [0.0; 16];
    out.iter_mut()
        .zip(m.m.as_flattened())
        .for_each(|(d, s)| *d = *s);
    out
}

fn matrix(a: &[f32; 16]) -> Matrixf {
    let mut m = Matrixf::default();
    m.m.as_flattened_mut()
        .iter_mut()
        .zip(a)
        .for_each(|(d, s)| *d = *s);
    m
}

#[repr(C)]
pub struct OhplGs4BodyOps {
    pub ctx: *mut c_void,
    pub set_static_physics: unsafe extern "C" fn(*mut c_void),
    pub make_dynamic_if_static: unsafe extern "C" fn(*mut c_void),
}

fn gather_body(b: EngineBody) -> Body {
    Body {
        mtx: flat(&b.ent().world_matrix()),
        mass: b.mass(),
        active: b.active(),
        gravity: b.gravity(),
    }
}

fn apply_body(b: EngineBody, r: &Body, version: i32, ops: &OhplGs4BodyOps) {
    let m = matrix(&r.mtx);
    if r.mass >= 0.0 {
        if version < FIRST_STATIC_FIX_VERSION && r.mass == 0.0 && b.mass() > 0.0 {
            unsafe { (ops.set_static_physics)(ops.ctx) };
        }
        b.set_mass(r.mass);
        b.set_gravity(r.gravity);
    }
    if m != b.local_matrix() {
        unsafe { (ops.make_dynamic_if_static)(ops.ctx) };
    }
    b.set_matrix(&m);
    if version >= FIRST_ACTIVE_VERSION {
        b.ent().set_active(r.active);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_gs4_gather_bodies(bodies: *const usize, n: usize, out: *mut Body) {
    let (bodies, out) = unsafe { (slice(bodies, n), slice_mut(out, n)) };
    for (o, &b) in out.iter_mut().zip(bodies) {
        *o = gather_body(unsafe { EngineBody::from_entity(b) });
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_gs4_apply_bodies(
    bodies: *const usize,
    nb: usize,
    recs: *const Body,
    nr: usize,
    version: i32,
    ops: *const OhplGs4BodyOps,
) {
    let (bodies, recs) = unsafe { (slice(bodies, nb), slice(recs, nr)) };
    let Some(ops) = (unsafe { ops.as_ref() }) else {
        return;
    };
    for (r, &b) in recs.iter().zip(bodies) {
        apply_body(unsafe { EngineBody::from_entity(b) }, r, version, ops);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_gs4_anim_count(mesh: usize) -> usize {
    unsafe { Mesh::from_entity(mesh) }.map_or(0, Mesh::anim_count)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_gs4_gather_anims(mesh: usize, out: *mut Anim) {
    let Some(mesh) = (unsafe { Mesh::from_entity(mesh) }) else {
        return;
    };
    let out = unsafe { slice_mut(out, mesh.anim_count()) };
    for (i, o) in out.iter_mut().enumerate() {
        let s = mesh.anim(i);
        *o = Anim {
            name: Str::new(mesh.anim_name(i)),
            time: s.map_or(0.0, |s| s.time),
            weight: s.map_or(0.0, |s| s.weight),
            speed: s.map_or(0.0, |s| s.speed),
            fade: s.map_or(0.0, |s| s.fade),
            active: s.is_some_and(|s| s.active),
            looping: s.is_some_and(|s| s.looping),
            paused: s.is_some_and(|s| s.paused),
        };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_gs4_apply_anims(mesh: usize, anims: *const Anim, n: usize) {
    let Some(mesh) = (unsafe { Mesh::from_entity(mesh) }) else {
        return;
    };
    for a in unsafe { slice(anims, n) } {
        let Some(i) = mesh.anim_index(a.name.get()) else {
            continue;
        };
        mesh.set_anim(
            i,
            &AnimState {
                time: a.time,
                weight: a.weight,
                speed: a.speed,
                fade: a.fade,
                active: a.active,
                looping: a.looping,
                paused: a.paused,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_flattens_row_major_and_back() {
        let a: [f32; 16] = std::array::from_fn(|i| i as f32 * 0.5);
        assert_eq!(flat(&matrix(&a)), a);
        assert_eq!(matrix(&a).m[1][2], 3.0);
    }

    #[test]
    fn anim_state_round_trips_through_the_core() {
        let mut core = crate::scene::animstate::AnimCore::new(2.0);
        let s = AnimState {
            time: 1.5,
            weight: 0.25,
            speed: 0.5,
            fade: -0.5,
            active: true,
            looping: true,
            paused: false,
        };
        crate::engine_api::mesh::write_for_test(&s, &mut core);
        assert_eq!(core.speed_dest, 0.5);
        assert_eq!(crate::engine_api::mesh::read_for_test(&core), s);
    }
}
