use super::hw::{HingeHw, with_hw};
use super::{Kind, PropRs, rw, snk};
use crate::engine_api::joint::Joint;
use crate::luxprop::ffi::Sink;
use crate::luxprop::ops::Pod;
use crate::luxprop::{lever, multislider, wheel};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_joint_setup(
    p: *mut PropRs,
    joint: usize,
    sink: *const Sink,
) -> bool {
    let me = rw(p);
    let j = unsafe { Joint::from_joint(joint) };
    let Some(child) = j.child_body() else {
        return false;
    };
    let h = HingeHw { joint: j, child };
    match &mut me.kind {
        Kind::Multi(pa, st, states) => {
            if !j.is_slider() {
                return false;
            }
            me.hw.slider = Some(h);
            st.default_min_dist = j.min();
            st.default_max_dist = j.max();
            *states = multislider::compute_states(j.min(), j.max(), pa.num_of_states);
            true
        }
        Kind::Lever(pa, st) => {
            if !j.is_hinge() {
                return false;
            }
            me.hw.hinges = vec![h];
            if pa.auto_move_to_angle {
                child.set_gravity(false);
            }
            let (pa, st) = (Pod::new(pa), Pod::new(st));
            let view = me.hw.view();
            with_hw(snk(sink), &view, |ops| {
                lever::setup(st.m(), pa.r(), j.min(), j.max(), ops);
            });
            true
        }
        Kind::Wheel(pa, _) => {
            if !j.is_hinge() {
                return false;
            }
            me.hw.hinges = vec![h];
            child.set_gravity(false);
            let pa = Pod::new(pa);
            let view = me.hw.view();
            with_hw(snk(sink), &view, |ops| wheel::setup(pa.r(), ops));
            true
        }
        _ => false,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_joint_body(p: *mut PropRs) -> usize {
    let hw = &rw(p).hw;
    hw.hinges
        .first()
        .or(hw.slider.as_ref())
        .map_or(0, |h| h.child.entity())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_prs_pid_reset(p: *mut PropRs, auto_move: bool) {
    let hw = &rw(p).hw;
    let mut pids = hw.pids.borrow_mut();
    if auto_move {
        pids.auto.reset();
    } else {
        pids.rot.reset();
    }
}
