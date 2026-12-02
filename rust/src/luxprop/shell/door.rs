use super::hw::{HingeHw, HwProbe, View, with_hw};
use super::{Kind, PropRs, rw, snk};
use crate::engine_api::{body::Body, joint::Joint};
use crate::luxprop::ffi::Sink;
use crate::luxprop::ops::{Pod, sl};
use crate::luxprop::swingdoor::{self, DoorJoint, DoorParams, DoorState, Env};

struct Ctx {
    pa: Pod<DoorParams>,
    st: Pod<DoorState>,
    joints: Vec<DoorJoint>,
    view: View,
}

fn ctx(p: *mut PropRs) -> Option<Ctx> {
    let me = rw(p);
    match &mut me.kind {
        Kind::SwingDoor(pa, st, joints) => Some(Ctx {
            pa: Pod::new(pa),
            st: Pod::new(st),
            joints: joints.clone(),
            view: me.hw.view(),
        }),
        _ => None,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_setup(
    p: *mut PropRs,
    joints: *const usize,
    nj: i32,
    bodies: *const usize,
    nb: i32,
) {
    let me = rw(p);
    let Kind::SwingDoor(_, _, list) = &mut me.kind else {
        return;
    };
    me.hw.hinges.clear();
    list.clear();
    for &j in sl(joints, nj) {
        let joint = unsafe { Joint::from_joint(j) };
        let Some(child) = joint.child_body().filter(|_| joint.is_hinge()) else {
            continue;
        };
        joint.set_sticky(true);
        list.push(DoorJoint {
            max_angle: joint.max(),
            min_angle: joint.min(),
        });
        me.hw.hinges.push(HingeHw { joint, child });
    }
    me.hw.bodies = sl(bodies, nb)
        .iter()
        .map(|&b| unsafe { Body::from_entity(b) })
        .collect();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_can_interact(
    p: *mut PropRs,
    mass: f32,
    in_sticky_area: bool,
) -> bool {
    match &rw(p).kind {
        Kind::SwingDoor(pa, ..) => swingdoor::can_interact(pa, mass, in_sticky_area),
        _ => false,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_owns_body(p: *mut PropRs, body: usize) -> bool {
    rw(p).hw.hinges.iter().any(|h| h.child.entity() == body)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_load_instance(
    p: *mut PropRs,
    v: *const crate::luxprop::ffi::VarsRef,
    n_joints: i32,
    sink: *const Sink,
) {
    let Some(c) = ctx(p) else { return };
    let vars = unsafe { &*v };
    let mut probe = HwProbe(&c.view);
    with_hw(snk(sink), &c.view, |ops| {
        let e = Env {
            joints: &c.joints,
            n_joints,
        };
        swingdoor::load_instance(vars, c.st.m(), &e, &mut probe, ops);
    });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_interact(
    p: *mut PropRs,
    n_joints: i32,
    show_hints: bool,
    sink: *const Sink,
) -> bool {
    let Some(c) = ctx(p) else { return false };
    with_hw(snk(sink), &c.view, |ops| {
        let e = Env {
            joints: &c.joints,
            n_joints,
        };
        swingdoor::on_interact(c.st.m(), &e, show_hints, ops)
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_update(
    p: *mut PropRs,
    n_joints: i32,
    dt: f32,
    interacted: bool,
    sink: *const Sink,
) {
    let Some(c) = ctx(p) else { return };
    let mut probe = HwProbe(&c.view);
    with_hw(snk(sink), &c.view, |ops| {
        let e = Env {
            joints: &c.joints,
            n_joints,
        };
        swingdoor::update(c.st.m(), &e, dt, interacted, &mut probe, ops);
    });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_reset(p: *mut PropRs, n_joints: i32, sink: *const Sink) {
    let Some(c) = ctx(p) else { return };
    let mut probe = HwProbe(&c.view);
    with_hw(snk(sink), &c.view, |ops| {
        let e = Env {
            joints: &c.joints,
            n_joints,
        };
        swingdoor::reset(c.st, &e, &mut probe, ops);
    });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_health(
    p: *mut PropRs,
    health: f32,
    has_main: bool,
    sink: *const Sink,
) {
    let Some(c) = ctx(p) else { return };
    with_hw(snk(sink), &c.view, |ops| {
        swingdoor::on_health_change(c.st, c.pa.r(), health, has_main, ops);
    });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_set_closed(
    p: *mut PropRs,
    n_joints: i32,
    closed: bool,
    effects: bool,
    sink: *const Sink,
) {
    let Some(c) = ctx(p) else { return };
    with_hw(snk(sink), &c.view, |ops| {
        let e = Env {
            joints: &c.joints,
            n_joints,
        };
        swingdoor::set_closed(c.st.m(), &e, closed, effects, ops);
    });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_state(p: *mut PropRs) -> i32 {
    let Some(c) = ctx(p) else { return 0 };
    let n = i32::try_from(c.joints.len()).unwrap_or(0);
    let e = Env {
        joints: &c.joints,
        n_joints: n,
    };
    swingdoor::door_state(&e, &mut HwProbe(&c.view))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_set_locked(
    p: *mut PropRs,
    n_joints: i32,
    locked: bool,
    effects: bool,
    sink: *const Sink,
) {
    let Some(c) = ctx(p) else { return };
    with_hw(snk(sink), &c.view, |ops| {
        let e = Env {
            joints: &c.joints,
            n_joints,
        };
        swingdoor::set_locked(c.st.m(), &e, locked, effects, ops);
    });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_damage_level(p: *mut PropRs, level: i32, sink: *const Sink) {
    let Some(c) = ctx(p) else { return };
    with_hw(snk(sink), &c.view, |ops| {
        swingdoor::set_damage_level(c.st.m(), level, ops);
    });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_conn(
    p: *mut PropRs,
    n_joints: i32,
    state: i32,
    sink: *const Sink,
) {
    let Some(c) = ctx(p) else { return };
    with_hw(snk(sink), &c.view, |ops| {
        let e = Env {
            joints: &c.joints,
            n_joints,
        };
        swingdoor::on_connection_state(c.st.m(), &e, state, ops);
    });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_open_amount(
    p: *mut PropRs,
    n_joints: i32,
    open: f32,
    duration: f32,
    towards_max: bool,
    sink: *const Sink,
) {
    let Some(c) = ctx(p) else { return };
    let mut probe = HwProbe(&c.view);
    with_hw(snk(sink), &c.view, |ops| {
        let e = Env {
            joints: &c.joints,
            n_joints,
        };
        swingdoor::set_open_amount(c.st.m(), &e, open, duration, towards_max, &mut probe, ops);
    });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_physics(
    p: *mut PropRs,
    n_joints: i32,
    open: f32,
    towards_max: bool,
    apply_always: bool,
    sink: *const Sink,
) {
    let Some(c) = ctx(p) else { return };
    let mut probe = HwProbe(&c.view);
    with_hw(snk(sink), &c.view, |ops| {
        let e = Env {
            joints: &c.joints,
            n_joints,
        };
        swingdoor::setup_physics(
            c.st.m(),
            &e,
            open,
            towards_max,
            apply_always,
            &mut probe,
            ops,
        );
    });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_break_impulse(p: *mut PropRs) -> f32 {
    match &rw(p).kind {
        Kind::SwingDoor(pa, ..) => pa.break_impulse,
        _ => 0.0,
    }
}

pub const GET_LOCKED: i32 = 0;
pub const GET_CLOSED: i32 = 1;
pub const GET_BROKEN: i32 = 2;
pub const GET_MESH: i32 = 3;
pub const GET_AUTO_CLOSE_OFF: i32 = 4;
pub const GET_BROKEN_ID: i32 = 5;
pub const GET_UPDATING: i32 = 6;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_get(p: *mut PropRs, which: i32) -> i32 {
    let Kind::SwingDoor(_, st, _) = &rw(p).kind else {
        return 0;
    };
    match which {
        GET_LOCKED => i32::from(st.locked),
        GET_CLOSED => i32::from(st.closed),
        GET_BROKEN => i32::from(st.broken),
        GET_MESH => st.current_mesh_entity,
        GET_AUTO_CLOSE_OFF => i32::from(st.disable_auto_close),
        GET_BROKEN_ID => st.broken_entity_id,
        GET_UPDATING => i32::from(st.is_updating_open_amount),
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_sd_set(p: *mut PropRs, which: i32, v: i32) {
    let Kind::SwingDoor(_, st, _) = &mut rw(p).kind else {
        return;
    };
    match which {
        GET_LOCKED => st.locked = v != 0,
        GET_AUTO_CLOSE_OFF => st.disable_auto_close = v != 0,
        GET_BROKEN_ID => st.broken_entity_id = v,
        _ => {}
    }
}
