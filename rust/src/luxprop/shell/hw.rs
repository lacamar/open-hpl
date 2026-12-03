use crate::engine_api::joint::{pid_force, pid_torque};
use crate::engine_api::{body::Body, joint::Joint, light::Light};
use crate::luxprop::ffi::Sink;
use crate::luxprop::ops::{Hinge, Op, Ops, Probe, Slider, op};
use crate::math::v3;
use crate::physics::pid::{Pid, Pid3};
use crate::types::{Color, Vector3f};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Copy)]
pub(super) struct HingeHw {
    pub joint: Joint,
    pub child: Body,
}

#[derive(Default)]
pub(super) struct Pids {
    pub rot: Pid3,
    pub auto: Pid,
}

#[derive(Default)]
pub(super) struct Hw {
    pub hinges: Vec<HingeHw>,
    pub slider: Option<HingeHw>,
    pub pids: Rc<RefCell<Pids>>,
    pub bodies: Vec<Body>,
    pub lights: Vec<Light>,
    pub on_color: Color,
    pub base: usize,
    pub conn: usize,
}

#[derive(Clone, Default)]
pub(super) struct View {
    pub hinges: Vec<HingeHw>,
    pub slider: Option<HingeHw>,
    pub pids: Rc<RefCell<Pids>>,
    pub bodies: Vec<Body>,
}

impl Hw {
    pub fn view(&self) -> View {
        View {
            hinges: self.hinges.clone(),
            slider: self.slider,
            pids: Rc::clone(&self.pids),
            bodies: self.bodies.clone(),
        }
    }
}

impl View {
    fn hinge(&self, i: i32) -> Option<HingeHw> {
        self.hinges.get(usize::try_from(i).ok()?).copied()
    }

    fn joint_body(&self) -> Option<Body> {
        self.hinges
            .first()
            .or(self.slider.as_ref())
            .map(|h| h.child)
    }

    fn apply(&self, o: &Op, fwd: &mut dyn FnMut(&Op)) -> bool {
        match o.code {
            op::BODY_ANG_VEL => {
                if let Some(b) = self.joint_body() {
                    b.set_angular_velocity(o.v);
                }
            }
            op::PID_RESET => self.pids.borrow_mut().rot.reset(),
            op::PID_TORQUE => {
                if let Some(b) = self.joint_body() {
                    pid_torque(b, &mut self.pids.borrow_mut().rot, o.v, o.f[0]);
                }
            }
            op::SLIDER_MIN => {
                if let Some(s) = self.slider {
                    s.joint.set_min(o.f[0]);
                }
            }
            op::SLIDER_MAX => {
                if let Some(s) = self.slider {
                    s.joint.set_max(o.f[0]);
                }
            }
            op::SLIDER_WAKE => {
                if let Some(s) = self.slider {
                    s.child.enable();
                }
            }
            op::SLIDER_FORCE => {
                if let Some(s) = self.slider {
                    pid_force(
                        s.child,
                        &mut self.pids.borrow_mut().auto,
                        o.f[0],
                        o.f[1],
                        o.v,
                    );
                }
            }
            op::LIMIT_SOUND => {
                let pivot = self
                    .hinges
                    .first()
                    .map_or_else(Vector3f::default, |h| h.joint.pivot());
                fwd(&Op { v: pivot, ..*o });
            }
            op::CHANGE_SOUND => {
                let at = self
                    .joint_body()
                    .map_or_else(Vector3f::default, |b| b.local_position());
                fwd(&Op { v: at, ..*o });
            }
            op::HINGE_MIN => {
                if let Some(h) = self.hinge(o.i) {
                    h.joint.set_min(o.f[0]);
                }
            }
            op::HINGE_MAX => {
                if let Some(h) = self.hinge(o.i) {
                    h.joint.set_max(o.f[0]);
                }
            }
            op::HINGE_STICKY => {
                if let Some(h) = self.hinge(o.i) {
                    h.joint.set_sticky(o.j != 0);
                }
            }
            op::BODIES_WAKE => {
                for b in &self.bodies {
                    b.add_force(v3(1.0, 1.0, 1.0));
                }
            }
            op::DOOR_BODY_MATRIX => {
                if let Some(h) = self.hinge(o.i) {
                    h.child.set_matrix(&o.m);
                }
            }
            op::BODY_ZERO_VEL => {
                if let Some(h) = self.hinge(o.i) {
                    h.child.set_angular_velocity(Vector3f::default());
                    h.child.set_linear_velocity(Vector3f::default());
                }
            }
            _ => return false,
        }
        true
    }
}

pub(super) fn with_hw<R>(sink: &Sink, view: &View, f: impl FnOnce(&mut Ops) -> R) -> R {
    let (ctx, push) = (sink.ctx, sink.push);
    let mut out = |o: &Op| unsafe { push(ctx, o) };
    let mut fwd = |o: &Op| {
        if !view.apply(o, &mut out) {
            out(o);
        }
    };
    f(&mut Ops(&mut fwd))
}

pub(super) struct HwProbe<'a>(pub &'a View);

impl Probe for HwProbe<'_> {
    fn move_push(&mut self, _: Vector3f) -> Vector3f {
        Vector3f::default()
    }

    fn outside_collides(&mut self, _: i32) -> bool {
        false
    }

    fn insanity_in_fov(&mut self) -> bool {
        false
    }

    fn hinge(&mut self, i: i32) -> Hinge {
        self.0.hinge(i).map_or_else(Hinge::default, |h| Hinge {
            angle: h.joint.angle(),
            min_angle: h.joint.min(),
            max_angle: h.joint.max(),
            pin_dir: h.joint.pin_dir(),
            pivot: h.joint.pivot(),
            child: h.child.local_matrix(),
            child_ang_vel: h.child.angular_velocity(),
        })
    }

    fn slider(&mut self) -> Slider {
        self.0.slider.map_or_else(Slider::default, |s| Slider {
            distance: s.joint.distance(),
            pin_dir: s.joint.pin_dir(),
            child_lin_vel: s.child.linear_velocity(),
            child_mass: s.child.mass(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::c_void;

    unsafe extern "C" fn push(ctx: *mut c_void, o: *const Op) {
        unsafe { (*ctx.cast::<Vec<Op>>()).push(*o) }
    }

    fn run(view: &View, ops: &[Op]) -> Vec<Op> {
        let mut out: Vec<Op> = Vec::new();
        let sink = Sink {
            ctx: std::ptr::from_mut(&mut out).cast(),
            push,
        };
        with_hw(&sink, view, |o| {
            for op in ops {
                o.push(*op);
            }
        });
        out
    }

    #[test]
    fn engine_ops_are_applied_and_the_rest_forwarded_in_order() {
        let view = View::default();
        let ops = [
            Op::new(op::HINGE_MAX).i(0).f(1.0),
            Op::new(op::PLAY_SOUND).i(3),
            Op::new(op::HINGE_STICKY).i(0).j(1),
            Op::new(op::BODIES_WAKE),
            Op::new(op::DOOR_DAMAGE_LEVEL).i(2),
        ];
        let out = run(&view, &ops);
        let codes: Vec<i32> = out.iter().map(|o| o.code).collect();
        assert_eq!(codes, [op::PLAY_SOUND, op::DOOR_DAMAGE_LEVEL]);
    }

    #[test]
    fn sound_ops_carry_the_joint_position_when_known() {
        let view = View::default();
        let out = run(&view, &[Op::new(op::LIMIT_SOUND).i(1).j(1)]);
        assert_eq!(out.len(), 1);
        assert_eq!(
            out.first().map(|o| (o.code, o.i, o.j)),
            Some((op::LIMIT_SOUND, 1, 1))
        );
    }

    #[test]
    fn pid_ops_without_a_joint_are_swallowed() {
        let view = View::default();
        view.pids.borrow_mut().rot = Pid3::new(2);
        let out = run(&view, &[Op::new(op::PID_RESET), Op::new(op::PID_TORQUE)]);
        assert!(out.is_empty());
    }
}
