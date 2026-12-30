use super::actions::script_call;
use super::driver::Arg;
use super::geom::{self, Obb};
use super::interaction::{P, bodies_of, entities, entity_boxes};
use super::liquid::{TYPE_LIQUID_AREA, camera};
use super::natives::{core_at, host};
use crate::engine_api::body::Body;
use crate::math::{add3, cross3, len3, mul3, sub3, translation, v3};
use crate::types::{Matrixf, Vector3f};

const TYPE_AREA: i32 = 1;

const LOS_OFFSETS: [(f32, f32); 12] = [
    (0.0, 0.0),
    (-1.0, 0.0),
    (1.0, 0.0),
    (0.0, -1.0),
    (0.0, 1.0),
    (-0.7, -0.7),
    (0.7, -0.7),
    (-0.7, 0.7),
    (0.7, 0.7),
    (-0.4, 0.3),
    (0.4, -0.3),
    (0.0, 0.5),
];

fn position(ent: P) -> Vector3f {
    let mut m = Matrixf::default();
    unsafe { (host().get_matrix)(ent, &mut m) };
    translation(&m)
}

fn half_extent(b: &Obb) -> Vector3f {
    let at = |k: usize| {
        let [x, y, z] = b.axis;
        geom::get(x, k).abs() * b.half.x
            + geom::get(y, k).abs() * b.half.y
            + geom::get(z, k).abs() * b.half.z
    };
    v3(at(0), at(1), at(2))
}

fn line_of_sight(from: Vector3f, to: Vector3f, ignore: P) -> bool {
    unsafe { (host().line_of_sight)(&from, &to, ignore) }
}

pub(super) fn is_on_screen(ent: P, ray_cast: bool) -> bool {
    let Some((eye, forward)) = camera() else {
        return false;
    };
    if ent.is_null() {
        return false;
    }
    let mut boxes = entity_boxes(ent, true);
    if boxes.is_empty() {
        boxes.push(geom::aabb_to_obb(position(ent), position(ent)));
    }
    for b in &boxes {
        let half = add3(half_extent(b), v3(0.001, 0.001, 0.001));
        let (min, max) = (sub3(b.center, half), add3(b.center, half));
        if !unsafe { (host().camera_sees)(&min, &max) } {
            continue;
        }
        return !ray_cast || line_of_sight(sub3(position(ent), mul3(forward, 0.05)), eye, ent);
    }
    false
}

pub(super) fn in_player_los(ent: P, check_fov: bool) -> bool {
    let Some((eye, _)) = camera() else {
        return false;
    };
    if ent.is_null() || !core_at(ent).mbActive || unsafe { (host().player_dead)() } {
        return false;
    }
    if check_fov && !is_on_screen(ent, false) {
        return false;
    }
    let (mut min, mut max) = (Vector3f::default(), Vector3f::default());
    let (to, size) = if unsafe { (host().mesh_bounds)(ent, &mut min, &mut max) } {
        (mul3(add3(min, max), 0.5), sub3(max, min))
    } else {
        (position(ent), v3(0.5, 0.5, 0.5))
    };
    let mut forward = sub3(to, eye);
    let len = len3(forward);
    if len > 0.0 {
        forward = mul3(forward, 1.0 / len);
    }
    let right = cross3(forward, v3(0.0, 1.0, 0.0));
    let mut clear = 0;
    for (x, y) in LOS_OFFSETS {
        let from = add3(eye, mul3(add3(mul3(right, x), v3(0.0, y, 0.0)), 0.05));
        let aim = add3(
            add3(to, mul3(right, x * size.x * 0.4)),
            v3(0.0, y * size.y * 0.4, 0.0),
        );
        if line_of_sight(from, aim, ent) {
            clear += 1;
            if clear == 2 {
                return true;
            }
        }
    }
    false
}

pub(super) fn ray_hits_entity(
    ent: P,
    start: Vector3f,
    dir: Vector3f,
    max_dist: f32,
) -> (bool, f32) {
    let (mut hit, mut dist) = (false, max_dist);
    for b in entity_boxes(ent, true) {
        if let Some(t) = geom::ray_hits_obb(&b, start, dir, max_dist)
            && t < dist
        {
            dist = t;
            hit = true;
        }
    }
    (hit, dist)
}

fn body_in_area(area: P, body: usize, centre_only: bool) -> bool {
    let Some(b) = entity_boxes(area, true).first().copied() else {
        return false;
    };
    if !centre_only {
        let (mut min, mut max) = (Vector3f::default(), Vector3f::default());
        unsafe { (host().body_bounds)(body, &mut min, &mut max) };
        return geom::obb_overlap(&b, &geom::aabb_to_obb(min, max));
    }
    geom::point_in_obb(
        &b,
        unsafe { Body::from_entity(body) }.centre_of_mass_local(),
    )
}

pub(super) unsafe extern "C" fn update_check_collision(ent: P, dt: f32) {
    let h = host();
    let core = core_at(ent);
    let map = unsafe { (h.own_map)(ent) };
    if !core.mbCheckCollision || !core.mbActive || map == 0 {
        return;
    }
    core.mfTimeSinceCheck += dt;
    let mut proceed = false;
    let since = [Arg::float(dt), Arg::float(core.mfTimeSinceCheck)];
    script_call(
        ent,
        "bool OnStartCheckCollision(float, float)",
        &since,
        &mut proceed,
    );
    if !proceed {
        return;
    }
    core_at(ent).mfTimeSinceCheck = 0.0;
    'entities: for (other, other_core, _) in entities(map) {
        let other = other as P;
        let other_core = unsafe { &*other_core };
        if other == ent
            || !other_core.mbActive
            || other_core.meType == TYPE_AREA
            || other_core.meType == TYPE_LIQUID_AREA
        {
            continue;
        }
        let mut bodies = bodies_of(other).to_vec();
        let core = core_at(ent);
        if core.mbCheckCharacters || core.mbCheckStatic {
            let character = unsafe { (h.agent_body)(other) };
            if character != 0 {
                bodies.push(character);
            }
        }
        for body in bodies {
            let handle = unsafe { Body::from_entity(body) };
            let core = core_at(ent);
            let character = handle.is_character();
            let wanted = if handle.mass() > 0.0 && !character {
                core.mbCheckDynamic
            } else {
                core.mbCheckStatic || character
            };
            if !handle.active()
                || !wanted
                || (character && !core.mbCheckCharacters)
                || !body_in_area(ent, body, core.mbCheckCenterInArea)
            {
                continue;
            }
            let mut again = true;
            let args = [Arg::address(body as P), Arg::address(other)];
            script_call(
                ent,
                "bool OnCheckCollision(iPhysicsBody@, iLuxEntity@)",
                &args,
                &mut again,
            );
            if !again {
                break 'entities;
            }
        }
    }
    let args = [Arg::float(dt)];
    script_call(
        ent,
        "void OnEndCheckCollision(float)",
        &args,
        std::ptr::null_mut(),
    );
}

pub(super) unsafe extern "C" fn is_on_screen_hook(ent: P, ray_cast: bool) -> bool {
    is_on_screen(ent, ray_cast)
}

pub(super) unsafe extern "C" fn in_player_los_hook(ent: P, check_fov: bool) -> bool {
    in_player_los(ent, check_fov)
}

pub(super) unsafe extern "C" fn ray_hits_entity_hook(
    ent: P,
    start: *const Vector3f,
    dir: *const Vector3f,
    max_dist: f32,
    dist: *mut f32,
) -> bool {
    let (hit, at) = ray_hits_entity(ent, unsafe { *start }, unsafe { *dir }, max_dist);
    unsafe { dist.write(at) };
    hit
}

pub(super) unsafe extern "C" fn obb_overlap_hook(a: *const Obb, b: *const Obb) -> bool {
    geom::obb_overlap(unsafe { &*a }, unsafe { &*b })
}

pub(super) unsafe extern "C" fn ray_hits_obb_hook(
    b: *const Obb,
    start: *const Vector3f,
    dir: *const Vector3f,
    max_dist: f32,
    t: *mut f32,
) -> bool {
    let hit = geom::ray_hits_obb(unsafe { &*b }, unsafe { *start }, unsafe { *dir }, max_dist);
    if let Some(v) = hit {
        unsafe { t.write(v) };
    }
    hit.is_some()
}
