use super::ent::Ent;
use crate::backend::newton::body as nb;
use crate::backend::newton::reg::Buoy;
use crate::math::{Planef, matrix_mul_vec};
use crate::physics::body::{lever_arm, point_velocity};
use crate::physics::shell::BodyState;
use crate::types::{Matrixf, Vector3f};

const NAME_OFFSET: usize = 16;

#[cfg(not(test))]
mod nt {
    use crate::backend::newton::body as nb;
    use crate::physics::shell::{self, BodyState};
    use crate::physics::{cxx_body, cxx_newton};
    use crate::types::{Matrixf, Vector3f};

    pub fn velocity(s: &BodyState) -> Vector3f {
        let mut v = Vector3f::default();
        unsafe { nb::ohpl_ntb_velocity(s.rust, &mut v) };
        v
    }

    pub fn set_velocity(s: &BodyState, v: Vector3f) {
        unsafe { nb::ohpl_ntb_set_velocity(s.rust, &v) };
    }

    pub fn omega(s: &BodyState) -> Vector3f {
        let mut v = Vector3f::default();
        unsafe { nb::ohpl_ntb_omega(s.rust, &mut v) };
        v
    }

    pub fn mass(s: &BodyState) -> f32 {
        nb::ohpl_ntb_mass(s.rust)
    }

    pub fn set_omega(s: &BodyState, v: Vector3f) {
        unsafe { nb::ohpl_ntb_set_omega(s.rust, &v) };
    }

    pub fn mass_centre(s: &BodyState) -> Vector3f {
        let mut v = Vector3f::default();
        unsafe { nb::ohpl_ntb_mass_centre(s.rust, &mut v) };
        v
    }

    pub fn set_mass(s: &mut BodyState, mass: f32) {
        unsafe { cxx_newton::set_mass(s, mass) };
    }

    pub fn enable(s: &mut BodyState) {
        cxx_body::enable(s);
    }

    pub fn add_impulse(s: &BodyState, impulse: Vector3f, world: &Matrixf) {
        unsafe { nb::ohpl_ntb_add_impulse(s.rust, &impulse, world) };
    }

    pub fn add_callback(s: &BodyState, callback: usize) {
        shell::body_add_callback(s.shell, callback);
    }

    pub fn remove_callback(s: &BodyState, callback: usize) {
        shell::body_remove_callback(s.shell, callback);
    }
}

#[cfg(test)]
pub(crate) mod nt {
    use crate::physics::shell::BodyState;
    use crate::types::{Matrixf, Vector3f};
    use std::cell::RefCell;

    thread_local! {
        static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        static MOTION: RefCell<Vec<(usize, Motion)>> = const { RefCell::new(Vec::new()) };
    }

    #[derive(Clone, Copy, Default)]
    pub struct Motion {
        pub mass: f32,
        pub velocity: Vector3f,
        pub omega: Vector3f,
        pub mass_centre: Vector3f,
    }

    pub fn set_motion(body: &BodyState, motion: Motion) {
        MOTION.with_borrow_mut(|m| m.push((std::ptr::from_ref(body) as usize, motion)));
    }

    fn motion(s: &BodyState) -> Motion {
        let key = std::ptr::from_ref(s) as usize;
        MOTION.with_borrow(|m| {
            m.iter()
                .rev()
                .find(|e| e.0 == key)
                .map_or_else(Motion::default, |e| e.1)
        })
    }

    pub fn omega(s: &BodyState) -> Vector3f {
        motion(s).omega
    }

    pub fn mass(s: &BodyState) -> f32 {
        motion(s).mass
    }

    pub fn take() -> Vec<String> {
        LOG.with(|l| std::mem::take(&mut *l.borrow_mut()))
    }

    fn log(s: String) {
        LOG.with(|l| l.borrow_mut().push(s));
    }

    pub fn velocity(s: &BodyState) -> Vector3f {
        motion(s).velocity
    }

    pub fn set_velocity(_: &BodyState, v: Vector3f) {
        log(format!("velocity {} {} {}", v.x, v.y, v.z));
    }

    pub fn set_omega(_: &BodyState, v: Vector3f) {
        log(format!("omega {} {} {}", v.x, v.y, v.z));
    }

    pub fn mass_centre(s: &BodyState) -> Vector3f {
        motion(s).mass_centre
    }

    pub fn set_mass(_: &mut BodyState, mass: f32) {
        log(format!("mass {mass}"));
    }

    pub fn enable(_: &mut BodyState) {
        log("enable".to_string());
    }

    pub fn add_impulse(_: &BodyState, i: Vector3f, _: &Matrixf) {
        log(format!("impulse {} {} {}", i.x, i.y, i.z));
    }

    pub fn add_callback(_: &BodyState, callback: usize) {
        log(format!("add callback {callback}"));
    }

    pub fn remove_callback(_: &BodyState, callback: usize) {
        log(format!("remove callback {callback}"));
    }
}

#[derive(Clone, Copy)]
pub struct Body {
    entity: usize,
    ent: Ent,
}

impl Body {
    pub unsafe fn from_entity(entity: usize) -> Body {
        Body {
            entity,
            ent: unsafe { Ent::from_entity(entity) },
        }
    }

    pub fn entity(self) -> usize {
        self.entity
    }

    pub fn ent(self) -> Ent {
        self.ent
    }

    pub(crate) fn state<'a>(self) -> &'a mut BodyState {
        unsafe { &mut *(self.ent.ext() as *mut BodyState) }
    }

    pub(super) fn handle(self) -> u64 {
        self.state().rust
    }

    pub fn name(self) -> Vec<u8> {
        unsafe {
            let s = (self.entity as *const u8)
                .add(NAME_OFFSET)
                .cast::<(*const u8, usize)>();
            let (p, n) = *s;
            std::slice::from_raw_parts(p, n).to_vec()
        }
    }

    pub fn collide(self) -> bool {
        self.state().collide
    }

    pub fn blocks_light(self) -> bool {
        self.state().blocks_light
    }

    pub fn is_character(self) -> bool {
        self.state().is_character
    }

    pub fn active(self) -> bool {
        self.ent.active()
    }

    pub fn user_data(self) -> usize {
        self.state().user_data
    }

    pub fn character_body(self) -> usize {
        self.state().char_body
    }

    pub fn mass(self) -> f32 {
        nt::mass(self.state())
    }

    pub fn set_mass(self, mass: f32) {
        nt::set_mass(self.state(), mass);
    }

    pub fn gravity(self) -> bool {
        nb::ohpl_ntb_gravity(self.handle())
    }

    pub fn set_gravity(self, on: bool) {
        nb::ohpl_ntb_set_gravity(self.handle(), on);
    }

    pub fn enable(self) {
        nt::enable(self.state());
    }

    pub fn linear_velocity(self) -> Vector3f {
        nt::velocity(self.state())
    }

    pub fn set_linear_velocity(self, v: Vector3f) {
        nt::set_velocity(self.state(), v);
    }

    pub fn velocity_at(self, pos: Vector3f) -> Vector3f {
        let arm = lever_arm(
            pos,
            self.local_position(),
            &self.local_matrix(),
            self.mass_centre(),
        );
        point_velocity(self.linear_velocity(), nt::omega(self.state()), arm)
    }

    pub fn set_angular_velocity(self, v: Vector3f) {
        nt::set_omega(self.state(), v);
    }

    pub fn add_impulse(self, v: Vector3f) {
        nt::add_impulse(self.state(), v, &self.ent.world_matrix());
    }

    pub fn add_callback(self, callback: usize) {
        nt::add_callback(self.state(), callback);
    }

    pub fn remove_callback(self, callback: usize) {
        nt::remove_callback(self.state(), callback);
    }

    pub fn mass_centre(self) -> Vector3f {
        nt::mass_centre(self.state())
    }

    pub fn centre_of_mass_local(self) -> Vector3f {
        matrix_mul_vec(&self.local_matrix(), self.mass_centre())
    }

    pub fn local_matrix(self) -> Matrixf {
        self.ent.local_matrix()
    }

    pub fn local_position(self) -> Vector3f {
        self.ent.local_position()
    }

    pub fn world_position(self) -> Vector3f {
        self.ent.world_position()
    }

    pub fn set_matrix(self, m: &Matrixf) {
        self.ent.set_matrix(m);
    }

    pub fn set_position(self, p: Vector3f) {
        self.ent.set_position(p);
    }

    pub fn buoyancy(self) -> Buoy {
        let mut b = unsafe { std::mem::zeroed::<Buoy>() };
        unsafe { nb::ohpl_ntb_buoy(self.handle(), &mut b) };
        b
    }

    pub fn buoyancy_active(self) -> bool {
        self.buoyancy().active
    }

    pub fn set_buoyancy_active(self, on: bool) {
        nb::ohpl_ntb_set_buoy_active(self.handle(), on);
    }

    pub fn set_buoyancy_surface(self, p: Planef) {
        unsafe { nb::ohpl_ntb_set_buoy_surface(self.handle(), &p) };
    }

    pub fn set_buoyancy_density(self, v: f32) {
        nb::ohpl_ntb_set_buoy_density(self.handle(), v);
    }

    pub fn set_buoyancy_linear_viscosity(self, v: f32) {
        nb::ohpl_ntb_set_buoy_linear_viscosity(self.handle(), v);
    }

    pub fn set_buoyancy_angular_viscosity(self, v: f32) {
        nb::ohpl_ntb_set_buoy_angular_viscosity(self.handle(), v);
    }
}
