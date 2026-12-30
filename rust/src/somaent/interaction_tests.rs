use super::driver::Text;
use super::driver::tests::take;
use super::fake::{FakeEnt, PHYSICS, Physics};
use super::geom::Obb;
use super::interaction::{HOOKS, SHAPE_COMPOUND, SHAPE_NULL, Shape, change_connection_state};
use super::interaction::{entity_boxes, on_interact};
use super::s3::OhplS3Id;
use crate::engine_api::body::Body;
use crate::engine_api::tests::fake_body;
use crate::math::v3;
use crate::somalux::roster::{Roster, ohpl_so_roster_new};
use crate::types::{Matrixf, Vector3f};
use std::ffi::c_void;

const AREA: i32 = 1;
const PLAYER: i32 = 6;

fn map() -> (&'static mut Roster, usize) {
    PHYSICS.set(Physics::default());
    let map = ohpl_so_roster_new();
    (unsafe { &mut *map }, map as usize)
}

fn translated(x: f32) -> Matrixf {
    let mut m = Matrixf::default();
    for (i, row) in m.m.iter_mut().enumerate() {
        if let Some(v) = row.get_mut(i) {
            *v = 1.0;
        }
    }
    m.m[0][3] = x;
    m
}

fn body_at(name: &str, x: f32) -> usize {
    let body = fake_body(name);
    unsafe { Body::from_entity(body) }.set_matrix(&translated(x));
    body
}

fn cube(half: f32) -> Shape {
    Shape {
        offset: translated(0.0),
        min: v3(-half, -half, -half),
        max: v3(half, half, half),
        size: v3(2.0 * half, 2.0 * half, 2.0 * half),
        ..Shape::default()
    }
}

#[test]
fn connection_state_reaches_the_map_callback_then_matching_entities() {
    let (roster, map) = map();
    let mut lever = FakeEnt::named("lever");
    let mut doors = [
        FakeEnt::named("door_1"),
        FakeEnt::named("door_2"),
        FakeEnt::named("lamp"),
        FakeEnt::named("fan"),
    ];
    lever.map = map;
    lever.names.set_str(9, b"OnLever");
    lever.connections = vec![
        ("door_*", 0, true),
        ("lamp", -1, false),
        ("lever", 0, false),
    ];
    lever.join(roster);
    doors.iter_mut().for_each(|d| d.join(roster));
    change_connection_state(lever.ptr(), 1);
    let this = lever.ptr() as usize;
    let call =
        format!("call void OnConnectionStateChange(iLuxEntity@ apEntity, int alState) @{this} -1");
    let log = take();
    assert_eq!(
        log[0],
        format!("map {map} void OnLever(const tString &in, int) 'lever' 1 in None")
    );
    assert_eq!(log[1..], [call.clone(), call]);
}

#[test]
fn interact_runs_the_player_callback_once_when_it_auto_removes() {
    let (_, map) = map();
    let mut chest = FakeEnt::named("chest");
    chest.map = map;
    chest.names.set_str(6, b"OnChest");
    chest.core.mbInteractCallbackAutoRemove = true;
    chest.can_interact = true;
    let focus = v3(1.0, 2.0, 3.0);
    let body = 9 as *mut c_void;
    assert!(on_interact(chest.ptr(), 4, body, &focus, b"grab"));
    let script = format!(
        "call bool OnInteract(int, iPhysicsBody@, const cVector3f &in, const tString&in) 4 @9 @{} 'grab'",
        std::ptr::from_ref(&focus) as usize
    );
    assert_eq!(
        take(),
        [
            format!("map {map} void OnChest(const tString &in) 'chest' in None"),
            script.clone()
        ]
    );
    chest.can_interact = false;
    assert!(!unsafe { (HOOKS.on_interact)(chest.ptr(), 4, body, &focus, Text::new(b"grab")) });
    assert_eq!(take(), [script]);
}

#[test]
fn area_body_is_made_once_and_scaled_by_the_load_matrix() {
    let mut area = FakeEnt::new();
    area.core.m_mtxOnLoad = translated(5.0);
    area.core.m_mtxOnLoad.m[0][0] = 3.0;
    area.core.mvSize = v3(2.0, 2.0, 2.0);
    let world = 4 as *mut c_void;
    unsafe { (HOOKS.create_area_body)(area.ptr(), std::ptr::null_mut()) };
    unsafe { (HOOKS.create_area_body)(area.ptr(), world) };
    area.bodies = vec![1];
    unsafe { (HOOKS.create_area_body)(area.ptr(), world) };
    assert_eq!(take(), ["area 4 at 5 size 6 2 2"]);
}

#[test]
fn saved_body_ids_resolve_until_the_registry_is_cleared() {
    PHYSICS.set(Physics::default());
    let mut ent = FakeEnt::new();
    ent.bodies = vec![0x1230, 0x4560];
    let ents = [ent.ptr()];
    let ty = Text::new(b"iPhysicsBody");
    let second = OhplS3Id {
        a: 0xfe,
        b: -2,
        c: 0,
    };
    let mut id = OhplS3Id::default();
    unsafe {
        (HOOKS.register_bodies)(ents.as_ptr(), 1);
        (HOOKS.object_id)(0x4560, ty, &mut id);
        assert_eq!(id, second);
        assert_eq!((HOOKS.object_from_id)(&second, ty), 0x4560);
        let sound = Text::new(b"cSoundEntity");
        (HOOKS.object_id)(0x7890, sound, &mut id);
        assert_eq!((HOOKS.object_from_id)(&id, sound), 0x7890);
        PHYSICS.with_borrow_mut(|p| p.dead.push(0x7890));
        assert_eq!((HOOKS.object_from_id)(&id, sound), 0);
        (HOOKS.clear_ids)();
        assert_eq!((HOOKS.object_from_id)(&second, ty), 0);
    }
}

fn closest(map: usize) -> (bool, usize, usize, f32) {
    let (start, dir) = (v3(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0));
    let (mut ent, mut body, mut dist) = (std::ptr::null_mut(), 0, -1.0);
    let found = unsafe {
        (HOOKS.closest_entity)(map, &start, &dir, 10.0, 2, &mut ent, &mut body, &mut dist)
    };
    (found, ent as usize, body, dist)
}

#[test]
fn closest_entity_skips_what_cannot_be_hit_and_stops_at_world_geometry() {
    let (roster, map) = map();
    let [mut off, mut ghost, mut door, mut wall] =
        ["off", "ghost", "door", "wall"].map(FakeEnt::named);
    let bodies =
        [("off", 1.0), ("ghost", 2.0), ("door", 3.0), ("wall", 4.0)].map(|(n, x)| body_at(n, x));
    for (e, b) in [&mut off, &mut ghost, &mut door, &mut wall]
        .into_iter()
        .zip(bodies)
    {
        e.bodies = vec![b];
        e.join(roster);
    }
    off.core.mbActive = false;
    unsafe { Body::from_entity(bodies[1]) }.state().collide = false;
    wall.names.set_str(1, b"StaticProp");
    PHYSICS.with_borrow_mut(|p| {
        p.hits = Some(vec![
            (4.0, bodies[3]),
            (3.0, bodies[2]),
            (2.0, bodies[1]),
            (1.0, bodies[0]),
        ]);
    });
    assert_eq!(closest(map), (true, door.ptr() as usize, bodies[2], 3.0));
    let ray = PHYSICS.with_borrow(|p| p.ray).map(|(a, b)| (a.x, b.x));
    assert_eq!(ray, Some((0.0, 10.0)));
    ghost.can_interact = true;
    assert_eq!(closest(map), (true, ghost.ptr() as usize, bodies[1], 2.0));
    ghost.core.mbInteractionDisabled = true;
    door.core.mbActive = false;
    assert_eq!(closest(map), (false, 0, bodies[3], 4.0));
    unsafe { Body::from_entity(bodies[3]) }.state().collide = false;
    assert_eq!(closest(map), (false, 0, 0, -1.0));
}

#[test]
fn closest_entity_hits_an_area_at_once_from_inside_and_follows_characters() {
    let (roster, map) = map();
    let mut room = FakeEnt::named("room");
    let mut grunt = FakeEnt::named("grunt");
    let (inside, walker) = (body_at("room", 0.5), body_at("walker", 2.0));
    room.core.meType = AREA;
    room.bodies = vec![inside];
    room.join(roster);
    grunt.join(roster);
    unsafe { Body::from_entity(walker) }.state().is_character = true;
    PHYSICS.with_borrow_mut(|p| {
        let shape = p.add_shape(cube(1.0), vec![]);
        p.body_shapes = vec![(inside, shape)];
        p.owners = vec![(walker, grunt.ptr() as usize)];
        p.hits = Some(vec![(2.0, walker)]);
    });
    assert_eq!(closest(map), (true, room.ptr() as usize, inside, 0.0));
    unsafe { Body::from_entity(inside) }.set_matrix(&translated(1.5));
    assert_eq!(closest(map), (true, grunt.ptr() as usize, walker, 2.0));
    PHYSICS.with_borrow_mut(|p| p.hits = None);
    assert_eq!(closest(map), (false, 0, 0, -1.0));
}

unsafe extern "C" fn push(user: *mut c_void, b: *const Obb) {
    let out = unsafe { &mut *user.cast::<Vec<(f32, f32)>>() };
    let b = unsafe { *b };
    out.push((b.center.x, b.half.x));
}

fn boxes(ent: &mut FakeEnt, shapes: bool) -> Vec<(f32, f32)> {
    let mut out: Vec<(f32, f32)> = Vec::new();
    for b in entity_boxes(ent.ptr(), shapes) {
        unsafe { push((&raw mut out).cast(), &b) };
    }
    out
}

#[test]
fn entity_boxes_follow_the_entity_type_and_body_shapes() {
    let _ = map();
    let mut prop = FakeEnt::new();
    let (live, idle) = (body_at("live", 10.0), body_at("idle", 20.0));
    unsafe { Body::from_entity(idle) }.ent().set_active(false);
    prop.bodies = vec![live, idle];
    PHYSICS.with_borrow_mut(|p| {
        let mut shifted = cube(1.0);
        shifted.offset = translated(2.0);
        let part = p.add_shape(shifted, vec![]);
        let hole = p.add_shape(
            Shape {
                kind: SHAPE_NULL,
                ..cube(9.0)
            },
            vec![],
        );
        let whole = Shape {
            kind: SHAPE_COMPOUND,
            subs: 2,
            ..cube(5.0)
        };
        let whole = p.add_shape(whole, vec![part, hole]);
        p.body_shapes = vec![(live, whole)];
        p.mesh = Some((v3(4.0, 0.0, 0.0), v3(8.0, 1.0, 1.0)));
        p.player = Some((v3(7.0, 0.0, 0.0), v3(1.0, 2.0, 1.0)));
    });
    assert_eq!(boxes(&mut prop, true), [(12.0, 1.0)]);
    assert_eq!(boxes(&mut prop, false), [(2.0, 1.0)]);
    prop.bodies.clear();
    assert_eq!(boxes(&mut prop, true), [(6.0, 2.0)]);
    prop.core.meType = PLAYER;
    assert_eq!(boxes(&mut prop, true), [(7.0, 0.5)]);
    prop.core.meType = AREA;
    prop.core.mvSize = v3(6.0, 1.0, 1.0);
    assert_eq!(boxes(&mut prop, true), [(0.0, 3.0)]);
}

#[test]
fn box_helpers_answer_through_the_hook_table() {
    let (min, max): (Vector3f, Vector3f) = (v3(0.0, 0.0, 0.0), v3(2.0, 2.0, 2.0));
    let b = super::geom::aabb_to_obb(min, max);
    assert!(unsafe { (HOOKS.point_in_obb)(&b, &v3(1.0, 1.0, 1.0)) });
    assert!(!unsafe { (HOOKS.point_in_obb)(&b, &v3(3.0, 1.0, 1.0)) });
}
