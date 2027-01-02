use super::attach::{
    ohpl_se_attach_to, ohpl_se_body_by_name, ohpl_se_remove_attachment, ohpl_se_update_attachment,
};
use super::driver::{Arg, Text};
use super::ent_core::{Core, Id};
use super::names::Names;
use super::natives::{core_at, host};
use super::rays;
use crate::math::{Matrixf, Vector2f, Vector3f};
use crate::math::{matrix_mul, matrix_scale};
use crate::script::addons::string::fmt_g;
use crate::somascript::s2_as::{Engine, Frame, Soma, str_bytes};
use crate::string::{float_to_string, floats_exact, int_to_string};
use crate::types::Color;
use std::ffi::c_void;
use std::sync::atomic::{AtomicPtr, Ordering};

type P = *mut c_void;

const CLASS_NAME: usize = 1;
const SCRIPT_CLASS_NAME: usize = 2;
const FILE_NAME: usize = 3;
const PARENT_NAME: usize = 4;
const ANIM_LOOP_SOUND: usize = 5;
const INTERACT_CALLBACK: usize = 6;
const ANIM_MESSAGE_CALLBACK: usize = 7;
const LOOK_AT_CALLBACK: usize = 8;
const CONNECTION_CALLBACK: usize = 9;
const ON_GUI_FUNC: usize = 13;

const TYPE_AGENT: i32 = 5;
const TYPE_PLAYER: i32 = 6;

const EVENT_PLAY_SOUND: i32 = 0;
const EVENT_CREATE_PARTICLE: i32 = 1;
const EVENT_MESSAGE: i32 = 3;
const EVENT_PLAY_LOOP: i32 = 4;
const EVENT_STOP_LOOP: i32 = 5;

const PART_LIGHT: i32 = 0;
const PART_PARTICLES: i32 = 1;
const PART_BILLBOARD: i32 = 2;
const PART_LENS_FLARE: i32 = 3;
const PART_SOUND: i32 = 4;

const JOINT_TYPES: [&str; 4] = [
    "iPhysicsJoint",
    "iPhysicsJointBall",
    "iPhysicsJointHinge",
    "iPhysicsJointSlider",
];

#[repr(C)]
pub struct Socket {
    pub(super) name: Text,
    bone: P,
    offset: Matrixf,
    node: P,
}

#[repr(C)]
#[derive(Default)]
pub struct AttachParts {
    pub(super) camera: usize,
    main_body: usize,
    mesh: usize,
    player_body: usize,
}

#[repr(C)]
pub struct MethodHost {
    str_ref: unsafe extern "C" fn(P, i32) -> P,
    var_ref: unsafe extern "C" fn(P, Text) -> P,
    script_class: unsafe extern "C" fn(P) -> Text,
    pub(super) set_active: unsafe extern "C" fn(P, bool),
    pub(super) set_matrix: unsafe extern "C" fn(P, *const Matrixf),
    set_saved: unsafe extern "C" fn(P, bool),
    set_effects: unsafe extern "C" fn(P, bool, bool),
    pub(super) enable_body: unsafe extern "C" fn(P),
    pub(super) release: unsafe extern "C" fn(P),
    pub(super) main_body: unsafe extern "C" fn(P) -> P,
    soma_body: unsafe extern "C" fn(P) -> P,
    pub(super) body_name: unsafe extern "C" fn(P) -> Text,
    body_id: unsafe extern "C" fn(P) -> i32,
    joints: unsafe extern "C" fn(P, *mut usize) -> *const P,
    pub(super) wake: unsafe extern "C" fn(P),
    pub(super) auto_sleep: unsafe extern "C" fn(P, bool),
    limit_max_speed: unsafe extern "C" fn(P, bool) -> f32,
    set_limit_sound: unsafe extern "C" fn(P, bool, Text, f32, f32),
    sub_mesh: unsafe extern "C" fn(P, i32) -> P,
    pub(super) local_matrix: unsafe extern "C" fn(P, *mut Matrixf),
    world_matrix: unsafe extern "C" fn(P, *mut Matrixf),
    pub(super) set_entity_matrix: unsafe extern "C" fn(P, *const Matrixf),
    set_entity_position: unsafe extern "C" fn(P, *const Vector3f),
    add_child: unsafe extern "C" fn(P, P),
    pub(super) attach_parts: unsafe extern "C" fn(P, *mut AttachParts),
    call_int: unsafe extern "C" fn(P, Text, i32, P) -> i32,
    anim_playing: unsafe extern "C" fn(P) -> bool,
    pub(super) play_animation: unsafe extern "C" fn(P, Text, f32, bool, Text) -> i32,
    queue_animation: unsafe extern "C" fn(P, Text, bool),
    normalize_animations: unsafe extern "C" fn(P, bool),
    anim_state: unsafe extern "C" fn(P, i32) -> P,
    pub(super) anim_pause: unsafe extern "C" fn(P, i32, bool),
    anim_name: unsafe extern "C" fn(P, i32) -> Text,
    create_gui: unsafe extern "C" fn(P, *const Vector2f, *const Color, *const Color),
    setup_gui_screen: unsafe extern "C" fn(P, Text) -> bool,
    set_gui_3d: unsafe extern "C" fn(P, *const Color),
    pub(super) warning: unsafe extern "C" fn(Text),
    clear_gui_input: unsafe extern "C" fn(),
    set_input_focus: unsafe extern "C" fn(P, bool),
    script_focus: unsafe extern "C" fn() -> P,
    world_of_map: unsafe extern "C" fn(usize) -> P,
    world_of_mesh: unsafe extern "C" fn(P) -> P,
    create_sound: unsafe extern "C" fn(P, Text, Text, bool) -> P,
    create_particles: unsafe extern "C" fn(P, Text, Text) -> P,
    sound_entity: unsafe extern "C" fn(P) -> P,
    sound_exists: unsafe extern "C" fn(P, P, i32) -> bool,
    sound_fade: unsafe extern "C" fn(P, bool),
    dont_save: unsafe extern "C" fn(P),
    entity_name: unsafe extern "C" fn(P) -> Text,
    error: unsafe extern "C" fn(Text),
    part: unsafe extern "C" fn(P, i32, i32, *mut P, *mut Text) -> bool,
    add_connection: unsafe extern "C" fn(P, Text, Text, bool, i32),
    remove_connections: unsafe extern "C" fn(P, *const Text),
    add_collide: unsafe extern "C" fn(P, Text, Text),
    remove_collide: unsafe extern "C" fn(P, Text),
    has_collide: unsafe extern "C" fn(P) -> bool,
    pub(super) socket: unsafe extern "C" fn(P, i32, *mut Socket) -> bool,
    pub(super) new_socket_node: unsafe extern "C" fn(P, i32),
    set_node_matrix: unsafe extern "C" fn(P, *const Matrixf),
    bone_matrix: unsafe extern "C" fn(P, *mut Matrixf),
    bone_add: unsafe extern "C" fn(P, P),
}

static METHODS: AtomicPtr<MethodHost> = AtomicPtr::new(std::ptr::null_mut());

pub(super) fn set_host(m: *const MethodHost) {
    METHODS.store(m.cast_mut(), Ordering::Relaxed);
}

pub(super) fn mh() -> &'static MethodHost {
    unsafe { &*METHODS.load(Ordering::Relaxed) }
}

pub(super) fn bytes<'a>(t: Text) -> &'a [u8] {
    unsafe { crate::string_ffi::units(t.p, t.n) }
}

fn core<'a>(f: &Frame) -> &'a mut Core {
    core_at(f.this)
}

pub(super) fn names<'a>(ent: P) -> &'a mut Names {
    unsafe { &mut *(host().names)(ent) }
}

fn name_of(ent: P) -> Vec<u8> {
    names(ent).name().to_vec()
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

fn map_of(ent: P) -> usize {
    unsafe { (host().map_or_current)(ent) }
}

pub(super) fn bodies_of<'a>(ent: P) -> &'a [P] {
    let mut n = 0;
    let p = unsafe { (host().bodies)(ent, &mut n) };
    if p.is_null() {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(p.cast(), n) }
    }
}

fn joints_of<'a>(ent: P) -> &'a [P] {
    let mut n = 0;
    let p = unsafe { (mh().joints)(ent, &mut n) };
    if p.is_null() {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(p, n) }
    }
}

fn at(list: &[P], i: i32) -> P {
    usize::try_from(i)
        .ok()
        .and_then(|i| list.get(i))
        .copied()
        .unwrap_or(std::ptr::null_mut())
}

fn body_index(ent: P, name: &[u8]) -> i32 {
    let suffix = [b"_", name].concat();
    bodies_of(ent)
        .iter()
        .position(|&b| {
            let n = bytes(unsafe { (mh().body_name)(b) });
            n == name || n.ends_with(&suffix)
        })
        .map_or(-1, |i| i as i32)
}

fn body_from_id(ent: P, id: i32) -> P {
    bodies_of(ent)
        .iter()
        .copied()
        .find(|&b| unsafe { (mh().body_id)(b) } == id)
        .unwrap_or(std::ptr::null_mut())
}

fn parts(ent: P, kind: i32) -> impl Iterator<Item = (P, &'static [u8])> {
    (0..).map_while(move |i| {
        let mut p = std::ptr::null_mut();
        let mut n = Text::new(b"");
        unsafe { (mh().part)(ent, kind, i, &mut p, &mut n) }.then(|| (p, bytes(n)))
    })
}

fn part_named(ent: P, kind: i32, name: &[u8]) -> P {
    parts(ent, kind)
        .find(|(p, n)| !p.is_null() && n.ends_with(name))
        .map_or(std::ptr::null_mut(), |(p, _)| p)
}

fn set_mesh_scale(ent: P, scale: Vector3f) {
    let c = core_at(ent);
    let old = c.mvMeshScaleMul;
    if (scale.x, scale.y, scale.z) == (old.x, old.y, old.z) || mesh_of(ent).is_none() {
        return;
    }
    let mut new = scale;
    if new.x == 0.0 || new.y == 0.0 || new.z == 0.0 {
        (new.x, new.y, new.z) = (new.x + 0.001, new.y + 0.001, new.z + 0.001);
    }
    let rel = matrix_scale(Vector3f {
        x: new.x / old.x,
        y: new.y / old.y,
        z: new.z / old.z,
    });
    c.mvMeshScaleMul = new;
    for i in 0.. {
        let sub = unsafe { (mh().sub_mesh)(ent, i) };
        if sub.is_null() {
            break;
        }
        let mut local = Matrixf::default();
        unsafe { (mh().local_matrix)(sub, &mut local) };
        let mut m = matrix_mul(&local, &rel);
        (m.m[0][3], m.m[1][3], m.m[2][3]) = (local.m[0][3], local.m[1][3], local.m[2][3]);
        unsafe { (mh().set_entity_matrix)(sub, &m) };
    }
}

fn attach_entity(ent: P) -> P {
    let mut p = AttachParts::default();
    unsafe { (mh().attach_parts)(ent, &mut p) };
    let kind = core_at(ent).meType;
    let found = if p.camera != 0 {
        p.camera
    } else if kind != TYPE_AGENT && p.main_body != 0 {
        p.main_body
    } else if p.mesh != 0 {
        p.mesh
    } else if kind == TYPE_PLAYER {
        p.player_body
    } else {
        0
    };
    found as P
}

fn append_animation(ent: P, name: &[u8], looping: bool) {
    let name = Text::new(name);
    unsafe {
        if (mh().anim_playing)(ent) {
            (mh().queue_animation)(ent, name, looping);
        } else {
            (mh().play_animation)(ent, name, 0.0, looping, Text::new(b""));
        }
    }
}

fn play_entity_sound(ent: P, name: &[u8], file: &[u8], remove: bool, attach: bool) -> P {
    let map = map_of(ent);
    if map == 0 || file.is_empty() {
        return std::ptr::null_mut();
    }
    let full = [&name_of(ent)[..], b"_", name].concat();
    let sound = unsafe {
        let world = (mh().world_of_map)(map);
        (mh().create_sound)(world, Text::new(&full), Text::new(file), remove)
    };
    if sound.is_null() {
        return sound;
    }
    let entity = unsafe { (mh().sound_entity)(sound) };
    let parent = attach_entity(ent);
    if attach && !parent.is_null() {
        unsafe { (mh().add_child)(parent, entity) };
        return sound;
    }
    let mut m = matrix_of(ent);
    if !parent.is_null() {
        unsafe { (mh().world_matrix)(parent, &mut m) };
    }
    let pos = crate::math::translation(&m);
    unsafe { (mh().set_entity_position)(entity, &pos) };
    sound
}

fn set_limit_sound(joint: P, max: bool, sound: &[u8], min_speed: f32) {
    let mut max_speed = unsafe { (mh().limit_max_speed)(joint, max) };
    if max_speed <= min_speed {
        max_speed = min_speed + 10.0;
    }
    unsafe { (mh().set_limit_sound)(joint, max, Text::new(sound), min_speed, max_speed) };
}

fn create_and_setup_gui(
    ent: P,
    sub_mesh: &[u8],
    mul: &Color,
    clear: &Color,
    offline: &Color,
    size: &Vector2f,
) {
    if !gui_of(ent).is_null() {
        return;
    }
    let h = mh();
    unsafe {
        (h.create_gui)(ent, size, clear, offline);
        if (h.setup_gui_screen)(ent, Text::new(sub_mesh)) {
            (h.set_gui_3d)(ent, mul);
        } else {
            let message = [
                b"SOMA: GUI submesh '",
                sub_mesh,
                b"' not found on '",
                &name_of(ent),
                b"'\n",
            ]
            .concat();
            (h.warning)(Text::new(&message));
        }
    }
}

fn set_gui_focused(ent: P, focus: bool, mouse: bool) -> bool {
    let imgui = gui_of(ent);
    if imgui.is_null() {
        return false;
    }
    core_at(ent).mbGuiDirty = true;
    unsafe {
        (mh().clear_gui_input)();
        if focus {
            (mh().set_input_focus)(imgui, mouse);
        } else if (mh().script_focus)() == imgui {
            (mh().set_input_focus)(std::ptr::null_mut(), false);
        }
    }
    true
}

fn gui_of(ent: P) -> P {
    let mut g = super::driver::Gui {
        imgui: std::ptr::null_mut(),
        sub_mesh: std::ptr::null_mut(),
        sub_mesh_rendered: false,
    };
    unsafe { (host().gui)(ent, &mut g) };
    g.imgui.cast()
}

fn set_callback(ent: P, field: usize, func: &[u8]) {
    names(ent).set_str(field, func);
}

#[allow(clippy::too_many_arguments)]
fn set_look_at(ent: P, func: &[u8], auto: bool, centre: bool, ray: bool, max: f32, delay: f32) {
    set_callback(ent, LOOK_AT_CALLBACK, func);
    let c = core_at(ent);
    c.mbLookAtCallbackAutoRemove = auto;
    c.mbLookAtCheckCenter = centre;
    c.mbLookAtCheckRay = ray;
    c.mfLookAtMaxDistance = max;
    c.mfLookAtDelay = delay;
    c.mfLookAtCountdown = -1.0;
}

fn class_name_field(ent: P) -> usize {
    let class = bytes(unsafe { (mh().script_class)(ent) });
    if class.is_empty() {
        return CLASS_NAME;
    }
    names(ent).set_str(SCRIPT_CLASS_NAME, class);
    SCRIPT_CLASS_NAME
}

fn ret_str(f: &Frame, field: usize) {
    f.ret_ref(unsafe { (mh().str_ref)(f.this, field as i32) });
}

fn var_float(ent: P, key: &[u8]) -> f32 {
    unsafe { crate::resources::vars::vars((host().vars)(ent, false)) }.get_float(key, 1.0)
}

fn vector<const N: usize>(ent: P, key: &[u8]) -> [f32; N] {
    let mut v = [0.0; N];
    if !floats_exact(names(ent).var(key), &mut v) {
        v = [0.0; N];
    }
    v
}

fn file_string(v: &[f32]) -> Vec<u8> {
    let tokens: Vec<_> = v.iter().map(|&x| fmt_g(f64::from(x))).collect();
    tokens.join(&b' ')
}

fn set_var(ent: P, key: &[u8], value: Vec<u8>) {
    names(ent).set_var(key, value);
}

fn inc_vector<const N: usize>(ent: P, key: &[u8], by: [f32; N]) {
    let mut v = vector::<N>(ent, key);
    for (x, y) in v.iter_mut().zip(by) {
        *x += y;
    }
    set_var(ent, key, file_string(&v));
}

pub(super) fn socket(ent: P, i: i32) -> Option<Socket> {
    let mut s = Socket {
        name: Text::new(b""),
        bone: std::ptr::null_mut(),
        offset: Matrixf::default(),
        node: std::ptr::null_mut(),
    };
    unsafe { (mh().socket)(ent, i, &mut s) }.then_some(s)
}

fn sockets(ent: P) -> impl Iterator<Item = Socket> {
    (0..).map_while(move |i| socket(ent, i))
}

fn attach_event_entity(ent: P, socket_name: &[u8], entity: P) {
    let found = sockets(ent).find(|s| bytes(s.name) == socket_name);
    if let Some(s) = &found {
        unsafe { (mh().set_entity_matrix)(entity, &s.offset) };
        if !s.bone.is_null() {
            unsafe { (mh().bone_add)(s.bone, entity) };
            return;
        }
    }
    let parent = attach_entity(ent);
    if !parent.is_null() {
        unsafe { (mh().add_child)(parent, entity) };
    }
}

pub(super) fn socket_matrix(ent: P, name: &[u8]) -> Option<Matrixf> {
    let s = sockets(ent).find(|s| bytes(s.name) == name)?;
    let mut base = Matrixf::default();
    if !s.bone.is_null() {
        unsafe { (mh().bone_matrix)(s.bone, &mut base) };
    } else if let Some(mesh) = mesh_of(ent) {
        unsafe { (mh().world_matrix)(mesh, &mut base) };
    } else {
        base = matrix_of(ent);
    }
    Some(matrix_mul(&base, &s.offset))
}

fn update_socket_nodes(ent: P) {
    for s in sockets(ent).filter(|s| !s.node.is_null()) {
        if let Some(m) = socket_matrix(ent, bytes(s.name)) {
            unsafe { (mh().set_node_matrix)(s.node, &m) };
        }
    }
}

fn socket_node(ent: P, i: i32) -> P {
    let Some(s) = socket(ent, i) else {
        return std::ptr::null_mut();
    };
    if !s.node.is_null() {
        return s.node;
    }
    unsafe { (mh().new_socket_node)(ent, i) };
    update_socket_nodes(ent);
    socket(ent, i).map_or(std::ptr::null_mut(), |s| s.node)
}

fn loop_sound(ent: P, world: P, play: bool, value: &[u8]) -> Option<P> {
    let h = mh();
    let old = names(ent).loop_sound as P;
    let alive =
        !old.is_null() && unsafe { (h.sound_exists)(world, old, core_at(ent).mlAnimLoopSoundID) };
    let wanted = if play { value } else { b"" };
    if alive && wanted == names(ent).str_at(ANIM_LOOP_SOUND) {
        return None;
    }
    if alive {
        unsafe { (h.sound_fade)(old, false) };
    }
    names(ent).loop_sound = 0;
    set_callback(ent, ANIM_LOOP_SOUND, wanted);
    if wanted.is_empty() {
        return None;
    }
    let full = [&name_of(ent)[..], b"_LoopAnimSound"].concat();
    let sound = unsafe { (h.create_sound)(world, Text::new(&full), Text::new(wanted), true) };
    if sound.is_null() {
        return None;
    }
    unsafe { (h.sound_fade)(sound, true) };
    core_at(ent).mlAnimLoopSoundID = unsafe { (host().sound_creation_id)(sound as usize) };
    names(ent).loop_sound = sound as usize;
    Some(unsafe { (h.sound_entity)(sound) })
}

fn anim_message(ent: P, mesh: P, value: &[u8]) {
    let callback = names(ent).str_at(ANIM_MESSAGE_CALLBACK).to_vec();
    let map = map_of(ent);
    if map != 0 {
        let current = core_at(ent).mlCurrentAnim;
        let anim = if current >= 0 {
            bytes(unsafe { (mh().anim_name)(mesh, current) }).to_vec()
        } else {
            Vec::new()
        };
        let name = name_of(ent);
        let decl = [
            b"void ",
            &callback[..],
            b"(const tString &in, const tString &in, int)",
        ]
        .concat();
        let args = [
            Arg::string(&name),
            Arg::string(&anim),
            Arg::int(crate::string::token_to_int(value)),
        ];
        unsafe { (host().call_map)(map, Text::new(&decl), args.as_ptr(), args.len()) };
    }
    if core_at(ent).mbAnimMessageCallbackAutoRemove {
        set_callback(ent, ANIM_MESSAGE_CALLBACK, b"");
    }
}

fn animation_event(ent: P, mesh: P, kind: i32, value: &[u8], socket_name: &[u8]) {
    let h = mh();
    let world = unsafe { (h.world_of_mesh)(mesh) };
    let event_name = || [bytes(unsafe { (h.entity_name)(mesh) }), b"_AnimEvent"].concat();
    let created = match kind {
        EVENT_PLAY_SOUND if !value.is_empty() => {
            let name = event_name();
            let sound =
                unsafe { (h.create_sound)(world, Text::new(&name), Text::new(value), true) };
            if sound.is_null() {
                let message = [
                    b"Failed to play sound ",
                    value,
                    b" during animation event for MeshEntity ",
                    bytes(unsafe { (h.entity_name)(mesh) }),
                    b"\n",
                ]
                .concat();
                unsafe { (h.error)(Text::new(&message)) };
                None
            } else {
                Some(unsafe { (h.sound_entity)(sound) })
            }
        }
        EVENT_CREATE_PARTICLE if !value.is_empty() => {
            let name = event_name();
            Some(unsafe { (h.create_particles)(world, Text::new(&name), Text::new(value)) })
        }
        EVENT_PLAY_LOOP | EVENT_STOP_LOOP => loop_sound(ent, world, kind == EVENT_PLAY_LOOP, value),
        EVENT_MESSAGE if !names(ent).str_at(ANIM_MESSAGE_CALLBACK).is_empty() => {
            anim_message(ent, mesh, value);
            None
        }
        _ => None,
    };
    if let Some(entity) = created.filter(|e| !e.is_null()) {
        unsafe { (h.dont_save)(entity) };
        attach_event_entity(ent, socket_name, entity);
    }
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_destroy(ent: P, core: *mut Core, names: *mut Names) {
    unsafe {
        (mh().release)(ent);
        drop(Box::from_raw(core));
        drop(Box::from_raw(names));
    }
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_attach_entity(ent: P) -> P {
    attach_entity(ent)
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_animation_event(
    ent: P,
    mesh: P,
    kind: i32,
    value: Text,
    socket_name: Text,
) {
    animation_event(ent, mesh, kind, bytes(value), bytes(socket_name));
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_socket_matrix(ent: P, name: Text, out: *mut Matrixf) -> bool {
    let m = socket_matrix(ent, bytes(name));
    if let Some(m) = m {
        unsafe { *out = m };
    }
    m.is_some()
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_socket_node(ent: P, i: i32) -> P {
    socket_node(ent, i)
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_update_socket_nodes(ent: P) {
    update_socket_nodes(ent);
}

pub(super) fn register(e: Engine, t: &str) {
    let s = Soma(e);
    register_head(&s, t);
    super::natives::register_entity(e, t);
    register_identity(&s, t);
    register_bodies(&s, t);
    register_flags(&s, t);
    register_animation(&s, t);
    register_gui(&s, t);
    register_callbacks(&s, t);
    register_parts(&s, t);
    register_vars(&s, t);
    crate::somalux::s5_scriptable::register(e, t);
}

fn register_head(s: &Soma, t: &str) {
    s.method_new(t, "void GetClosestBody(const tString&in asCallbackFunc, const cVector3f&in avStart,const cVector3f&in avDir, float afRayLength)", |f| {
        unsafe {
            rays::closest_body_callback_hook(
                f.this,
                0,
                Text::new(f.str_arg(0)),
                f.rf(1),
                f.rf(2),
                f.arg(3),
            )
        }
    });
    s.method_new(t, "const tString& GetName()", |f| ret_str(f, 0));
}

fn register_identity(s: &Soma, t: &str) {
    s.method_new(t, "const tString& GetClassName()", |f| {
        ret_str(f, class_name_field(f.this))
    });
    s.method_new(t, "const tString& GetFileName()", |f| ret_str(f, FILE_NAME));
    s.method_new(t, "void SetActive(bool abX)", |f| unsafe {
        (mh().set_active)(f.this, f.arg(0))
    });
    s.method_new(t, "cLuxMap@ GetMap()", |f| {
        f.ret(unsafe { (host().own_map)(f.this) })
    });
    s.method_new(
        t,
        "void SetMatrix(const cMatrixf&in a_mtxTransform)",
        |f| unsafe { (mh().set_matrix)(f.this, f.rf(0)) },
    );
    s.method_new(t, "void SetPosition(const cVector3f&in avPos)", |f| {
        let v: Vector3f = *f.rf(0);
        let mut m = matrix_of(f.this);
        (m.m[0][3], m.m[1][3], m.m[2][3]) = (v.x, v.y, v.z);
        unsafe { (mh().set_matrix)(f.this, &m) };
    });
    s.method_new(t, "cMatrixf GetMatrix()", |f| f.ret(matrix_of(f.this)));
    s.method_new(t, "cVector3f GetPosition()", |f| {
        f.ret(crate::math::translation(&matrix_of(f.this)))
    });
    s.method_new(t, "void SetMeshScaleMul(const cVector3f&in avScale)", |f| {
        set_mesh_scale(f.this, *f.rf(0))
    });
    s.method_new(
        t,
        "void SetupParent(int alTypeId, tID alId, const tString &in asName)",
        |f| {
            let c = core(f);
            c.mlParentType = f.arg(0);
            c.mParentID = unsafe { *f.obj_arg(1).cast::<Id>() };
            set_callback(f.this, PARENT_NAME, f.str_arg(2));
        },
    );
    s.method_new(t, "const tString& GetParentName()", |f| {
        ret_str(f, PARENT_NAME)
    });
    s.method_new(t, "float GetEffectsOnTime()", |f| {
        f.ret(var_float(f.this, b"EffectsOnTime"))
    });
    s.method_new(t, "float GetEffectsOffTime()", |f| {
        f.ret(var_float(f.this, b"EffectsOffTime"))
    });
}

fn register_bodies(s: &Soma, t: &str) {
    s.method_new(t, "int GetBodyNum()", |f| {
        f.ret(bodies_of(f.this).len() as i32)
    });
    s.method_new(t, "iPhysicsBody@ GetBody(int alIdx)", |f| {
        f.ret(at(bodies_of(f.this), f.arg(0)))
    });
    s.method_new(t, "iPhysicsBody@ GetMainBody()", |f| {
        let mut b = unsafe { (mh().main_body)(f.this) };
        if b.is_null() {
            b = unsafe { (mh().soma_body)(f.this) };
        }
        f.ret(b)
    });
    s.method_new(
        t,
        "void AttachToEntity(iLuxEntity@ apEntity, iPhysicsBody@ apTargetBody, bool abUseRotation, bool abSnapToParent, bool abLocked=false)",
        |f| {
            unsafe {
                ohpl_se_attach_to(f.this, f.handle_arg(0), f.handle_arg(1), Text::new(b""), f.arg(2), f.arg(3), f.arg(4))
            };
            f.release_handles();
        },
    );
    s.method_new(
        t,
        "void AttachToSocket(iLuxEntity@ apEntity, const tString&in asSocket, bool abUseRotation, bool abSnapToParent, bool abLocked=false)",
        |f| {
            unsafe {
                ohpl_se_attach_to(f.this, f.handle_arg(0), std::ptr::null_mut(), Text::new(f.str_arg(1)), f.arg(2), f.arg(3), f.arg(4))
            };
            f.release_handles();
        },
    );
    s.method_new(t, "void UpdateEntityAttachment()", |f| unsafe {
        ohpl_se_update_attachment(f.this)
    });
    s.method_new(t, "void RemoveEntityAttachment()", |f| unsafe {
        ohpl_se_remove_attachment(f.this)
    });
    s.method_new(
        t,
        "int GetBodyIndexFromName(const tString&in asName)",
        |f| f.ret(body_index(f.this, f.str_arg(0))),
    );
    s.method_new(t, "iPhysicsBody@ GetBodyFromID(int alID)", |f| {
        f.ret(body_from_id(f.this, f.arg(0)))
    });
    s.method_new(
        t,
        "iPhysicsBody@ GetBodyFromName(const tString&in asName)",
        |f| f.ret(unsafe { ohpl_se_body_by_name(f.this, Text::new(f.str_arg(0))) }),
    );
    s.method_new(t, "cMeshEntity@ GetMeshEntity()", |f| {
        f.ret(unsafe { (host().mesh)(f.this) })
    });
    s.method_new(t, "int GetJointNum()", |f| {
        f.ret(joints_of(f.this).len() as i32)
    });
    s.method_new(t, "iPhysicsJoint@ GetJoint(int alIdx)", |f| {
        f.ret(at(joints_of(f.this), f.arg(0)))
    });
    s.method_new(t, "void WakeUp()", |f| unsafe { (mh().wake)(f.this) });
    for joint in JOINT_TYPES {
        s.method_new(
            joint,
            "void SetMinLimitSound(const tString&in asSound, float afMinSpeed)",
            |f| set_limit_sound(f.this, false, f.str_arg(0), f.arg(1)),
        );
        s.method_new(
            joint,
            "void SetMaxLimitSound(const tString&in asSound, float afMinSpeed)",
            |f| set_limit_sound(f.this, true, f.str_arg(0), f.arg(1)),
        );
    }
    s.method_new(t, "void SetAutoSleep(bool abX)", |f| unsafe {
        (mh().auto_sleep)(f.this, f.arg(0))
    });
}

fn register_flags(s: &Soma, t: &str) {
    s.method_new(t, "void SetSaveDataIsUpdated(bool abX)", |_| {});
    s.method_new(t, "void SetScriptableIsSaved(bool abX)", |f| unsafe {
        (mh().set_saved)(f.this, f.arg(0))
    });
    s.method_new(t, "void SetFullGameSave(bool abX)", |_| {});
    s.method_new(t, "void SetIgnoreDynamicAvoidance(bool abX)", |_| {});
    if t == "cLuxProp" {
        s.method_new(t, "void SetUseCustomBreakBehaviour(bool abX)", |_| {});
    }
    s.method_new(t, "void EnableBodyCollisionCallback()", |_| {});
    s.method_new(t, "iEntity3D@ GetAttachEntity()", |f| {
        f.ret(attach_entity(f.this))
    });
    s.method_new(t, "cMaterial@ GetBaseMaterial()", |f| {
        let sub = unsafe { (mh().sub_mesh)(f.this, 0) };
        f.ret(if sub.is_null() {
            sub
        } else {
            unsafe { (host().material)(sub, false) }
        })
    });
    s.method_new(
        t,
        "int GetInteractIconId(int alType, iPhysicsBody@ apBody)",
        |f| {
            let decl = Text::new(b"int GetInteractIconId(int, iPhysicsBody@)");
            f.ret(unsafe { (mh().call_int)(f.this, decl, f.arg(0), f.handle_arg(1)) });
            f.release_handles();
        },
    );
}

fn register_animation(s: &Soma, t: &str) {
    s.method_new(
        t,
        "int PlayAnimation(const tString&in asName, float afFadeTime=0.3f, bool abLoop=false, bool abPlayTransition=true, const tString&in asCallback=\"\", bool abGlobalSpace=false)",
        |f| {
            let global: bool = f.arg(5);
            let c = core(f);
            if global && !c.mbGlobalSpaceAnim && let Some(mesh) = mesh_of(f.this) {
let m = matrix_scale(c.mvScale);
                    unsafe { (mh().set_entity_matrix)(mesh, &m) };
}
            c.mbGlobalSpaceAnim = global;
            f.ret(unsafe {
                (mh().play_animation)(f.this, Text::new(f.str_arg(0)), f.arg(1), f.arg(2), Text::new(f.str_arg(4)))
            });
        },
    );
    s.method_new(
        t,
        "void AppendAnimation(const tString&in asName, bool abLoop)",
        |f| append_animation(f.this, f.str_arg(0), f.arg(1)),
    );
    s.method_new(t, "bool GetAnimationIsPlaying()", |f| {
        f.ret(unsafe { (mh().anim_playing)(f.this) })
    });
    s.method_new(
        t,
        "void SetNormalizeAnimationWeights(bool abX)",
        |f| unsafe { (mh().normalize_animations)(f.this, f.arg(0)) },
    );
    s.method_new(t, "cAnimationState@ GetCurrentAnimationState()", |f| {
        let current = core(f).mlCurrentAnim;
        f.ret(match mesh_of(f.this) {
            Some(mesh) if current >= 0 => unsafe { (mh().anim_state)(mesh, current) },
            _ => std::ptr::null_mut(),
        })
    });
    s.method_new(t, "void SetCurrentAnimationPaused(bool abX)", |f| {
        let current = core(f).mlCurrentAnim;
        if let Some(mesh) = mesh_of(f.this)
            && current >= 0
        {
            unsafe { (mh().anim_pause)(mesh, current, f.arg(0)) };
        }
    });
}

fn register_gui(s: &Soma, t: &str) {
    s.method_new(
        t,
        "void CreateAndSetupGui(tString asSubmesh, const cColor&in aColorMul, const cColor&in aClearColor, const cColor&in aOfflineClearColor, const cVector2f&in avScreenSize)",
        |f| {
            let sub_mesh = unsafe { str_bytes(f.obj_arg(0)) };
            create_and_setup_gui(f.this, sub_mesh, f.rf(1), f.rf(2), f.rf(3), f.rf(4));
        },
    );
    s.method_new(
        t,
        "void SetOnGuiFunction(const tString&in asFunction)",
        |f| {
            set_callback(f.this, ON_GUI_FUNC, f.str_arg(0));
            core(f).mbGuiDirty = true;
        },
    );
    s.method_new(t, "bool HasActiveGui()", |f| {
        f.ret(!gui_of(f.this).is_null())
    });
    s.method_new(
        t,
        "bool SetGuiIsFocused(bool abX, bool abShowMouse=true)",
        |f| f.ret(set_gui_focused(f.this, f.arg(0), f.arg(1))),
    );
    s.method_new(t, "bool IsGuiFocused()", |f| {
        let imgui = gui_of(f.this);
        f.ret(!imgui.is_null() && unsafe { (mh().script_focus)() } == imgui)
    });
}

fn register_callbacks(s: &Soma, t: &str) {
    s.method_new(
        t,
        "void SetPlayerInteractCallback(const tString &in asCallbackFunc, bool abRemoveWhenInteracted)",
        |f| {
            set_callback(f.this, INTERACT_CALLBACK, f.str_arg(0));
            core(f).mbInteractCallbackAutoRemove = f.arg(1);
        },
    );
    s.method_new(
        t,
        "void SetPlayerLookAtCallback(const tString &in asCallbackFunc, bool abRemoveWhenLookedAt, bool abCheckCenterOfScreen, bool abCheckRayIntersection, float afMaxDistance, float afCallbackDelay)",
        |f| set_look_at(f.this, f.str_arg(0), f.arg(1), f.arg(2), f.arg(3), f.arg(4), f.arg(5)),
    );
    s.method_new(
        t,
        "void SetAnimationMessageEventCallback(const tString&in asFunc, bool abAutoRemove)",
        |f| {
            set_callback(f.this, ANIM_MESSAGE_CALLBACK, f.str_arg(0));
            core(f).mbAnimMessageCallbackAutoRemove = f.arg(1);
        },
    );
    s.method_new(t, "bool HasPlayerInteractCallback()", |f| {
        f.ret(!names(f.this).str_at(INTERACT_CALLBACK).is_empty())
    });
    s.method_new(
        t,
        "void SetConnectionStateChangeCallback(const tString &in asCallbackFunc)",
        |f| set_callback(f.this, CONNECTION_CALLBACK, f.str_arg(0)),
    );
    s.method_new(
        t,
        "void AddConnection(const tString&in asName, iLuxEntity @apEntity, bool abInvertStateSent, int alStatesUsed)",
        |f| {
            let other = f.handle_arg(1);
            if !other.is_null() {
                let name = name_of(other);
                unsafe {
                    (mh().add_connection)(f.this, Text::new(f.str_arg(0)), Text::new(&name), f.arg(2), f.arg(3))
                };
            }
            f.release_handles();
        },
    );
    s.method_new(t, "void RemoveConnection(const tString&in asName)", |f| {
        let name = Text::new(f.str_arg(0));
        unsafe { (mh().remove_connections)(f.this, &name) }
    });
    s.method_new(t, "void RemoveAllConnections()", |f| unsafe {
        (mh().remove_connections)(f.this, std::ptr::null())
    });
    s.method_new(t, "bool HasPlayerLookAtCallback()", |f| {
        f.ret(!names(f.this).str_at(LOOK_AT_CALLBACK).is_empty())
    });
    s.method_new(t, "bool HasCollideCallbacks()", |f| {
        f.ret(unsafe { (mh().has_collide)(f.this) })
    });
    s.method_new(
        t,
        "void AddCollideCallback(iLuxEntity @apEntity, const tString&in asCallbackFunc)",
        |f| {
            let child = f.handle_arg(0);
            if !child.is_null() {
                let name = name_of(child);
                unsafe { (mh().add_collide)(f.this, Text::new(&name), Text::new(f.str_arg(1))) };
            }
            f.release_handles();
        },
    );
    s.method_new(
        t,
        "void RemoveCollideCallback(const tString&in asEntityName)",
        |f| unsafe { (mh().remove_collide)(f.this, Text::new(f.str_arg(0))) },
    );
}

fn register_parts(s: &Soma, t: &str) {
    s.method_new(
        t,
        "cSoundEntity@ PlaySound(const tString&in asName, const tString&in asFile, bool abRemoveWhenDone, bool abAttach)",
        |f| {
            f.ret(play_entity_sound(f.this, f.str_arg(0), f.str_arg(1), f.arg(2), f.arg(3)))
        },
    );
    s.method_new(
        t,
        "void SetEffectsActive(bool abActive, bool abFadeAndPlaySounds)",
        |f| {
            let on: bool = f.arg(0);
            let c = core(f);
            c.mbEffectsActive = on;
            unsafe { (mh().set_effects)(f.this, on && c.mbActive, f.arg(1)) };
        },
    );
    s.method_new(t, "int GetBillboardNum()", |f| {
        f.ret(parts(f.this, PART_BILLBOARD).count() as i32)
    });
    s.method_new(t, "cBillboard@ GetBillboard(int alIdx)", |f| {
        let found = usize::try_from(f.arg::<i32>(0))
            .ok()
            .and_then(|i| parts(f.this, PART_BILLBOARD).nth(i));
        f.ret(found.map_or(std::ptr::null_mut(), |(p, _)| p))
    });
    s.method_new(
        t,
        "void SetIlluminationBaseColor(const cColor&in aColor)",
        |f| {
            let c = core(f);
            c.mIllumBaseColor = *f.rf(0);
            c.mbIllumBaseSet = true;
            unsafe { (host().apply_effects_alpha)(f.this) };
        },
    );
    s.method_new(
        t,
        "iLight@ GetLightFromName(const tString&in asName)",
        |f| f.ret(part_named(f.this, PART_LIGHT, f.str_arg(0))),
    );
    s.method_new(
        t,
        "cParticleSystem@ GetParticleSystemFromName(const tString&in asName)",
        |f| f.ret(part_named(f.this, PART_PARTICLES, f.str_arg(0))),
    );
    s.method_new(
        t,
        "cBillboard@ GetBillboardFromName(const tString&in asName)",
        |f| f.ret(part_named(f.this, PART_BILLBOARD, f.str_arg(0))),
    );
    s.method_new(
        t,
        "cLensFlare@ GetLensFlareFromName(const tString&in asName)",
        |f| f.ret(part_named(f.this, PART_LENS_FLARE, f.str_arg(0))),
    );
    s.method_new(
        t,
        "cSoundEntity@ GetSoundEntityFromName(const tString&in asName)",
        |f| f.ret(part_named(f.this, PART_SOUND, f.str_arg(0))),
    );
}

fn register_vars(s: &Soma, t: &str) {
    s.method_new(
        t,
        "void SetVarString(const tString&in asName, const tString&in asX)",
        |f| set_var(f.this, f.str_arg(0), f.str_arg(1).to_vec()),
    );
    s.method_new(
        t,
        "void SetVarBool(const tString&in asName, bool abX)",
        |f| {
            let v: &[u8] = if f.arg(1) { b"true" } else { b"false" };
            set_var(f.this, f.str_arg(0), v.to_vec())
        },
    );
    s.method_new(t, "void SetVarInt(const tString&in asName, int alX)", |f| {
        set_var(f.this, f.str_arg(0), int_to_string(f.arg(1), 0))
    });
    s.method_new(
        t,
        "void SetVarFloat(const tString&in asName, float afX)",
        |f| set_var(f.this, f.str_arg(0), float_to_string(f.arg(1), 20, false)),
    );
    s.method_new(
        t,
        "const tString& GetVarString(const tString&in asName)",
        |f| f.ret_ref(unsafe { (mh().var_ref)(f.this, Text::new(f.str_arg(0))) }),
    );
    s.method_new(
        t,
        "void SetVarVector2f(const tString&in asName, const cVector2f&in avX)",
        |f| {
            let v: &Vector2f = f.rf(1);
            set_var(f.this, f.str_arg(0), file_string(&[v.x, v.y]))
        },
    );
    s.method_new(
        t,
        "void SetVarVector3f(const tString&in asName, const cVector3f&in avX)",
        |f| {
            let v: &Vector3f = f.rf(1);
            set_var(f.this, f.str_arg(0), file_string(&[v.x, v.y, v.z]))
        },
    );
    s.method_new(
        t,
        "void SetVarColor(const tString&in asName, const cColor&in aX)",
        |f| {
            let v: &Color = f.rf(1);
            set_var(f.this, f.str_arg(0), file_string(&[v.r, v.g, v.b, v.a]))
        },
    );
    s.method_new(
        t,
        "void IncVarVector2f(const tString&in asName, const cVector2f&in avX)",
        |f| {
            let v: &Vector2f = f.rf(1);
            inc_vector(f.this, f.str_arg(0), [v.x, v.y])
        },
    );
    s.method_new(
        t,
        "void IncVarVector3f(const tString&in asName, const cVector3f&in avX)",
        |f| {
            let v: &Vector3f = f.rf(1);
            inc_vector(f.this, f.str_arg(0), [v.x, v.y, v.z])
        },
    );
    s.method_new(
        t,
        "cVector2f GetVarVector2f(const tString&in asName)",
        |f| {
            let [x, y] = vector(f.this, f.str_arg(0));
            f.ret(Vector2f { x, y })
        },
    );
    s.method_new(
        t,
        "cVector3f GetVarVector3f(const tString&in asName)",
        |f| {
            let [x, y, z] = vector(f.this, f.str_arg(0));
            f.ret(Vector3f { x, y, z })
        },
    );
    s.method_new(t, "cColor GetVarColor(const tString&in asName)", |f| {
        let [r, g, b, a] = vector(f.this, f.str_arg(0));
        f.ret(Color { r, g, b, a })
    });
}

#[cfg(test)]
#[path = "methods_tests.rs"]
mod tests;
