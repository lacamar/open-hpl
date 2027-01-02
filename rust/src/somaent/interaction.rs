use super::actions::{can_interact, script_call};
use super::driver::{Arg, Text};
use super::ent_core::Core;
use super::geom::{self, Obb};
use super::logic::connection_state;
use super::names::Names;
use super::natives::{core_at, host};
use super::rays;
use super::s3::{IdHost, Ids, OhplS3Id};
use super::{liquid, sight};
use crate::engine_api::body::Body;
use crate::math::{add3, matrix_inverse, matrix_mul, matrix_mul_vec, mul3, sub3};
use crate::string::matches_wildcard;
use crate::types::{Matrixf, Vector3f};
use std::ffi::c_void;
use std::hash::BuildHasher;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

pub(super) type P = *mut c_void;

const NAME: usize = 0;
const CLASS_NAME: usize = 1;
const INTERACT_CALLBACK: usize = 6;
const CONNECTION_CALLBACK: usize = 9;

pub(super) const TYPE_AREA: i32 = 1;
pub(super) const TYPE_LIQUID_AREA: i32 = 2;
pub(super) const TYPE_PLAYER: i32 = 6;

pub const SHAPE_COMPOUND: i32 = 1;
pub const SHAPE_NULL: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Shape {
    pub kind: i32,
    pub subs: i32,
    pub offset: Matrixf,
    pub min: Vector3f,
    pub max: Vector3f,
    pub size: Vector3f,
}

const _: () = assert!(size_of::<Shape>() == 108);

pub(super) type PushBox = unsafe extern "C" fn(P, *const Obb);
pub(super) type PushHit = unsafe extern "C" fn(P, f32, usize, *const Vector3f);
pub(super) type PushConnection = unsafe extern "C" fn(P, Text, i32, bool);

#[repr(C)]
pub struct Hooks {
    pub on_interact: unsafe extern "C" fn(P, i32, P, *const Vector3f, Text) -> bool,
    pub create_area_body: unsafe extern "C" fn(P, P),
    pub clear_ids: extern "C" fn(),
    pub register_bodies: unsafe extern "C" fn(*const P, usize),
    pub object_id: unsafe extern "C" fn(usize, Text, *mut OhplS3Id),
    pub object_from_id: unsafe extern "C" fn(*const OhplS3Id, Text) -> usize,
    pub closest_entity: unsafe extern "C" fn(
        usize,
        *const Vector3f,
        *const Vector3f,
        f32,
        i32,
        *mut P,
        *mut usize,
        *mut f32,
    ) -> bool,
    pub point_in_obb: unsafe extern "C" fn(*const Obb, *const Vector3f) -> bool,
    pub entity_boxes: unsafe extern "C" fn(P, bool, PushBox, P),
    pub shape_boxes: unsafe extern "C" fn(P, *const Matrixf, PushBox, P),
    pub create_liquid: unsafe extern "C" fn(P, P),
    pub place_liquid: unsafe extern "C" fn(P),
    pub update_liquid: unsafe extern "C" fn(P, f32, f32),
    pub update_check_collision: unsafe extern "C" fn(P, f32),
    pub liquid_surface: extern "C" fn(usize) -> f32,
    pub is_on_screen: unsafe extern "C" fn(P, bool) -> bool,
    pub in_player_los: unsafe extern "C" fn(P, bool) -> bool,
    pub ray_hits_entity:
        unsafe extern "C" fn(P, *const Vector3f, *const Vector3f, f32, *mut f32) -> bool,
    pub obb_overlap: unsafe extern "C" fn(*const Obb, *const Obb) -> bool,
    pub line_of_sight: unsafe extern "C" fn(*const Vector3f, *const Vector3f, P) -> bool,
    pub script_line_of_sight:
        unsafe extern "C" fn(*const Vector3f, *const Vector3f, bool, bool, P) -> bool,
    pub player_looks_at: unsafe extern "C" fn(P) -> bool,
    pub entities_collide: unsafe extern "C" fn(P, P) -> bool,
    pub closest_body_callback:
        unsafe extern "C" fn(P, usize, Text, *const Vector3f, *const Vector3f, f32),
    pub closest_body: unsafe extern "C" fn(
        *const Vector3f,
        *const Vector3f,
        f32,
        *mut f32,
        *mut Vector3f,
    ) -> usize,
    pub for_matching: unsafe extern "C" fn(Text, unsafe extern "C" fn(P, P), P),
    pub find_entity: unsafe extern "C" fn(Text) -> P,
}

pub(super) static HOOKS: Hooks = Hooks {
    line_of_sight: rays::line_of_sight_hook,
    script_line_of_sight: rays::script_line_of_sight_hook,
    player_looks_at: rays::player_looks_at_hook,
    entities_collide: rays::entities_collide_hook,
    closest_body_callback: rays::closest_body_callback_hook,
    closest_body: rays::closest_body_hook,
    for_matching: rays::for_matching_hook,
    find_entity: rays::find_entity_hook,
    on_interact: on_interact_hook,
    create_area_body: create_area_body_hook,
    clear_ids,
    register_bodies: register_bodies_hook,
    object_id: object_id_hook,
    object_from_id: object_from_id_hook,
    closest_entity: closest_entity_hook,
    point_in_obb: point_in_obb_hook,
    entity_boxes: entity_boxes_hook,
    shape_boxes: shape_boxes_hook,
    create_liquid: liquid::create_liquid,
    place_liquid: liquid::place_liquid,
    update_liquid: liquid::update_liquid,
    update_check_collision: sight::update_check_collision,
    liquid_surface: liquid::liquid_surface_of_player,
    is_on_screen: sight::is_on_screen_hook,
    in_player_los: sight::in_player_los_hook,
    ray_hits_entity: sight::ray_hits_entity_hook,
    obb_overlap: sight::obb_overlap_hook,
};

fn names_at<'a>(ent: P) -> &'a mut Names {
    unsafe { &mut *(host().names)(ent) }
}

pub(super) fn map_of(ent: P) -> usize {
    unsafe { (host().map_or_current)(ent) }
}

pub(super) fn entities(map: usize) -> Vec<(usize, *mut Core, *const Names)> {
    unsafe { &*(host().roster)(map) }.snapshot()
}

pub(super) fn bodies_of<'a>(ent: P) -> &'a [usize] {
    let mut n = 0;
    let p = unsafe { (host().bodies)(ent, &mut n) };
    if p.is_null() {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(p, n) }
    }
}

pub(super) fn call_map(map: usize, decl: &str, args: &[Arg]) {
    let decl = Text::new(decl.as_bytes());
    unsafe { (host().call_map)(map, decl, args.as_ptr(), args.len()) };
}

struct Connection {
    name: Vec<u8>,
    states_used: i32,
    invert: bool,
}

unsafe extern "C" fn push_connection(user: P, name: Text, states_used: i32, invert: bool) {
    let out = unsafe { &mut *user.cast::<Vec<Connection>>() };
    out.push(Connection {
        name: unsafe { crate::string_ffi::units(name.p, name.n) }.to_vec(),
        states_used,
        invert,
    });
}

pub(super) fn change_connection_state(ent: P, state: i32) {
    let map = map_of(ent);
    if map == 0 {
        return;
    }
    let own = names_at(ent);
    let name = own.str_at(NAME).to_vec();
    let callback = own.str_at(CONNECTION_CALLBACK).to_vec();
    if !callback.is_empty() {
        let decl = format!(
            "void {}(const tString &in, int)",
            String::from_utf8_lossy(&callback)
        );
        call_map(map, &decl, &[Arg::string(&name), Arg::int(state)]);
    }
    let mut connections: Vec<Connection> = Vec::new();
    unsafe { (host().connections)(ent, push_connection, (&raw mut connections).cast()) };
    for conn in connections {
        let Some(sent) = connection_state(state, conn.states_used, conn.invert) else {
            continue;
        };
        for (other, _, names) in entities(map) {
            let other = other as P;
            if other != ent && matches_wildcard(&conn.name, unsafe { &*names }.str_at(NAME)) {
                script_call(
                    other,
                    "void OnConnectionStateChange(iLuxEntity@ apEntity, int alState)",
                    &[Arg::address(ent), Arg::int(sent)],
                    std::ptr::null_mut(),
                );
            }
        }
    }
}

pub(super) fn on_interact(ent: P, kind: i32, body: P, focus: &Vector3f, data: &[u8]) -> bool {
    let own = names_at(ent);
    let callback = own.str_at(INTERACT_CALLBACK).to_vec();
    if !callback.is_empty() {
        let name = own.str_at(NAME).to_vec();
        if core_at(ent).mbInteractCallbackAutoRemove {
            own.clear_str(INTERACT_CALLBACK);
        }
        let map = map_of(ent);
        if map != 0 {
            let decl = format!(
                "void {}(const tString &in)",
                String::from_utf8_lossy(&callback)
            );
            call_map(map, &decl, &[Arg::string(&name)]);
        }
    }
    let mut ret = false;
    script_call(
        ent,
        "bool OnInteract(int, iPhysicsBody@, const cVector3f &in, const tString&in)",
        &[
            Arg::int(kind),
            Arg::address(body),
            Arg::address(std::ptr::from_ref(focus).cast_mut().cast()),
            Arg::string(data),
        ],
        &mut ret,
    );
    ret
}

unsafe extern "C" fn on_interact_hook(
    ent: P,
    kind: i32,
    body: P,
    focus: *const Vector3f,
    data: Text,
) -> bool {
    let data = unsafe { crate::string_ffi::units(data.p, data.n) };
    on_interact(ent, kind, body, unsafe { &*focus }, data)
}

unsafe extern "C" fn create_area_body_hook(ent: P, world: P) {
    if world.is_null() || !bodies_of(ent).is_empty() {
        return;
    }
    let core = core_at(ent);
    let (matrix, size) = geom::area_body(&core.m_mtxOnLoad, core.mvSize);
    unsafe { (host().create_area_body)(ent, world, &matrix, &size) };
}

struct HostIds;

impl IdHost for HostIds {
    fn alive(&mut self, obj: usize, ty: &[u8], creation: i32) -> bool {
        unsafe { (host().object_alive)(obj, Text::new(ty), creation) }
    }

    fn creation_id(&mut self, obj: usize) -> i32 {
        unsafe { (host().sound_creation_id)(obj) }
    }

    fn cast_entity(&mut self, obj: usize, ty: &[u8]) -> usize {
        unsafe { (host().cast_entity)(obj, Text::new(ty)) }
    }

    fn cast_joint(&mut self, obj: usize, ty: &[u8]) -> usize {
        unsafe { (host().cast_joint)(obj, Text::new(ty)) }
    }
}

static IDS: LazyLock<Mutex<Ids>> = LazyLock::new(|| {
    let random = std::hash::RandomState::new().hash_one(0u8);
    Mutex::new(Ids::new((random & 0x3fff_ffff) as i32 + 1))
});

fn ids() -> MutexGuard<'static, Ids> {
    IDS.lock().unwrap_or_else(PoisonError::into_inner)
}

extern "C" fn clear_ids() {
    ids().clear();
}

unsafe extern "C" fn register_bodies_hook(ents: *const P, n: usize) {
    let ents = if ents.is_null() {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(ents, n) }
    };
    let bodies: Vec<usize> = ents
        .iter()
        .flat_map(|&e| bodies_of(e).iter().copied())
        .collect();
    ids().register_bodies(&bodies);
}

pub(super) fn object_id(obj: usize, ty: &[u8]) -> OhplS3Id {
    ids().object_id(&mut HostIds, obj, ty)
}

pub(super) fn object_from_id(id: OhplS3Id, ty: &[u8]) -> usize {
    ids().object_from_id(&mut HostIds, id, ty)
}

unsafe extern "C" fn object_id_hook(obj: usize, ty: Text, out: *mut OhplS3Id) {
    let ty = unsafe { crate::string_ffi::units(ty.p, ty.n) };
    unsafe { out.write(object_id(obj, ty)) };
}

unsafe extern "C" fn object_from_id_hook(id: *const OhplS3Id, ty: Text) -> usize {
    let ty = unsafe { crate::string_ffi::units(ty.p, ty.n) };
    object_from_id(unsafe { *id }, ty)
}

fn shape_info(shape: P) -> Shape {
    let mut info = Shape::default();
    unsafe { (host().shape)(shape, &mut info) };
    info
}

fn body_shape(body: usize) -> P {
    unsafe { (host().body_shape)(body) }
}

pub(super) struct Found {
    pub(super) ent: P,
    pub(super) body: usize,
    pub(super) dist: f32,
    pub(super) is_entity: bool,
}

unsafe extern "C" fn push_hit(user: P, dist: f32, body: usize, _: *const Vector3f) {
    unsafe { &mut *user.cast::<Vec<(f32, usize)>>() }.push((dist, body));
}

fn contains(body: usize, point: Vector3f) -> bool {
    let shape = body_shape(body);
    if shape.is_null() {
        return false;
    }
    let world = unsafe { Body::from_entity(body) }.ent().world_matrix();
    let local = matrix_mul_vec(&matrix_inverse(&world), point);
    let half = mul3(shape_info(shape).size, 0.5);
    local.x.abs() <= half.x && local.y.abs() <= half.y && local.z.abs() <= half.z
}

pub(super) fn closest_entity(
    map: usize,
    start: Vector3f,
    dir: Vector3f,
    length: f32,
    kind: i32,
) -> Option<Found> {
    if map == 0 {
        return None;
    }
    let end = add3(start, mul3(dir, length));
    let mut hits: Vec<(f32, usize)> = Vec::new();
    let user = (&raw mut hits).cast();
    if !unsafe { (host().cast_ray)(map, &start, &end, push_hit, user) } {
        return None;
    }
    let ents = entities(map);
    for &(ent, core, _) in &ents {
        let core = unsafe { &*core };
        if core.meType == TYPE_AREA && core.mbActive {
            hits.extend(
                bodies_of(ent as P)
                    .iter()
                    .filter(|&&b| contains(b, start))
                    .map(|&b| (0.0, b)),
            );
        }
    }
    hits.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (dist, body) in hits {
        let handle = unsafe { Body::from_entity(body) };
        let ent = if handle.is_character() {
            let owner = unsafe { (host().character_owner)(body) };
            if owner.is_null() {
                continue;
            }
            owner
        } else {
            ents.iter()
                .find(|&&(e, ..)| bodies_of(e as P).contains(&body))
                .map_or(std::ptr::null_mut(), |&(e, ..)| e as P)
        };
        let is_world = ent.is_null() || {
            let class = names_at(ent).str_at(CLASS_NAME);
            class == b"StaticProp" || class == b"StaticCollider"
        };
        if is_world {
            if !handle.collide() {
                continue;
            }
            return Some(Found {
                ent: std::ptr::null_mut(),
                body,
                dist,
                is_entity: false,
            });
        }
        let core = core_at(ent);
        if !core.mbActive
            || (!handle.collide()
                && (core.mbInteractionDisabled || !can_interact(ent, kind, body as P)))
        {
            continue;
        }
        return Some(Found {
            ent,
            body,
            dist,
            is_entity: true,
        });
    }
    None
}

#[allow(clippy::too_many_arguments)]
unsafe extern "C" fn closest_entity_hook(
    map: usize,
    start: *const Vector3f,
    dir: *const Vector3f,
    length: f32,
    kind: i32,
    ent: *mut P,
    body: *mut usize,
    dist: *mut f32,
) -> bool {
    let Some(found) = closest_entity(map, unsafe { *start }, unsafe { *dir }, length, kind) else {
        return false;
    };
    unsafe {
        ent.write(found.ent);
        body.write(found.body);
        dist.write(found.dist);
    }
    found.is_entity
}

unsafe extern "C" fn point_in_obb_hook(b: *const Obb, p: *const Vector3f) -> bool {
    geom::point_in_obb(unsafe { &*b }, unsafe { *p })
}

pub(super) fn shape_boxes(shape: P, m: &Matrixf, out: &mut Vec<Obb>) {
    let info = shape_info(shape);
    match info.kind {
        SHAPE_COMPOUND => {
            for i in 0..info.subs {
                shape_boxes(unsafe { (host().sub_shape)(shape, i) }, m, out);
            }
        }
        SHAPE_NULL => {}
        _ => out.push(geom::matrix_obb(
            &matrix_mul(m, &info.offset),
            info.min,
            info.max,
        )),
    }
}

fn centred_box(centre: Vector3f, size: Vector3f) -> Obb {
    let half = mul3(size, 0.5);
    geom::aabb_to_obb(sub3(centre, half), add3(centre, half))
}

pub(super) fn entity_boxes(ent: P, shapes: bool) -> Vec<Obb> {
    let h = host();
    let core = core_at(ent);
    let mut out = Vec::new();
    let (mut min, mut max) = (Vector3f::default(), Vector3f::default());
    match core.meType {
        TYPE_PLAYER => {
            if unsafe { (h.player_box)(&mut min, &mut max) } {
                out.push(centred_box(min, max));
            }
        }
        TYPE_AREA | TYPE_LIQUID_AREA => {
            let mut m = Matrixf::default();
            unsafe { (h.get_matrix)(ent, &mut m) };
            out.push(geom::matrix_obb(
                &m,
                mul3(core.mvSize, -0.5),
                mul3(core.mvSize, 0.5),
            ));
        }
        _ => {
            for &body in bodies_of(ent) {
                let handle = unsafe { Body::from_entity(body) };
                if !handle.active() {
                    continue;
                }
                let shape = if shapes {
                    body_shape(body)
                } else {
                    std::ptr::null_mut()
                };
                if shape.is_null() {
                    unsafe { (h.body_bounds)(body, &mut min, &mut max) };
                    out.push(geom::aabb_to_obb(min, max));
                } else {
                    shape_boxes(shape, &handle.local_matrix(), &mut out);
                }
            }
            if out.is_empty() && unsafe { (h.mesh_bounds)(ent, &mut min, &mut max) } {
                out.push(geom::aabb_to_obb(min, max));
            }
        }
    }
    out
}

unsafe extern "C" fn shape_boxes_hook(shape: P, m: *const Matrixf, push: PushBox, user: P) {
    let mut out = Vec::new();
    shape_boxes(shape, unsafe { &*m }, &mut out);
    for b in out {
        unsafe { push(user, &b) };
    }
}

unsafe extern "C" fn entity_boxes_hook(ent: P, shapes: bool, push: PushBox, user: P) {
    for b in entity_boxes(ent, shapes) {
        unsafe { push(user, &b) };
    }
}
