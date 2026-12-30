use super::body::Body;
use super::ent::Ent;
use crate::physics::shell::BodyState;
use crate::scene::h10;
use crate::types::{Matrixf, Vector3f};

pub(crate) fn fake_body(name: &str) -> usize {
    let state: &'static mut BodyState = Box::leak(Box::new(unsafe { std::mem::zeroed() }));
    state.collide = true;
    let ent = h10::ent_new(0);
    unsafe { (*ent).s.ext = std::ptr::from_mut(state) as usize };
    let text: &'static [u8] = Box::leak(name.as_bytes().to_vec().into_boxed_slice());
    let mem: &'static mut [usize; 8] = Box::leak(Box::new([0; 8]));
    mem[1] = ent as usize;
    mem[2] = text.as_ptr() as usize;
    mem[3] = text.len();
    std::ptr::from_mut(mem) as usize
}

fn v(x: f32, y: f32, z: f32) -> Vector3f {
    Vector3f { x, y, z }
}

#[test]
fn body_reads_its_pods_through_the_entity() {
    let b = unsafe { Body::from_entity(fake_body("crate_1")) };
    assert_eq!(b.name(), b"crate_1");
    assert!(b.collide() && !b.is_character());
    assert_eq!(b.user_data(), 0);
    assert_eq!(b.ent().ext(), b.ent().ext());
    assert_ne!(b.ent().ext(), 0);
}

#[test]
fn entity_position_and_matrix_round_trip() {
    let b = unsafe { Body::from_entity(fake_body("b")) };
    b.set_position(v(1.0, 2.0, 3.0));
    assert_eq!(b.local_position(), v(1.0, 2.0, 3.0));
    assert_eq!(b.world_position(), v(1.0, 2.0, 3.0));
    let mut m = Matrixf::default();
    m.m[0][0] = 1.0;
    m.m[1][3] = 5.0;
    b.set_matrix(&m);
    assert_eq!(b.local_matrix().m[1][3], 5.0);
    assert_eq!(b.ent().world_matrix().m[1][3], 5.0);
}

#[test]
fn centre_of_mass_without_a_newton_body_is_the_local_translation() {
    let b = unsafe { Body::from_entity(fake_body("b")) };
    b.set_position(v(0.5, 0.25, 4.0));
    assert_eq!(b.centre_of_mass_local(), v(0.5, 0.25, 4.0));
}

#[test]
fn active_flag_is_the_entity_flag() {
    let e = unsafe { Ent::from_entity(fake_body("b")) };
    assert!(e.active());
    e.set_active(false);
    assert!(!e.active());
}

#[test]
fn point_velocity_turns_about_the_mass_centre_of_the_body() {
    use super::body::nt;
    use crate::math::v3;
    let b = unsafe { Body::from_entity(fake_body("spinner")) };
    b.set_position(v3(1.0, 0.0, 0.0));
    let motion = nt::Motion {
        velocity: v3(0.0, 0.0, 5.0),
        omega: v3(0.0, 0.0, 2.0),
        mass_centre: v3(1.0, 0.0, 0.0),
        ..Default::default()
    };
    nt::set_motion(b.state(), motion);
    assert_eq!(b.velocity_at(v3(5.0, 0.0, 0.0)), v3(0.0, 6.0, 5.0));
}
