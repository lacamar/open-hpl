use super::actions::script_call;
use super::driver::Arg;
use super::geom;
use super::interaction::{P, bodies_of, call_map, entities, entity_boxes};
use super::natives::{core_at, for_matching, host};
use crate::engine_api::body::Body;
use crate::luxmap::helper::SubMesh;
use crate::math::{add3, len3, mul3, sub3, v3};
use crate::types::Vector3f;
use std::ffi::c_void;

const MIN_HIT: f32 = 0.001;

pub(super) type PushSub = unsafe extern "C" fn(P, *const SubMesh);

#[derive(Clone, Copy)]
pub(super) struct Hit {
    pub(super) dist: f32,
    pub(super) body: usize,
    pub(super) normal: Vector3f,
}

unsafe extern "C" fn push_ray_hit(user: P, dist: f32, body: usize, normal: *const Vector3f) {
    let normal = unsafe { *normal };
    unsafe { &mut *user.cast::<Vec<Hit>>() }.push(Hit { dist, body, normal });
}

fn current_map() -> usize {
    unsafe { (host().map_or_current)(std::ptr::null_mut()) }
}

pub(super) fn cast(map: usize, from: Vector3f, to: Vector3f) -> Option<Vec<Hit>> {
    let mut hits: Vec<Hit> = Vec::new();
    let user = (&raw mut hits).cast();
    unsafe { (host().cast_ray)(map, &from, &to, push_ray_hit, user) }.then_some(hits)
}

fn blocks_sight(hit: &Hit, ignore: P) -> bool {
    let body = unsafe { Body::from_entity(hit.body) };
    !(body.is_character()
        || !body.collide()
        || !body.blocks_light()
        || (!ignore.is_null() && bodies_of(ignore).contains(&hit.body))
        || hit.dist < MIN_HIT)
}

pub(super) fn line_of_sight(from: Vector3f, to: Vector3f, ignore: P) -> bool {
    let map = current_map();
    let ray = sub3(to, from);
    let len = len3(ray);
    if map == 0 || len * len < 0.0001 {
        return true;
    }
    let end = sub3(to, mul3(ray, 0.05 / len.max(0.05)));
    cast(map, from, end).is_none_or(|hits| !hits.iter().any(|h| blocks_sight(h, ignore)))
}

unsafe extern "C" fn push_sub(user: P, sub: *const SubMesh) {
    let sub = unsafe { *sub };
    unsafe { &mut *user.cast::<Vec<SubMesh>>() }.push(sub);
}

fn sub_meshes(body: usize, ent: P) -> Option<Vec<SubMesh>> {
    let mut subs: Vec<SubMesh> = Vec::new();
    let user = (&raw mut subs).cast();
    unsafe { (host().sub_meshes)(body, ent, push_sub, user) }.then_some(subs)
}

fn solid(sub: &SubMesh, shadow: bool) -> bool {
    sub.has_material && !sub.translucent && (!shadow || sub.shadow_caster)
}

fn script_blocker(map: usize, body: usize, shadow: bool, only_static: bool) -> bool {
    if only_static && unsafe { Body::from_entity(body) }.mass() != 0.0 {
        return false;
    }
    let subs = sub_meshes(body, std::ptr::null_mut()).unwrap_or_default();
    if subs.iter().any(|s| solid(s, shadow)) {
        return true;
    }
    if !subs.is_empty() || !shadow {
        return subs.is_empty();
    }
    let owner = entities(map)
        .into_iter()
        .map(|(ent, ..)| ent as P)
        .find(|&ent| bodies_of(ent).contains(&body));
    owner
        .and_then(|ent| sub_meshes(0, ent))
        .is_none_or(|subs| subs.iter().any(|s| solid(s, true)))
}

pub(super) fn script_line_of_sight(
    from: Vector3f,
    to: Vector3f,
    shadow: bool,
    only_static: bool,
    skip: P,
) -> bool {
    let map = current_map();
    if map == 0 {
        return false;
    }
    cast(map, from, to).is_some_and(|hits| {
        !hits
            .iter()
            .any(|h| script_blocker(map, h.body, shadow, only_static) && blocks_sight(h, skip))
    })
}

fn player_looks_at(ent: P) -> bool {
    let h = host();
    let (mut eye, mut forward) = (Vector3f::default(), Vector3f::default());
    let (mut up, mut right) = (Vector3f::default(), Vector3f::default());
    if !unsafe { (h.player_camera)(&mut eye, &mut forward) } {
        return false;
    }
    unsafe { (h.camera_axes)(&mut up, &mut right) };
    let core = core_at(ent);
    let limit = core.mfLookAtMaxDistance;
    let far = limit.max(50.0);
    for b in entity_boxes(ent, false) {
        let radius = len3(b.half);
        let dist = len3(sub3(b.center, eye));
        let half = v3(radius, radius, radius);
        let (min, max) = (sub3(b.center, half), add3(b.center, half));
        if !unsafe { (h.camera_sees)(&min, &max) }
            || dist > far
            || (limit > 0.0 && dist > limit)
            || (core.mbLookAtCheckCenter && geom::ray_hits_obb(&b, eye, forward, far).is_none())
        {
            continue;
        }
        if !core.mbLookAtCheckRay || radius * radius + 0.05 > dist * dist {
            return true;
        }
        let near = sub3(b.center, mul3(sub3(b.center, eye), radius / dist));
        let (up, right) = (mul3(up, radius * 0.5), mul3(right, radius * 0.5));
        let aims = [
            near,
            add3(near, up),
            sub3(near, up),
            add3(near, right),
            sub3(near, right),
        ];
        if aims.into_iter().any(|p| line_of_sight(eye, p, ent)) {
            return true;
        }
    }
    false
}

pub(super) fn collides_aabb(ent: P, min: Vector3f, max: Vector3f) -> bool {
    let area = geom::aabb_to_obb(min, max);
    entity_boxes(ent, true)
        .iter()
        .any(|b| geom::obb_overlap(b, &area))
}

pub(super) fn entities_collide(a: P, b: P) -> bool {
    let first = entity_boxes(a, true);
    let second = entity_boxes(b, true);
    first
        .iter()
        .any(|a| second.iter().any(|b| geom::obb_overlap(a, b)))
}

pub(super) fn closest_body(
    from: Vector3f,
    dir: Vector3f,
    len: f32,
) -> Option<(usize, f32, Vector3f)> {
    let map = current_map();
    if map == 0 {
        return None;
    }
    cast(map, from, add3(from, mul3(dir, len)))?
        .into_iter()
        .filter(|h| {
            let body = unsafe { Body::from_entity(h.body) };
            body.collide() && !body.is_character()
        })
        .min_by(|a, b| a.dist.total_cmp(&b.dist))
        .map(|h| (h.body, h.dist, h.normal))
}

pub(super) unsafe extern "C" fn closest_body_callback_hook(
    ent: P,
    map: usize,
    func: super::driver::Text,
    from: *const Vector3f,
    dir: *const Vector3f,
    len: f32,
) {
    let func = unsafe { crate::string_ffi::units(func.p, func.n) };
    let decl = format!(
        "void {}(bool, float, const cVector3f&in, iPhysicsBody@)",
        String::from_utf8_lossy(func)
    );
    let found = closest_body(unsafe { *from }, unsafe { *dir }, len);
    let (body, dist, mut normal) = found.unwrap_or_default();
    let args = [
        Arg::boolean(found.is_some()),
        Arg::float(dist),
        Arg::address((&raw mut normal).cast()),
        Arg::address(body as *mut c_void),
    ];
    if ent.is_null() {
        call_map(map, &decl, &args);
    } else {
        script_call(ent, &decl, &args, std::ptr::null_mut());
    }
}

pub(super) unsafe extern "C" fn line_of_sight_hook(
    from: *const Vector3f,
    to: *const Vector3f,
    ignore: P,
) -> bool {
    line_of_sight(unsafe { *from }, unsafe { *to }, ignore)
}

pub(super) unsafe extern "C" fn script_line_of_sight_hook(
    from: *const Vector3f,
    to: *const Vector3f,
    shadow: bool,
    only_static: bool,
    skip: P,
) -> bool {
    script_line_of_sight(unsafe { *from }, unsafe { *to }, shadow, only_static, skip)
}

pub(super) unsafe extern "C" fn player_looks_at_hook(ent: P) -> bool {
    player_looks_at(ent)
}

pub(super) unsafe extern "C" fn entities_collide_hook(a: P, b: P) -> bool {
    entities_collide(a, b)
}

pub(super) unsafe extern "C" fn closest_body_hook(
    from: *const Vector3f,
    dir: *const Vector3f,
    len: f32,
    dist: *mut f32,
    normal: *mut Vector3f,
) -> usize {
    let (body, at, out) = closest_body(unsafe { *from }, unsafe { *dir }, len).unwrap_or_default();
    unsafe {
        dist.write(at);
        normal.write(out);
    }
    body
}

pub(super) unsafe extern "C" fn for_matching_hook(
    name: super::driver::Text,
    each: unsafe extern "C" fn(P, P),
    user: P,
) {
    let name = unsafe { crate::string_ffi::units(name.p, name.n) };
    for_matching(name, |ent| unsafe { each(ent, user) });
}

pub(super) unsafe extern "C" fn find_entity_hook(name: super::driver::Text) -> P {
    let name = unsafe { crate::string_ffi::units(name.p, name.n) };
    let map = current_map();
    if map == 0 {
        return std::ptr::null_mut();
    }
    unsafe { &*(host().roster)(map) }.by_name(name) as P
}
