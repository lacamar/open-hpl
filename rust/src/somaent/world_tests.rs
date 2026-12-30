use super::driver::tests::take;
use super::fake::{FakeEnt, PHYSICS, Physics};
use super::interaction::HOOKS;
use super::liquid::{grid, grid_indices};
use super::sight::{in_player_los, is_on_screen, ray_hits_entity};
use crate::engine_api::body::Body;
use crate::engine_api::tests::fake_body;
use crate::math::v3;
use crate::somalux::roster::{Roster, ohpl_so_roster_new};
use crate::types::Matrixf;

const AREA: i32 = 1;
const LIQUID: i32 = 2;
const PROP: i32 = 0;

fn map() -> (&'static mut Roster, usize) {
    PHYSICS.set(Physics::default());
    take();
    let map = ohpl_so_roster_new();
    (unsafe { &mut *map }, map as usize)
}

fn liquid_area(map: usize, name: &str) -> FakeEnt {
    let mut e = FakeEnt::named(name);
    e.map = map;
    e.own_map = map;
    e.core.meType = LIQUID;
    e.core.mvSize = v3(4.0, 2.0, 4.0);
    e
}

fn body_at(x: f32) -> usize {
    let body = fake_body("b");
    let mut m = Matrixf::default();
    for (i, row) in m.m.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    m.m[0][3] = x;
    unsafe { Body::from_entity(body) }.set_matrix(&m);
    body
}

fn set_camera(x: f32) {
    PHYSICS.with_borrow_mut(|p| p.camera = Some((v3(x, 0.0, 0.0), v3(0.0, 0.0, 1.0))));
}

#[test]
fn grid_covers_the_size_and_the_lower_side_winds_backwards() {
    let (verts, nx, nz) = grid((3.0, 2.0), 2.0, 2.0);
    assert_eq!((nx, nz, verts.len()), (2, 1, 6));
    assert_eq!((verts[5].x, verts[5].z, verts[5].u), (1.5, 1.0, 1.5));
    let area = |t: &[i32]| {
        let p = |i: i32| (verts[i as usize].x, verts[i as usize].z);
        let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
        (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
    };
    for (up, down) in grid_indices(nx, nz, false)
        .chunks(3)
        .zip(grid_indices(nx, nz, true).chunks(3))
    {
        assert!(area(up) * area(down) < 0.0);
    }
    assert_eq!(grid((3.0, 2.0), 0.0, 1.0).1, 1);
}

#[test]
fn liquid_fog_takes_the_instance_vars_and_hides_until_use_fog() {
    let (_, map) = map();
    let mut water = liquid_area(map, "water");
    water.instance.set(b"FogColor", b"0 0.5 0 1");
    water.instance.set(b"FogStart", b"3");
    water.instance.set(b"FogUnderwater", b"true");
    unsafe { (HOOKS.create_liquid)(water.ptr(), std::ptr::null_mut()) };
    assert_eq!(
        take(),
        [
            "fog water_FogArea 0.5 3 2 1 true",
            "place 0 7 at 1 true false"
        ]
    );
    unsafe { (HOOKS.place_liquid)(water.ptr()) };
    assert!(take().is_empty());
}

#[test]
fn camera_crossing_the_surface_counts_once_and_calls_both_scripts() {
    let (roster, map) = map();
    let mut water = liquid_area(map, "water");
    water.instance.set(b"CameraCollideCallback", b"OnDive");
    water.join(roster);
    let step = |water: &mut FakeEnt, x: f32| {
        set_camera(x);
        unsafe { (HOOKS.update_liquid)(water.ptr(), 0.0, 1.0) };
        take()
            .into_iter()
            .filter(|l| !l.starts_with("place"))
            .collect::<Vec<_>>()
    };
    let enter = step(&mut water, 0.0);
    assert_eq!(
        enter,
        [
            "underwater true".to_string(),
            format!("map {map} void OnDive(int) 1 in None"),
            "call void OnCameraEnter()".to_string(),
        ]
    );
    assert!(step(&mut water, 1.0).is_empty());
    let exit = step(&mut water, 10.0);
    assert_eq!(exit[0], "underwater false");
    assert_eq!(exit[1], format!("map {map} void OnDive(int) -1 in None"));
    assert_eq!(exit[2], "call void OnCameraExit()");
}

#[test]
fn player_surface_is_the_highest_used_liquid_top() {
    let (roster, map) = map();
    let mut used = liquid_area(map, "used");
    let mut idle = liquid_area(map, "idle");
    idle.core.mvSize = v3(4.0, 20.0, 4.0);
    used.core.mbPlayerInLiquid = true;
    used.join(roster);
    idle.join(roster);
    assert_eq!((HOOKS.liquid_surface)(map), 1.0);
    used.core.mbPlayerInLiquid = false;
    assert_eq!((HOOKS.liquid_surface)(map), -100000.0);
}

#[test]
fn ray_takes_the_nearest_box_within_range() {
    let (_, _) = map();
    let mut e = FakeEnt::named("crate");
    e.core.meType = PROP;
    e.bodies = vec![body_at(0.0), body_at(0.0)];
    let ray =
        |e: &mut FakeEnt, max| ray_hits_entity(e.ptr(), v3(-5.0, 2.0, 2.0), v3(1.0, 0.0, 0.0), max);
    assert_eq!(ray(&mut e, 10.0), (true, 6.0));
    assert_eq!(ray(&mut e, 4.0), (false, 4.0));
}

#[test]
fn on_screen_needs_the_frustum_and_then_an_optional_clear_line() {
    let (_, _) = map();
    let mut e = FakeEnt::named("lamp");
    set_camera(0.0);
    assert!(!is_on_screen(e.ptr(), false));
    PHYSICS.with_borrow_mut(|p| p.sees = true);
    assert!(is_on_screen(e.ptr(), false));
    assert!(!is_on_screen(e.ptr(), true));
    PHYSICS.with_borrow_mut(|p| p.clear_rays = 100);
    assert!(is_on_screen(e.ptr(), true));
}

#[test]
fn player_line_of_sight_needs_two_clear_rays_and_a_living_player() {
    let (_, _) = map();
    let mut e = FakeEnt::named("monster");
    set_camera(0.0);
    let look = |clear, e: &mut FakeEnt| {
        PHYSICS.with_borrow_mut(|p| (p.clear_rays, p.sight_lines) = (clear, 0));
        in_player_los(e.ptr(), false)
    };
    assert!(!look(1, &mut e));
    assert!(look(2, &mut e));
    PHYSICS.with_borrow_mut(|p| p.player_dead = true);
    assert!(!look(12, &mut e));
}

#[test]
fn check_collision_reports_matching_bodies_until_the_script_stops_it() {
    let (roster, map) = map();
    let mut zone = liquid_area(map, "zone");
    zone.core.meType = AREA;
    zone.core.mbCheckCollision = true;
    zone.core.mbCheckStatic = true;
    zone.core.mbCheckCenterInArea = true;
    let mut near = FakeEnt::named("near");
    near.bodies = vec![body_at(0.0), body_at(30.0), body_at(0.5)];
    let mut off = FakeEnt::named("off");
    off.bodies = vec![body_at(0.0)];
    off.core.mbActive = false;
    zone.join(roster);
    near.join(roster);
    off.join(roster);
    let run = |zone: &mut FakeEnt, stop| {
        PHYSICS.with_borrow_mut(|p| (p.start_check, p.stop_checks) = (Some(true), stop));
        unsafe { (HOOKS.update_check_collision)(zone.ptr(), 0.5) };
        take()
    };
    let checked = |log: &[String]| {
        log.iter()
            .filter(|l| l.contains("OnCheckCollision"))
            .count()
    };
    let all = run(&mut zone, false);
    assert_eq!(checked(&all), 2);
    assert_eq!(
        all[0],
        "call bool OnStartCheckCollision(float, float) 0.5 0.5"
    );
    assert_eq!(
        all.last().unwrap(),
        "call void OnEndCheckCollision(float) 0.5"
    );
    assert_eq!(checked(&run(&mut zone, true)), 1);
    zone.core.mbCheckStatic = false;
    assert_eq!(checked(&run(&mut zone, false)), 0);
    PHYSICS.with_borrow_mut(|p| p.start_check = Some(false));
    unsafe { (HOOKS.update_check_collision)(zone.ptr(), 0.5) };
    assert_eq!(take().len(), 1);
}
