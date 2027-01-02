use super::attach::{ohpl_se_attach_to, ohpl_se_body_by_name, ohpl_se_remove_attachment};
use super::driver::{Arg, Text};
use super::geom;
use super::interaction::{self, TYPE_AREA, TYPE_LIQUID_AREA, map_of};
use super::methods::{self, mh, names, ohpl_se_socket_node};
use super::natives::{core_at, ent_at, for_matching, has_type, host};
use super::rays;
use super::s3::OhplS3Id;
use crate::engine_api::body::Body;
use crate::math::{Matrixf, Vector3f, matrix_mul, matrix_mul_vec};
use crate::somascript::s2_as::{Engine, Frame, Kind, Soma};
use std::cell::Cell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

type P = *mut c_void;

const TYPE_PROP: i32 = 0;
const TYPE_CRITTER: i32 = 4;
const TYPE_AGENT: i32 = 5;
const MOVE_CALLBACK: usize = 10;
const ROTATE_CALLBACK: usize = 11;

const ID_TYPES: [&str; 23] = [
    "iEntity3D",
    "cMeshEntity",
    "cSubMeshEntity",
    "iLight",
    "cLightPoint",
    "cLightSpot",
    "cLightBox",
    "cLightMaskBox",
    "cBillboard",
    "cBillboardGroup",
    "cLensFlare",
    "cBeam",
    "cParticleSystem",
    "cGuiSetEntity",
    "iRopeEntity",
    "cClothEntity",
    "cFogArea",
    "cExposureArea",
    "cForceField",
    "cSoundEntity",
    "iPhysicsBody",
    "iPhysicsJoint",
    "iCharacterBody",
];

const ID_FUNCS: [(&str, &str); 20] = [
    ("iEntity3D", "Entity3D"),
    ("cMeshEntity", "MeshEntity"),
    ("cSubMeshEntity", "SubMeshEntity"),
    ("iLight", "Light"),
    ("cLightMaskBox", "LightMaskBox"),
    ("cBillboard", "Billboard"),
    ("cBillboardGroup", "BillboardGroup"),
    ("cLensFlare", "LensFlare"),
    ("cBeam", "Beam"),
    ("cParticleSystem", "ParticleSystem"),
    ("cGuiSetEntity", "GuiSetEntity"),
    ("iRopeEntity", "RopeEntity"),
    ("cClothEntity", "ClothEntity"),
    ("cFogArea", "FogArea"),
    ("cExposureArea", "ExposureArea"),
    ("cForceField", "ForceField"),
    ("cSoundEntity", "SoundEntity"),
    ("iPhysicsBody", "Body"),
    ("iPhysicsJoint", "Joint"),
    ("iCharacterBody", "CharacterBody"),
];

const SCENE_CASTS: [(&str, &str); 9] = [
    ("cSubMeshEntity", "ToSubMeshEntity(iEntity3D@ apEntity)"),
    ("cMeshEntity", "ToMeshEntity(iEntity3D@ apEntity)"),
    ("cBillboard", "ToBillboard(iEntity3D@ apEntity)"),
    ("cBeam", "ToBeam(iEntity3D@ apEntity)"),
    ("cSoundEntity", "ToSoundEntity(iEntity3D@ apEntity)"),
    ("cLightBox", "ToLightBox(iLight@ apLight)"),
    ("cLightDirectional", "ToLightDirectional(iLight@ apLight)"),
    ("cLightPoint", "ToLightPoint(iLight@ apLight)"),
    ("cLightSpot", "ToLightSpot(iLight@ apLight)"),
];

const JOINT_CASTS: [&str; 3] = ["Hinge", "Slider", "Ball"];

#[repr(C)]
pub struct WorldHost {
    pub vertex_buffer: unsafe extern "C" fn(P) -> P,
    pub buffer_bounds: unsafe extern "C" fn(P, *mut Vector3f, *mut Vector3f),
    pub anim_relative_time: unsafe extern "C" fn(P, i32, f32),
    pub body_extra: unsafe extern "C" fn(P, i32) -> P,
    pub custom_material: unsafe extern "C" fn(P, Text, Text),
    pub set_static_physics: unsafe extern "C" fn(P, bool),
    pub disable_collision_outside: unsafe extern "C" fn(P, bool),
    pub set_collide_character: unsafe extern "C" fn(usize, bool),
    pub collides_character: unsafe extern "C" fn(usize) -> bool,
    pub module_call: unsafe extern "C" fn(P, Text, *const Arg, usize),
    pub joint_type: unsafe extern "C" fn(P) -> i32,
}

static WORLD: AtomicPtr<WorldHost> = AtomicPtr::new(std::ptr::null_mut());
static EXTRA_OFFSET: AtomicUsize = AtomicUsize::new(0);
static mut INVALID_ID: OhplS3Id = OhplS3Id { a: 0, b: 0, c: 0 };

pub(super) fn set_host(world: *const WorldHost, extra_offset: usize) {
    WORLD.store(world.cast_mut(), Ordering::Relaxed);
    EXTRA_OFFSET.store(extra_offset, Ordering::Relaxed);
}

fn wh() -> &'static WorldHost {
    unsafe { &*WORLD.load(Ordering::Relaxed) }
}

fn current_map() -> usize {
    map_of(std::ptr::null_mut())
}

fn find(name: &[u8]) -> P {
    let map = current_map();
    if map == 0 {
        return std::ptr::null_mut();
    }
    unsafe { &*(host().roster)(map) }.by_name(name) as P
}

fn by_id(id: OhplS3Id) -> P {
    let map = current_map();
    if map == 0 {
        return std::ptr::null_mut();
    }
    unsafe { &*(host().roster)(map) }.by_id(super::ent_core::Id {
        a: id.a,
        b: id.b,
        c: id.c,
    }) as P
}

fn of_type(ent: P, kind: i32) -> P {
    if !ent.is_null() && core_at(ent).meType == kind {
        ent
    } else {
        std::ptr::null_mut()
    }
}

fn id_arg(f: &Frame, i: usize) -> OhplS3Id {
    unsafe { *f.obj_arg(i).cast::<OhplS3Id>() }
}

fn matrix_of(ent: P) -> Matrixf {
    let mut m = Matrixf::default();
    unsafe { (host().get_matrix)(ent, &mut m) };
    m
}

fn mesh_of(ent: P) -> Option<P> {
    let m = unsafe { (host().mesh)(ent) };
    (!m.is_null()).then_some(m)
}

fn has_entity_bodies(ent: P) -> impl Iterator<Item = Body> {
    interaction::bodies_of(ent)
        .iter()
        .map(|&b| unsafe { Body::from_entity(b) })
}

fn anim_of(ent: P, name: &[u8]) -> Option<(P, i32)> {
    let mesh = mesh_of(ent)?;
    let idx = if name.is_empty() {
        core_at(ent).mlCurrentAnim
    } else {
        ent_at(ent).anim_index(name)
    };
    (idx >= 0).then_some((mesh, idx))
}

fn socket_count(ent: P) -> i32 {
    (0..)
        .take_while(|&i| methods::socket(ent, i).is_some())
        .count() as i32
}

fn socket_named(ent: P, name: &[u8]) -> P {
    let found = (0..socket_count(ent))
        .find(|&i| methods::socket(ent, i).is_some_and(|s| methods::bytes(s.name) == name));
    match found {
        Some(i) => unsafe { ohpl_se_socket_node(ent, i) },
        None => std::ptr::null_mut(),
    }
}

fn move_linear(ent: P, f: &Frame) {
    core_at(ent)
        .mMove
        .start(*f.rf(0), f.arg(1), f.arg(2), f.arg(3), f.arg(4));
    names(ent).set_str(MOVE_CALLBACK, f.str_arg(5));
}

fn pivot(use_offset: bool, local: Vector3f) -> Vector3f {
    if use_offset {
        local
    } else {
        Vector3f::default()
    }
}

fn check_shape(ent: P, shape: P, m: &Matrixf) -> bool {
    if shape.is_null() || !core_at(ent).mbActive {
        return false;
    }
    let mut info = interaction::Shape::default();
    unsafe { (host().shape)(shape, &mut info) };
    let (min, max) = (info.min, info.max);
    let placed = geom::matrix_obb(&matrix_mul(m, &info.offset), min, max);
    let mut area = placed;
    area.half = crate::math::mul3(crate::math::sub3(max, min), 0.5);
    let [x, y, z, _] = m.m;
    area.axis = [
        crate::math::v3(x[0], y[0], z[0]),
        crate::math::v3(x[1], y[1], z[1]),
        crate::math::v3(x[2], y[2], z[2]),
    ];
    interaction::entity_boxes(ent, true)
        .iter()
        .any(|b| geom::obb_overlap(b, &area))
}

fn write_closest(out: P, dist: f32, body: usize, ent: P) {
    unsafe {
        out.byte_add(16).cast::<f32>().write_unaligned(dist);
        out.byte_add(24).cast::<usize>().write_unaligned(body);
        out.byte_add(32).cast::<P>().write_unaligned(ent);
    }
}

fn closest_entity(f: &Frame) {
    let found = interaction::closest_entity(current_map(), *f.rf(0), *f.rf(1), f.arg(2), f.arg(3));
    let out = f.handle_arg(5);
    if let Some(c) = &found
        && !out.is_null()
        && (c.is_entity || c.body != 0)
    {
        write_closest(out, c.dist, c.body, c.ent);
    }
    f.ret(found.is_some_and(|c| c.is_entity));
    f.release_handles();
}

fn closest_char_collider(
    from: Vector3f,
    dir: Vector3f,
    len: f32,
    dynamic: bool,
) -> Option<rays::Hit> {
    let map = current_map();
    if map == 0 {
        return None;
    }
    let to = crate::math::add3(from, crate::math::mul3(dir, len));
    rays::cast(map, from, to)?
        .into_iter()
        .filter(|h| {
            let body = unsafe { Body::from_entity(h.body) };
            (unsafe { (wh().collides_character)(h.body) })
                && !body.is_character()
                && (dynamic || body.mass() <= 0.0)
        })
        .min_by(|a, b| a.dist.total_cmp(&b.dist))
}

fn attach(
    name: &[u8],
    parent: P,
    body: P,
    socket: &[u8],
    r: bool,
    snap: bool,
    locked: bool,
) -> bool {
    let mut found = false;
    if !parent.is_null() {
        for_matching(name, |p| {
            unsafe { ohpl_se_attach_to(p, parent, body, Text::new(socket), r, snap, locked) };
            found = true;
        });
    }
    found
}

fn call_interact(ent: P, body_name: &[u8], offset: Vector3f, data: &[u8]) {
    let mut body = unsafe { (mh().main_body)(ent) };
    for &b in interaction::bodies_of(ent) {
        let name = methods::bytes(unsafe { (mh().body_name)(b as P) });
        let suffixed = name
            .strip_suffix(body_name)
            .is_some_and(|head| head.ends_with(b"_"));
        if !body_name.is_empty() && (name == body_name || suffixed) {
            body = b as P;
        }
    }
    let at = if body.is_null() {
        let m = matrix_of(ent);
        crate::math::v3(m.m[0][3], m.m[1][3], m.m[2][3])
    } else {
        unsafe { Body::from_entity(body as usize) }.world_position()
    };
    interaction::on_interact(ent, 0, body, &crate::math::add3(at, offset), data);
}

fn body_entity(body: usize) -> P {
    let map = current_map();
    if body == 0 || map == 0 {
        return std::ptr::null_mut();
    }
    interaction::entities(map)
        .into_iter()
        .map(|(e, ..)| e as P)
        .find(|&e| interaction::bodies_of(e).contains(&body))
        .unwrap_or(std::ptr::null_mut())
}

pub(super) fn register_mesh(e: Engine) {
    let s = Soma(e);
    s.method("cSubMesh", "iVertexBuffer@ GetVertexBuffer()", |f| {
        f.ret(unsafe { (wh().vertex_buffer)(f.this) })
    });
    for (decl, upper) in [
        ("const cVector3f& GetAABBMin()", false),
        ("const cVector3f& GetAABBMax()", true),
    ] {
        let out = Cell::new(Vector3f::default());
        s.method("iVertexBuffer", decl, move |f| {
            let (mut min, mut max) = (Vector3f::default(), Vector3f::default());
            unsafe { (wh().buffer_bounds)(f.this, &mut min, &mut max) };
            out.set(if upper { max } else { min });
            f.ret_ref(out.as_ptr());
        });
    }
    s.method("cMeshEntity", "int GetSocketNum()", |f| {
        f.ret(super::natives::mesh_owner(f.this).map_or(0, socket_count))
    });
    s.method(
        "cMeshEntity",
        "cNode3D@ GetSocketFromIndex(int alIdx)",
        |f| {
            let node = super::natives::mesh_owner(f.this)
                .map(|p| unsafe { ohpl_se_socket_node(p, f.arg(0)) });
            f.ret(node.unwrap_or(std::ptr::null_mut()))
        },
    );
    s.method(
        "cMeshEntity",
        "cNode3D@ GetSocket(const tString&in asName)",
        |f| {
            let node = super::natives::mesh_owner(f.this).map(|p| socket_named(p, f.str_arg(0)));
            f.ret(node.unwrap_or(std::ptr::null_mut()))
        },
    );
}

fn register_movement(e: Engine) {
    let s = Soma(e);
    const LINEAR: &str = "void MoveLinearTo(const cVector3f&in avGoal, float afAcc, float afMaxSpeed, float afSlowdownDist, bool abResetSpeed, const tString&in asCallback=\"\")";
    for t in ["cLuxProp", "cLuxArea"] {
        s.method(t, LINEAR, |f| move_linear(f.this, f));
        s.method(t, "void SetupCheckCollision(bool abCheckIfCenterInSide, bool abCheckDynamic, bool abCheckStatic, bool abCheckCharacters)", |f| {
            let c = core_at(f.this);
            c.mbCheckCenterInArea = f.arg(0);
            c.mbCheckDynamic = f.arg(1);
            c.mbCheckStatic = f.arg(2);
            c.mbCheckCharacters = f.arg(3);
        });
        s.method(t, "void MoveAngularTo(const cMatrixf&in a_mtxGoal, float afAcc, float afMaxSpeed, float afSlowdownDist, bool abResetSpeed, bool abUseOffset, const cVector3f &in avWorldOffset, const cVector3f &in avLocalOffset, const tString&in asCallback=\"\")", |f| {
            core_at(f.this).mRotate.align_to(
                f.rf(0),
                f.arg(1),
                f.arg(2),
                f.arg(3),
                f.arg(4),
                pivot(f.arg(5), *f.rf(7)),
            );
            names(f.this).set_str(ROTATE_CALLBACK, f.str_arg(8));
        });
        s.method(t, "void RotateAtSpeed( float afAcc, float afGoalSpeed, const cVector3f&in avAxis, bool abResetSpeed, bool abUseOffset, const cVector3f &in avWorldOffset, const cVector3f &in avLocalOffset)", |f| {
            core_at(f.this).mRotate.at_speed(
                f.arg(0),
                f.arg(1),
                *f.rf(2),
                f.arg(3),
                pivot(f.arg(4), *f.rf(6)),
            );
        });
    }
    s.method("cLuxLiquidArea", LINEAR, |f| move_linear(f.this, f));
    s.method("cLuxLiquidArea", "iPhysicsBody@ GetAreaBody()", |f| {
        f.ret(unsafe { (mh().main_body)(f.this) })
    });
    for t in super::natives::ENTITY_TYPES
        .into_iter()
        .filter(|t| has_type(e, t))
    {
        s.method(t, "bool CheckShapeCollision(iCollideShape @apShape, const cMatrixf &in a_mtxTransform, cLuxMap @apMap)", |f| {
            f.ret(check_shape(f.this, f.handle_arg(0), f.rf(1)));
            f.release_handles();
        });
    }
}

fn register_animation(s: &Soma) {
    s.func("void Entity_PlayAnimation(const tString &in asEntityName, const tString &in asAnimation, float afFadeTime=0.1f, bool abLoop=false, bool abPlayTransition=true, const tString &in asCallback = \"\")", |f| {
        let (anim, fade, looping, callback) = (f.str_arg(1), f.arg(2), f.arg(3), f.str_arg(5));
        for_matching(f.str_arg(0), |p| unsafe {
            (mh().play_animation)(p, Text::new(anim), fade, looping, Text::new(callback));
        });
    });
    s.func("void Entity_SetAnimationPaused(const tString &in asEntityName, const tString &in asAnimationName, bool abPaused = true)", |f| {
        let (anim, paused) = (f.str_arg(1), f.arg(2));
        for_matching(f.str_arg(0), |p| {
            if let Some((mesh, i)) = anim_of(p, anim) {
                unsafe { (mh().anim_pause)(mesh, i, paused) }
            }
        });
    });
    s.func("void Entity_SetAnimationRelativeTimePosition(const tString &in asEntityName, const tString &in asAnimationName, float afTimePos)", |f| {
        let (anim, at) = (f.str_arg(1), f.arg(2));
        for_matching(f.str_arg(0), |p| {
            if let Some((mesh, i)) = anim_of(p, anim) {
                unsafe { (wh().anim_relative_time)(mesh, i, at) }
            }
        });
    });
}

fn register_prop(e: Engine) {
    let s = Soma(e);
    e.reg_property(
        b"cEntityBodyExtraData",
        b"cMatrixf m_mtxLocalTransform",
        EXTRA_OFFSET.load(Ordering::Relaxed) as i32,
        0,
        false,
    );
    s.method(
        "cLuxProp",
        "cEntityBodyExtraData@ GetBodyExtraData(int alIdx)",
        |f| f.ret(unsafe { (wh().body_extra)(f.this, f.arg(0)) }),
    );
    s.method("cLuxProp", "void SetCustomMaterial(const tString&in asMaterial, const tString&in asSubmesh, bool abPreload=true)", |f| unsafe {
        (wh().custom_material)(f.this, Text::new(f.str_arg(0)), Text::new(f.str_arg(1)))
    });
    s.func("float Prop_GetHealth(const tString &in asPropName)", |f| {
        let p = find(f.str_arg(0));
        f.ret(if p.is_null() {
            0.0
        } else {
            core_at(p).mfHealth
        })
    });
    if has_type(e, "cLuxArea") {
        s.method("cLuxArea", "iPhysicsBody@ GetAreaBody()", |f| {
            f.ret(unsafe { (mh().main_body)(f.this) })
        });
    }
    if has_type(e, "cLuxProp") {
        s.method("cLuxProp", "void SetStaticPhysics(bool abX)", |f| unsafe {
            (wh().set_static_physics)(f.this, f.arg(0))
        });
        s.method(
            "cLuxProp",
            "void SetDisableCollisionUntilOutSidePlayer(bool abX)",
            |f| unsafe { (wh().disable_collision_outside)(f.this, f.arg(0)) },
        );
        s.method("cLuxProp", "void FadeInMeshEntity(float afTime)", |f| {
            fade_in_mesh(f.this, f.arg(0))
        });
    }
    s.func(
        "void Prop_DisableCollisionUntilOutsidePlayer(const tString &in asPropName)",
        |f| {
            for_matching(f.str_arg(0), |p| unsafe {
                (wh().disable_collision_outside)(p, true)
            })
        },
    );
    s.func_new(
        "void Prop_ClearVelocity(const tString &in asPropName)",
        |f| {
            for_matching(f.str_arg(0), |p| {
                for body in has_entity_bodies(p) {
                    body.set_linear_velocity(Vector3f::default());
                    body.set_angular_velocity(Vector3f::default());
                }
            })
        },
    );
    s.func(
        "void Prop_SetStaticPhysics(const tString &in asPropName, bool abX)",
        |f| {
            let on = f.arg(1);
            for_matching(f.str_arg(0), |p| unsafe {
                (wh().set_static_physics)(p, on)
            })
        },
    );
}

fn fade_in_mesh(ent: P, time: f32) {
    let c = core_at(ent);
    c.mfMeshFadeAlpha = 0.0;
    c.mfMeshFadeSpeed = if time > 0.0 { 1.0 / time } else { 1000.0 };
    if mesh_of(ent).is_some() {
        unsafe { (host().mesh_coverage)(ent, 0.0) }
    }
}

fn register_ids(e: Engine) {
    let s = Soma(e);
    s.method("tID", "bool opEquals(const tID &in) const", |f| {
        f.ret(*f.me::<OhplS3Id>() == *f.rf::<OhplS3Id>(0))
    });
    s.method("tID", "tID&opAssign(const tID &in)", |f| {
        *f.me::<OhplS3Id>() = *f.rf::<OhplS3Id>(0);
        f.ret_ref(f.this)
    });
    unsafe { e.reg_global_property(b"const tID tID_Invalid", (&raw mut INVALID_ID).cast()) };
}

fn register_entities(e: Engine) {
    let s = Soma(e);
    s.func(
        "cVector3f Entity_GetBodyOffset(const tString &in asEntityName)",
        |f| {
            let p = find(f.str_arg(0));
            let body = if p.is_null() {
                std::ptr::null_mut()
            } else {
                unsafe { (mh().main_body)(p) }
            };
            f.ret(if body.is_null() {
                Vector3f::default()
            } else {
                let local = unsafe { Body::from_entity(body as usize) }.local_matrix();
                matrix_mul_vec(&geom::rotation(&local), core_at(p).mvBodyOffset)
            })
        },
    );
    s.func("bool Entity_Exists(const tString &in asName)", |f| {
        f.ret(!find(f.str_arg(0)).is_null())
    });
    s.func("iLuxEntity@ Entity_CreateAtEntity(const tString &in asNewEntityName, const tString &in asEntityFile, const tString &in asTargetEntityName, bool abFullGameSave)", |f| {
        let target = find(f.str_arg(2));
        f.ret(if target.is_null() {
            target
        } else {
            let (name, file) = (Text::new(f.str_arg(0)), Text::new(f.str_arg(1)));
            let scale = crate::math::v3(1.0, 1.0, 1.0);
            unsafe { (host().create_entity)(current_map(), name, file, &matrix_of(target), &scale) }
        })
    });
    s.func("void Entity_Destroy(const tString &in asName)", |f| {
        let p = find(f.str_arg(0));
        if !p.is_null() {
            unsafe { (host().destroy_entity)(current_map(), p) }
        }
    });
    s.func("bool Entity_AttachToEntity(const tString &in asName, const tString &in asParentName, const tString &in asParentBodyName, bool abUseRotation, bool abSnapToParent=false, bool abLocked=false)", |f| {
        let parent = find(f.str_arg(1));
        let body = if parent.is_null() {
            parent
        } else {
            unsafe { ohpl_se_body_by_name(parent, Text::new(f.str_arg(2))) }
        };
        f.ret(attach(f.str_arg(0), parent, body, b"", f.arg(3), f.arg(4), f.arg(5)))
    });
    s.func("bool Entity_AttachToSocket(const tString &in asName, const tString &in asParentName, const tString &in asParentSocketName, bool abUseRotation, bool abSnapToParent=true)", |f| {
        let (parent, socket) = (find(f.str_arg(1)), f.str_arg(2));
        f.ret(attach(f.str_arg(0), parent, std::ptr::null_mut(), socket, f.arg(3), f.arg(4), false))
    });
    s.func(
        "bool Entity_RemoveEntityAttachment(const tString &in asName)",
        |f| {
            let mut found = false;
            for_matching(f.str_arg(0), |p| {
                unsafe { ohpl_se_remove_attachment(p) };
                found = true;
            });
            f.ret(found)
        },
    );
    register_state(&s);
}

fn register_state(s: &Soma) {
    s.func("void Entity_WakeUp(const tString&in asName)", |f| {
        for_matching(f.str_arg(0), |p| unsafe { (mh().wake)(p) })
    });
    s.func(
        "void Entity_SetAutoSleep(const tString&in asName, bool abX)",
        |f| {
            let on = f.arg(1);
            for_matching(f.str_arg(0), |p| unsafe { (mh().auto_sleep)(p, on) })
        },
    );
    s.func("void Entity_Sleep(const tString &in asName)", |f| {
        for_matching(f.str_arg(0), |p| core_at(p).mbSleeping = true)
    });
    macro_rules! flag {
        ($decl:literal, $field:ident) => {
            s.func($decl, |f| {
                let p = find(f.str_arg(0));
                f.ret(!p.is_null() && core_at(p).$field)
            });
        };
    }
    flag!(
        "bool Entity_IsSleeping(const tString &in asName)",
        mbSleeping
    );
    flag!(
        "bool Entity_GetAutoSleep(const tString &in asName)",
        mbAutoSleep
    );
    s.func(
        "void Prop_SetAllowMapTransfer(const tString &in asPropName, bool abX)",
        |f| {
            let on = f.arg(1);
            for_matching(f.str_arg(0), |p| core_at(p).mbAllowMapTransfer = on)
        },
    );
    s.func(
        "void Entity_SetActive(const tString &in asName, bool abActive)",
        |f| {
            let on = f.arg(1);
            for_matching(f.str_arg(0), |p| unsafe { (mh().set_active)(p, on) })
        },
    );
    s.func(
        "void Prop_SetActiveAndFade(const tString &in asPropName, bool abActive, float afFadeTime)",
        |f| {
            let on = f.arg(1);
            for_matching(f.str_arg(0), |p| unsafe { (mh().set_active)(p, on) })
        },
    );
    s.func(
        "void Entity_SetCollideCharacter(const tString &in asEntityName, bool abActive)",
        |f| {
            let on = f.arg(1);
            for_matching(f.str_arg(0), |p| {
                for &b in interaction::bodies_of(p) {
                    unsafe { (wh().set_collide_character)(b, on) }
                }
            })
        },
    );
    flag!("bool Entity_IsActive(const tString &in asName)", mbActive);
    s.func(
        "void Entity_SetInteractionDisabled(const tString &in asEntityName, bool abX)",
        |f| {
            let on = f.arg(1);
            for_matching(f.str_arg(0), |p| core_at(p).mbInteractionDisabled = on)
        },
    );
    s.func(
        "void Entity_SetMaxInteractionDistance(const tString &in asEntityName, float afDistance)",
        |f| {
            let far = f.arg(1);
            for_matching(f.str_arg(0), |p| core_at(p).mfMaxInteractDistance = far)
        },
    );
    flag!(
        "bool Entity_IsInteractedWith(const tString &in asName)",
        mbInteractedWith
    );
}

fn register_queries(e: Engine) {
    let s = Soma(e);
    s.func("bool cLux_CheckLineOfSight(const cVector3f&in avStart, const cVector3f&in avEnd, bool abCheckOnlyShadowCasters, bool abCheckOnlyStatic, iLuxEntity@ apSkipEntity=null)", |f| {
        f.ret(rays::script_line_of_sight(*f.rf(0), *f.rf(1), f.arg(2), f.arg(3), f.handle_arg(4)));
        f.release_handles();
    });
    s.method_new("cLuxUserModule", "void CheckLineOfSight(const tString&in asCallbackFunc, const cVector3f&in avStart, const cVector3f&in avEnd, bool abCheckOnlyShadowCasters, bool abCheckStaticOnly, int alUserValue = 0, iLuxEntity@ apSkipEntity = null)", |f| {
        let clear = rays::script_line_of_sight(*f.rf(1), *f.rf(2), f.arg(3), f.arg(4), f.handle_arg(6));
        let decl = format!("void {}(bool, int)", String::from_utf8_lossy(f.str_arg(0)));
        let args = [Arg::boolean(clear), Arg::int(f.arg(5))];
        unsafe { (wh().module_call)(f.this, Text::new(decl.as_bytes()), args.as_ptr(), args.len()) };
        f.release_handles();
    });
    s.func("bool cLux_GetClosestEntity(const cVector3f&in avStart,const cVector3f&in avDir, float afRayLength, int alIteractType, bool abCheckLineOfSight, cLuxClosestEntityData @apOutput)", closest_entity);
    s.func("iPhysicsBody@ cLux_GetClosestBody(const cVector3f&in avStart,const cVector3f&in avDir, float afRayLength, float &out afDistance, cVector3f &out avSurfaceNormal)", |f| {
        let (body, dist, normal) = rays::closest_body(*f.rf(0), *f.rf(1), f.arg(2)).unwrap_or_default();
        *f.rm::<f32>(3) = dist;
        *f.rm::<Vector3f>(4) = normal;
        f.ret(body)
    });
    s.method("cLuxMap", "void GetClosestBody(const tString&in asCallbackFunc, const cVector3f&in avStart,const cVector3f&in avDir, float afRayLength)", |f| {
        let func = Text::new(f.str_arg(0));
        let none = std::ptr::null_mut();
        unsafe {
            rays::closest_body_callback_hook(none, f.this as usize, func, f.rf(1), f.rf(2), f.arg(3))
        }
    });
    s.func("bool cLux_GetClosestCharCollider(const cVector3f&in avStart,const cVector3f&in avDir, float afRayLength, bool abCheckDynamic, cLuxClosestCharCollider @apOutput)", |f| {
        let hit = closest_char_collider(*f.rf(0), *f.rf(1), f.arg(2), f.arg(3));
        let out = f.handle_arg(4);
        if let Some(h) = &hit
            && !out.is_null()
        {
            unsafe {
                out.byte_add(16).cast::<f32>().write_unaligned(h.dist);
                out.byte_add(20).cast::<Vector3f>().write_unaligned(h.normal);
                out.byte_add(32).cast::<usize>().write_unaligned(h.body);
            }
        }
        f.ret(hit.is_some());
        f.release_handles();
    });
}

fn register_object_ids(e: Engine) {
    for t in ID_TYPES {
        let decl = "tID GetID()";
        let Some(ty) = e.type_by_name(t.as_bytes()) else {
            continue;
        };
        if ty.has_method(decl.as_bytes()) {
            continue;
        }
        e.reg_method(
            t.as_bytes(),
            decl.as_bytes(),
            Kind::Plain,
            Box::new(move |f| f.ret(interaction::object_id(f.this as usize, t.as_bytes()))),
        );
    }
    let s = Soma(e);
    for (t, suffix) in ID_FUNCS {
        s.func_new(&format!("{t}@ cLux_ID_{suffix}(tID aID)"), move |f| {
            f.ret(interaction::object_from_id(id_arg(f, 0), t.as_bytes()))
        });
    }
}

fn register_typed(e: Engine) {
    let s = Soma(e);
    for (t, suffix, kind) in [
        ("cLuxProp", "Prop", TYPE_PROP),
        ("cLuxArea", "Area", TYPE_AREA),
        ("cLuxLiquidArea", "LiquidArea", TYPE_LIQUID_AREA),
        ("cLuxCritter", "Critter", TYPE_CRITTER),
        ("cLuxAgent", "Agent", TYPE_AGENT),
    ] {
        s.func(&format!("{t}@ cLux_ID_{suffix}(tID aID)"), move |f| {
            f.ret(of_type(by_id(id_arg(f, 0)), kind))
        });
        s.func(
            &format!("{t}@ cLux_To{suffix}(iLuxEntity @apEntity)"),
            move |f| {
                f.ret(of_type(f.handle_arg(0), kind));
                f.release_handles();
            },
        );
    }
    s.func("iLuxEntity@ cLux_ID_Entity(tID aID)", |f| {
        f.ret(by_id(id_arg(f, 0)))
    });
    s.func(
        "iLuxEntity@ cLux_GetBodyEntity(iPhysicsBody @apBody)",
        |f| {
            f.ret(body_entity(f.handle_arg(0) as usize));
            f.release_handles();
        },
    );
    s.func(
        "bool Entity_GetCollide(const tString &in asEntityA, const tString &in asEntityB)",
        |f| {
            let (a, b) = (find(f.str_arg(0)), find(f.str_arg(1)));
            f.ret(!a.is_null() && !b.is_null() && rays::entities_collide(a, b))
        },
    );
    for (t, cast) in SCENE_CASTS {
        s.func(&format!("{t}@ cScene_{cast}"), move |f| {
            let p = f.handle_arg(0) as usize;
            let out = if p == 0 {
                0
            } else {
                unsafe { (host().cast_entity)(p, Text::new(t.as_bytes())) }
            };
            f.ret(out);
            f.release_handles();
        });
    }
    for kind in JOINT_CASTS {
        let t = format!("iPhysicsJoint{kind}");
        s.func(
            &format!("{t}@ cPhysics_ToJoint{kind}(iPhysicsJoint@ apJoint)"),
            move |f| {
                let j = f.handle_arg(0) as usize;
                let out = if j == 0 {
                    0
                } else {
                    unsafe { (host().cast_joint)(j, Text::new(t.as_bytes())) }
                };
                f.ret(out);
                f.release_handles();
            },
        );
    }
    for t in [
        "iPhysicsJoint",
        "iPhysicsJointHinge",
        "iPhysicsJointSlider",
        "iPhysicsJointBall",
    ] {
        s.method_new(t, "ePhysicsJointType GetType()", |f| {
            f.ret(unsafe { (wh().joint_type)(f.this) })
        });
    }
    s.func("void Entity_CallEntityInteract(const tString &in asName, const tString &in asBodyName = \"\", const cVector3f &in avFocusBodyOffset = cVector3f_Zero, const tString &in asData = \"\")", |f| {
        let (body, offset, data) = (f.str_arg(1), *f.rf(2), f.str_arg(3));
        for_matching(f.str_arg(0), |p| call_interact(p, body, offset, data));
    });
}

pub(super) fn register(e: Engine) {
    register_movement(e);
    register_animation(&Soma(e));
    register_prop(e);
    register_ids(e);
    register_entities(e);
    register_queries(e);
    register_object_ids(e);
    register_typed(e);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::v3;
    use crate::somaent::driver::tests::take;
    use crate::somaent::fake::{FakeEnt, PHYSICS};
    use crate::somascript::s2_as::testreg;

    fn native(decl_start: &str, register: impl FnOnce(&Soma)) -> testreg::Entry {
        register(&Soma(Engine(std::ptr::null_mut())));
        let all = testreg::REG.with(|r| std::mem::take(&mut *r.borrow_mut()));
        all.into_iter()
            .find(|e| e.1.starts_with(decl_start.as_bytes()))
            .unwrap()
    }

    fn call(entry: &testreg::Entry, this: P, args: &[*mut c_void]) {
        let mut f = Frame::mock(this, std::ptr::null_mut());
        for (i, &a) in args.iter().enumerate() {
            f.set_slot(i, a);
        }
        testreg::call(&entry.2, &f);
    }

    fn slot<T>(v: &mut T) -> *mut c_void {
        std::ptr::from_mut(v).cast()
    }

    #[test]
    fn move_angular_native_ignores_the_offset_unless_asked_to_use_it() {
        let mut e = FakeEnt::new();
        let entry = native("void MoveAngularTo", |s| register_movement(s.0));
        let mut goal = Matrixf::default();
        let (mut world, mut local) = (v3(9.0, 9.0, 9.0), v3(1.0, 2.0, 3.0));
        let (mut goal_p, mut world_p, mut local_p) =
            (&raw mut goal, &raw mut world, &raw mut local);
        let name = b"done".to_vec();
        let (mut one, mut reset) = (1.0f32, false);
        for use_offset in [false, true] {
            let mut on = use_offset;
            let mut text_ref: &[u8] = &name;
            let mut text = &raw mut text_ref;
            call(
                &entry,
                e.ptr(),
                &[
                    slot(&mut goal_p),
                    slot(&mut one),
                    slot(&mut one),
                    slot(&mut one),
                    slot(&mut reset),
                    slot(&mut on),
                    slot(&mut world_p),
                    slot(&mut local_p),
                    slot(&mut text),
                ],
            );
            let want = if use_offset {
                local
            } else {
                Vector3f::default()
            };
            assert_eq!(e.core.mRotate.pivot, want);
            assert_eq!(e.names.str_at(ROTATE_CALLBACK), name);
        }
    }

    #[test]
    fn shape_check_follows_the_transform_rotation() {
        let mut e = FakeEnt::named("zone");
        e.core.meType = TYPE_AREA;
        e.core.mvSize = v3(1.0, 1.0, 1.0);
        let shape = PHYSICS.with_borrow_mut(|p| {
            p.add_shape(
                interaction::Shape {
                    offset: crate::math::IDENTITY,
                    min: v3(-5.0, -0.1, -0.1),
                    max: v3(5.0, 0.1, 0.1),
                    ..Default::default()
                },
                Vec::new(),
            )
        }) as P;
        let mut m = crate::math::IDENTITY;
        m.m[1][3] = 4.0;
        assert!(!check_shape(e.ptr(), shape, &m));
        (m.m[0][0], m.m[0][1], m.m[1][0], m.m[1][1]) = (0.0, -1.0, 1.0, 0.0);
        assert!(check_shape(e.ptr(), shape, &m));
        e.core.mbActive = false;
        assert!(!check_shape(e.ptr(), shape, &m));
        take();
    }

    #[test]
    fn animation_target_defaults_to_the_current_one() {
        let mut e = FakeEnt::new();
        e.core.mlCurrentAnim = -1;
        assert!(anim_of(e.ptr(), b"").is_none());
        e.core.mlCurrentAnim = 2;
        assert_eq!(anim_of(e.ptr(), b"").map(|a| a.1), Some(2));
        assert_eq!(anim_of(e.ptr(), b"walk").map(|a| a.1), Some(3));
    }

    #[test]
    fn mesh_fade_in_speed_is_instant_for_zero_time() {
        let mut e = FakeEnt::new();
        e.core.mfMeshFadeAlpha = 1.0;
        fade_in_mesh(e.ptr(), 4.0);
        assert_eq!(
            (e.core.mfMeshFadeAlpha, e.core.mfMeshFadeSpeed),
            (0.0, 0.25)
        );
        fade_in_mesh(e.ptr(), 0.0);
        assert_eq!(e.core.mfMeshFadeSpeed, 1000.0);
        assert_eq!(take(), ["mesh 0", "mesh 0"]);
    }

    #[test]
    fn closest_entity_data_is_written_at_the_script_struct_offsets() {
        let mut data = [0u64; 5];
        write_closest(data.as_mut_ptr().cast(), 2.5, 7, 9 as P);
        let [_, _, dist, body, ent] = data;
        assert_eq!((dist as u32, body, ent), (2.5f32.to_bits(), 7, 9));
    }

    #[test]
    fn attach_without_a_parent_reports_failure() {
        let none = std::ptr::null_mut();
        assert!(!attach(b"*", none, none, b"", false, false, false));
    }
}
