use super::body::Body;
use crate::backend::newton::joint as nj;
use crate::backend::newton::reg::{self, JointKind};
use crate::math::{matrix_mul, matrix_mul_vec};
use crate::physics::pid::{Pid, Pid3};
use crate::types::{Matrixf, Vector3f};

const MS_OFFSET: usize = 8;
const RUST_OFFSET: usize = 256;

#[repr(C)]
pub struct JointPod {
    pub shell: u64,
    pub parent: usize,
    pub child: usize,
    pub world: usize,
    pub sound: usize,
    pub callback: usize,
    pub user_data: usize,
    pub matrices: [Matrixf; 4],
    pub pin_dir: Vector3f,
    pub pivot: Vector3f,
    pub start_pivot: Vector3f,
    pub local_pivot: Vector3f,
    pub local_pin_dir: Vector3f,
    pub start_pin_dir: Vector3f,
    pub move_floats: [f32; 9],
    pub break_force: f32,
    pub limit_auto_sleep_dist: f32,
    pub ints: [i32; 6],
    pub sticky_min: bool,
    pub sticky_max: bool,
    pub allow_position_reset: bool,
    pub position_reset_pending: bool,
    pub breakable: bool,
    pub broken: bool,
    pub limit_auto_sleep: bool,
    pub has_collided: bool,
    pub auto_delete_callback: bool,
}

const _: () = assert!(std::mem::size_of::<JointPod>() == 464);

#[derive(Clone, Copy)]
pub struct Joint(usize);

impl Joint {
    pub unsafe fn from_joint(joint: usize) -> Joint {
        Joint(joint)
    }

    pub fn joint(self) -> usize {
        self.0
    }

    fn pod<'a>(self) -> &'a mut JointPod {
        unsafe { &mut **((self.0 + MS_OFFSET) as *const *mut JointPod) }
    }

    fn handle(self) -> u64 {
        unsafe { *((self.0 + RUST_OFFSET) as *const u64) }
    }

    fn kind(self) -> Option<JointKind> {
        reg::joint(self.handle()).map(|(_, r)| r.kind)
    }

    pub fn is_hinge(self) -> bool {
        matches!(self.kind(), Some(JointKind::Hinge))
    }

    pub fn is_slider(self) -> bool {
        matches!(self.kind(), Some(JointKind::Slider))
    }

    pub fn parent_body(self) -> Option<Body> {
        body_of(self.pod().parent)
    }

    pub fn child_body(self) -> Option<Body> {
        body_of(self.pod().child)
    }

    pub fn pivot(self) -> Vector3f {
        self.pod().pivot
    }

    pub fn pin_dir(self) -> Vector3f {
        self.pod().pin_dir
    }

    pub fn min(self) -> f32 {
        nj::ohpl_ntj_min(self.handle())
    }

    pub fn max(self) -> f32 {
        nj::ohpl_ntj_max(self.handle())
    }

    pub fn set_min(self, v: f32) {
        nj::ohpl_ntj_set_min(self.handle(), v);
    }

    pub fn set_max(self, v: f32) {
        nj::ohpl_ntj_set_max(self.handle(), v);
    }

    pub fn angle(self) -> f32 {
        nj::ohpl_ntj_hinge_angle(self.handle())
    }

    pub fn distance(self) -> f32 {
        nj::ohpl_ntj_axis(self.handle(), 0)
    }

    pub fn sticky_min(self) -> bool {
        self.pod().sticky_min
    }

    pub fn sticky_max(self) -> bool {
        self.pod().sticky_max
    }

    pub fn set_sticky(self, on: bool) {
        let p = self.pod();
        p.sticky_min = on;
        p.sticky_max = on;
    }

    pub fn breakable(self) -> bool {
        self.pod().breakable
    }

    pub fn set_breakable(self, on: bool) {
        self.pod().breakable = on;
    }

    pub fn broken(self) -> bool {
        self.pod().broken
    }

    pub fn break_force(self) -> f32 {
        self.pod().break_force
    }

    pub fn set_break_force(self, v: f32) {
        self.pod().break_force = v;
    }

    pub fn break_now(self) {
        let p = self.pod();
        p.broken = true;
        p.breakable = true;
    }
}

fn body_of(entity: usize) -> Option<Body> {
    (entity != 0).then(|| unsafe { Body::from_entity(entity) })
}

#[cfg(not(test))]
mod nt {
    use crate::backend::newton::body as nb;
    use crate::physics::shell::BodyState;
    use crate::types::Vector3f;

    pub fn omega(s: &BodyState) -> Vector3f {
        let mut v = Vector3f::default();
        unsafe { nb::ohpl_ntb_omega(s.rust, &mut v) };
        v
    }

    pub fn inertia(s: &BodyState) -> Vector3f {
        let mut v = Vector3f::default();
        unsafe { nb::ohpl_ntb_inertia(s.rust, &mut v) };
        v
    }

    pub fn add_force(s: &BodyState, f: Vector3f) {
        unsafe { nb::ohpl_ntb_add_force(s.rust, &f) };
    }

    pub fn add_torque(s: &BodyState, t: Vector3f) {
        unsafe { nb::ohpl_ntb_add_torque(s.rust, &t) };
    }
}

#[cfg(test)]
mod nt {
    use crate::physics::shell::BodyState;
    use crate::types::Vector3f;
    use std::cell::RefCell;

    thread_local! {
        pub static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    pub fn take() -> Vec<String> {
        LOG.with(|l| std::mem::take(&mut *l.borrow_mut()))
    }

    pub fn omega(_: &BodyState) -> Vector3f {
        Vector3f::default()
    }

    pub fn inertia(_: &BodyState) -> Vector3f {
        Vector3f {
            x: 2.0,
            y: 3.0,
            z: 4.0,
        }
    }

    pub fn add_force(_: &BodyState, f: Vector3f) {
        LOG.with(|l| {
            l.borrow_mut()
                .push(format!("force {} {} {}", f.x, f.y, f.z))
        });
    }

    pub fn add_torque(_: &BodyState, t: Vector3f) {
        LOG.with(|l| {
            l.borrow_mut()
                .push(format!("torque {} {} {}", t.x, t.y, t.z))
        });
    }
}

fn transposed(m: &Matrixf) -> Matrixf {
    let mut out = Matrixf::default();
    for (i, row) in out.m.iter_mut().enumerate() {
        for (j, e) in row.iter_mut().enumerate() {
            *e = m.m.get(j).and_then(|r| r.get(i)).copied().unwrap_or(0.0);
        }
    }
    out
}

impl Body {
    pub fn angular_velocity(self) -> Vector3f {
        nt::omega(self.state())
    }

    pub fn inertia_vector(self) -> Vector3f {
        nt::inertia(self.state())
    }

    pub fn inertia_matrix(self) -> Matrixf {
        let i = self.inertia_vector();
        let local = self.local_matrix();
        let mut rot = Matrixf::default();
        for (dst, src) in rot.m.iter_mut().zip(local.m.iter()).take(3) {
            for (d, s) in dst.iter_mut().zip(src.iter()).take(3) {
                *d = *s;
            }
        }
        rot.m[3][3] = 1.0;
        let mut diag = Matrixf::default();
        diag.m[0][0] = i.x;
        diag.m[1][1] = i.y;
        diag.m[2][2] = i.z;
        diag.m[3][3] = 1.0;
        matrix_mul(&matrix_mul(&rot, &diag), &transposed(&rot))
    }

    pub fn add_force(self, f: Vector3f) {
        nt::add_force(self.state(), f);
        self.enable();
    }

    pub fn add_torque(self, t: Vector3f) {
        nt::add_torque(self.state(), t);
        self.enable();
    }
}

pub fn pid_torque(body: Body, pid: &mut Pid3, error: Vector3f, dt: f32) {
    let t = pid.output(error, dt);
    body.add_torque(matrix_mul_vec(&body.inertia_matrix(), t));
}

pub fn pid_force(body: Body, pid: &mut Pid, error: f32, dt: f32, dir: Vector3f) {
    let size = pid.output(error, dt) * body.mass();
    body.add_force(Vector3f {
        x: dir.x * size,
        y: dir.y * size,
        z: dir.z * size,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine_api::tests::fake_body;

    fn fake_joint(parent: usize, child: usize) -> usize {
        let pod: &'static mut JointPod = Box::leak(Box::new(unsafe { std::mem::zeroed() }));
        pod.parent = parent;
        pod.child = child;
        pod.pivot = Vector3f {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        };
        let mem: &'static mut [usize; 33] = Box::leak(Box::new([0; 33]));
        mem[1] = std::ptr::from_mut(pod) as usize;
        std::ptr::from_mut(mem) as usize
    }

    #[test]
    fn joint_reads_its_pod() {
        let child = fake_body("child");
        let j = unsafe { Joint::from_joint(fake_joint(0, child)) };
        assert!(j.parent_body().is_none());
        assert_eq!(j.child_body().map(|b| b.entity()), Some(child));
        assert_eq!(j.pivot().y, 2.0);
        assert!(!j.is_hinge() && !j.is_slider());
    }

    #[test]
    fn sticky_and_break_flags_write_the_pod() {
        let j = unsafe { Joint::from_joint(fake_joint(0, 0)) };
        j.set_sticky(true);
        assert!(j.sticky_min() && j.sticky_max());
        j.set_sticky(false);
        assert!(!j.sticky_min() && !j.sticky_max());
        assert!(!j.broken() && !j.breakable());
        j.break_now();
        assert!(j.broken() && j.breakable());
        j.set_break_force(9.0);
        assert_eq!(j.break_force(), 9.0);
    }

    #[test]
    fn pid_drives_use_the_body_inertia_and_mass() {
        let b = unsafe { Body::from_entity(fake_body("b")) };
        let _ = nt::take();
        let mut pid = Pid3::new(2);
        pid.p = 1.0;
        pid_torque(
            b,
            &mut pid,
            Vector3f {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            0.1,
        );
        let log = nt::take();
        assert_eq!(log.len(), 1);
        assert!(log[0].starts_with("torque 2"));
    }
}
