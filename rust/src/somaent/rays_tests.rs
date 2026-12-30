use super::driver::tests::take;
use super::fake::{FakeEnt, PHYSICS, Physics};
use super::interaction::HOOKS;
use crate::engine_api::body::Body;
use crate::engine_api::tests::fake_body;
use crate::luxmap::helper::SubMesh;
use crate::math::v3;
use crate::somalux::roster::{Roster, ohpl_so_roster_new};
use crate::types::Vector3f;

fn map() -> (&'static mut Roster, usize) {
    PHYSICS.set(Physics::default());
    let map = ohpl_so_roster_new();
    PHYSICS.with_borrow_mut(|p| p.current_map = map as usize);
    (unsafe { &mut *map }, map as usize)
}

fn wall() -> usize {
    let body = fake_body("wall");
    let state = unsafe { Body::from_entity(body) }.state();
    (state.collide, state.blocks_light) = (true, true);
    body
}

fn hits(list: &[(f32, usize)]) {
    PHYSICS.with_borrow_mut(|p| p.hits = Some(list.to_vec()));
}

fn sight(to: Vector3f, ignore: &mut FakeEnt) -> bool {
    unsafe { (HOOKS.line_of_sight)(&v3(0.0, 0.0, 0.0), &to, ignore.ptr()) }
}

fn script_sight(shadow: bool, only_static: bool) -> bool {
    let (from, to) = (v3(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0));
    let skip = std::ptr::null_mut();
    unsafe { (HOOKS.script_line_of_sight)(&from, &to, shadow, only_static, skip) }
}

#[test]
fn sight_is_blocked_only_by_solid_light_blocking_bodies() {
    let _ = map();
    let body = wall();
    let mut owner = FakeEnt::new();
    let mut other = FakeEnt::new();
    owner.bodies = vec![body];
    let far = v3(10.0, 0.0, 0.0);
    hits(&[(0.5, body)]);
    assert!(!sight(far, &mut other));
    assert_eq!(
        PHYSICS.with_borrow(|p| p.ray.map(|r| r.1.x)),
        Some(10.0 - 0.05)
    );
    assert!(sight(far, &mut owner));
    assert!(sight(v3(0.001, 0.0, 0.0), &mut other));
    hits(&[(0.0001, body)]);
    assert!(sight(far, &mut other));
    hits(&[(0.5, body)]);
    let state = unsafe { Body::from_entity(body) }.state();
    state.blocks_light = false;
    assert!(sight(far, &mut other));
    (state.blocks_light, state.is_character) = (true, true);
    assert!(sight(far, &mut other));
}

#[test]
fn script_sight_looks_at_the_sub_meshes_of_the_hit_body() {
    let (roster, _) = map();
    let body = wall();
    hits(&[(0.5, body)]);
    assert!(!script_sight(false, false));
    assert!(!script_sight(true, false));
    let glass = SubMesh {
        parent_is_body: true,
        has_material: true,
        translucent: true,
        shadow_caster: true,
    };
    let lamp = SubMesh {
        translucent: false,
        shadow_caster: false,
        ..glass
    };
    let set = |key, subs: &[SubMesh]| {
        PHYSICS.with_borrow_mut(|p| p.sub_meshes = vec![(key, subs.to_vec())]);
    };
    set(body, &[glass]);
    assert!(script_sight(false, false));
    set(body, &[lamp]);
    assert!(!script_sight(false, false));
    assert!(script_sight(true, false));
    let mut owner = FakeEnt::named("window");
    owner.bodies = vec![body];
    owner.join(roster);
    set(owner.ptr() as usize, &[glass]);
    assert!(script_sight(true, false));
    assert!(!script_sight(false, false));
    set(0, &[]);
    assert!(!script_sight(false, true));
    crate::engine_api::body::nt::set_motion(
        unsafe { Body::from_entity(body) }.state(),
        crate::engine_api::body::nt::Motion {
            mass: 1.0,
            ..Default::default()
        },
    );
    assert!(script_sight(false, true));
}

#[test]
fn player_looks_at_needs_the_frustum_the_range_and_a_clear_ray() {
    let _ = map();
    let mut e = FakeEnt::named("note");
    e.core.meType = 1;
    e.core.mvSize = v3(0.2, 0.2, 0.2);
    e.core.mbLookAtCheckRay = true;
    let body = wall();
    PHYSICS.with_borrow_mut(|p| {
        p.camera = Some((v3(0.0, 0.0, 3.0), v3(0.0, 0.0, -1.0)));
        p.sees = true;
    });
    let looks = |e: &mut FakeEnt| unsafe { (HOOKS.player_looks_at)(e.ptr()) };
    hits(&[]);
    assert!(looks(&mut e));
    hits(&[(0.5, body)]);
    PHYSICS.with_borrow_mut(|p| p.ray_ends.clear());
    assert!(!looks(&mut e));
    let aims: Vec<_> = PHYSICS.with_borrow(|p| {
        let toward = |v: f32| if v.abs() > 0.02 { v.signum() as i8 } else { 0 };
        p.ray_ends
            .iter()
            .map(|a| (toward(a.x), toward(a.y)))
            .collect()
    });
    assert_eq!(aims, [(0, 0), (0, 1), (0, -1), (1, 0), (-1, 0)]);
    e.core.mbLookAtCheckRay = false;
    assert!(looks(&mut e));
    e.core.mfLookAtMaxDistance = 1.0;
    assert!(!looks(&mut e));
    e.core.mfLookAtMaxDistance = 0.0;
    e.core.mbLookAtCheckCenter = true;
    assert!(looks(&mut e));
    PHYSICS.with_borrow_mut(|p| p.camera = Some((v3(0.0, 0.0, 3.0), v3(1.0, 0.0, 0.0))));
    assert!(!looks(&mut e));
    PHYSICS.with_borrow_mut(|p| p.sees = false);
    e.core.mbLookAtCheckCenter = false;
    assert!(!looks(&mut e));
}

#[test]
fn closest_body_reports_the_nearest_solid_hit_to_the_script() {
    let (_, map) = map();
    let (near, far, ghost) = (wall(), wall(), wall());
    unsafe { Body::from_entity(ghost) }.state().collide = false;
    let call = |map| {
        let name = super::driver::Text::new(b"Found");
        let (from, dir) = (v3(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0));
        let none = std::ptr::null_mut();
        unsafe { (HOOKS.closest_body_callback)(none, map, name, &from, &dir, 5.0) };
        take()
    };
    hits(&[(4.0, far), (1.0, ghost), (2.0, near)]);
    let found = call(map).concat();
    assert!(found.contains("void Found(bool, float, const cVector3f&in, iPhysicsBody@)"));
    assert!(found.contains(" true 2 "));
    assert!(found.contains(&format!("@{near} in")));
    let mut asker = FakeEnt::new();
    let name = super::driver::Text::new(b"Found");
    let (from, dir) = (v3(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0));
    unsafe { (HOOKS.closest_body_callback)(asker.ptr(), 0, name, &from, &dir, 5.0) };
    let own = take().concat();
    assert!(own.starts_with("call void Found(bool, float,"));
    assert!(own.contains(" true 2 ") && own.ends_with(&format!("@{near}")));
    hits(&[(1.0, ghost)]);
    assert!(call(map).concat().contains(" false 0 "));
}

#[test]
fn script_lookups_search_the_current_map() {
    let (roster, _) = map();
    let (mut door, mut lamp) = (FakeEnt::named("door_1"), FakeEnt::named("lamp"));
    door.join(roster);
    lamp.join(roster);
    let find = |name: &[u8]| unsafe { (HOOKS.find_entity)(super::driver::Text::new(name)) };
    assert_eq!(find(b"LAMP"), lamp.ptr());
    assert!(find(b"nothing").is_null());
    unsafe extern "C" fn push(ent: super::interaction::P, user: super::interaction::P) {
        unsafe { &mut *user.cast::<Vec<super::interaction::P>>() }.push(ent);
    }
    let mut seen: Vec<super::interaction::P> = Vec::new();
    let pattern = super::driver::Text::new(b"door_*");
    unsafe { (HOOKS.for_matching)(pattern, push, (&raw mut seen).cast()) };
    assert_eq!(seen, [door.ptr()]);
    PHYSICS.with_borrow_mut(|p| p.current_map = 0);
    assert!(find(b"lamp").is_null());
}

#[test]
fn without_a_map_only_the_plain_sight_line_is_clear() {
    let _ = map();
    PHYSICS.with_borrow_mut(|p| p.current_map = 0);
    hits(&[(0.5, wall())]);
    assert!(sight(v3(10.0, 0.0, 0.0), &mut FakeEnt::new()));
    assert!(!script_sight(false, false));
    let (mut dist, mut normal) = (7.0, v3(1.0, 1.0, 1.0));
    let (from, dir) = (v3(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0));
    let body = unsafe { (HOOKS.closest_body)(&from, &dir, 5.0, &mut dist, &mut normal) };
    assert_eq!((body, dist, normal.x), (0, 0.0, 0.0));
}
