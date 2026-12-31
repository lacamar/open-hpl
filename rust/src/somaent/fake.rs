use super::driver::tests::{HOST, log};
use super::driver::{
    ARG_ADDRESS, ARG_BOOL, ARG_FLOAT, ARG_INT, ARG_STRING, Arg, Contact, Gui, Text,
};
use super::ent_core::Core;
use super::interaction::{Hooks, PushConnection, PushHit, Shape};
use super::liquid::{Fog, GridVert, PushBody, PushImpact};
use super::names::Names;
use super::natives::install;
use super::rays::PushSub;
use crate::luxmap::helper::SubMesh;
use crate::material::h7::MatState;
use crate::resources::vars::Vars;
use crate::somalux::roster::{Roster, ohpl_so_roster_add};
use crate::somaui::ffi_s8d::ohpl_s8d_current;
use crate::somaui::s8d::ImGui;
use crate::types::{Matrixf, Vector3f};
use std::cell::{Cell, RefCell, UnsafeCell};
use std::ffi::{CStr, c_char, c_int, c_void};
use std::mem::offset_of;

type P = *mut c_void;

thread_local! {
    static SPAWNED: Cell<P> = const { Cell::new(std::ptr::null_mut()) };
}

pub fn spawn_next(e: &mut FakeEnt) {
    SPAWNED.set(e.ptr());
}

#[repr(C)]
#[derive(Default)]
pub struct FakeEnt {
    pub core: Box<Core>,
    pub can_interact: bool,
    pub map: usize,
    pub own_map: usize,
    pub armed_at: Option<f64>,
    pub vars: Box<Vars>,
    pub instance: Box<Vars>,
    pub names: Box<Names>,
    pub bodies: Vec<usize>,
    pub imgui: usize,
    pub sub_mesh: usize,
    pub materials: [*mut MatState; 2],
    pub sub_mesh_rendered: bool,
    pub bounds: crate::math::bv::Bv,
    pub connections: Vec<(&'static str, i32, bool)>,
}

#[derive(Default)]
pub struct Physics {
    pub shapes: Vec<(Shape, Vec<usize>)>,
    pub body_shapes: Vec<(usize, usize)>,
    pub hits: Option<Vec<(f32, usize)>>,
    pub current_map: usize,
    pub sub_meshes: Vec<(usize, Vec<SubMesh>)>,
    pub ray_ends: Vec<Vector3f>,
    pub owners: Vec<(usize, usize)>,
    pub ray: Option<(Vector3f, Vector3f)>,
    pub dead: Vec<usize>,
    pub player: Option<(Vector3f, Vector3f)>,
    pub mesh: Option<(Vector3f, Vector3f)>,
    pub camera: Option<(Vector3f, Vector3f)>,
    pub sees: bool,
    pub clear_rays: usize,
    pub sight_lines: usize,
    pub player_dead: bool,
    pub start_check: Option<bool>,
    pub stop_checks: bool,
    pub agents: Vec<(usize, usize)>,
    pub in_box: Vec<usize>,
    pub body_top: Option<f32>,
    pub moving: (usize, Vector3f),
}

thread_local! {
    pub static PHYSICS: RefCell<Physics> = RefCell::default();
}

impl Physics {
    pub fn add_shape(&mut self, shape: Shape, subs: Vec<usize>) -> usize {
        self.shapes.push((shape, subs));
        self.shapes.len()
    }
}

pub unsafe extern "C" fn connections(e: P, push: PushConnection, user: P) {
    for &(name, used, invert) in unsafe { &(*e.cast::<FakeEnt>()).connections } {
        unsafe { push(user, Text::new(name.as_bytes()), used, invert) };
    }
}

pub unsafe extern "C" fn create_area_body(_: P, w: P, m: *const Matrixf, s: *const Vector3f) {
    let (x, size) = unsafe { ((*m).m[0][3], *s) };
    log(format!(
        "area {} at {x} size {} {} {}",
        w as usize, size.x, size.y, size.z
    ));
}

pub unsafe extern "C" fn object_alive(obj: usize, _: Text, _: i32) -> bool {
    PHYSICS.with_borrow(|p| !p.dead.contains(&obj))
}

pub unsafe extern "C" fn sound_creation_id(_: usize) -> i32 {
    1
}

pub unsafe extern "C" fn cast_object(obj: usize, _: Text) -> usize {
    obj
}

pub unsafe extern "C" fn shape(s: P, out: *mut Shape) {
    PHYSICS.with_borrow(|p| unsafe { *out = p.shapes[s as usize - 1].0 });
}

pub unsafe extern "C" fn sub_shape(s: P, i: i32) -> P {
    PHYSICS.with_borrow(|p| p.shapes[s as usize - 1].1[i as usize] as P)
}

pub unsafe extern "C" fn body_shape(body: usize) -> P {
    PHYSICS.with_borrow(|p| {
        p.body_shapes
            .iter()
            .find(|e| e.0 == body)
            .map_or(std::ptr::null_mut(), |e| e.1 as P)
    })
}

pub unsafe extern "C" fn body_bounds(_: usize, min: *mut Vector3f, max: *mut Vector3f) {
    let top = PHYSICS.with_borrow(|p| p.body_top).unwrap_or(3.0);
    unsafe {
        *min = crate::math::v3(1.0, 1.0, 1.0);
        *max = crate::math::v3(3.0, top, 3.0);
    }
}

fn give(pair: Option<(Vector3f, Vector3f)>, a: *mut Vector3f, b: *mut Vector3f) -> bool {
    if let Some((x, y)) = pair {
        unsafe { (*a, *b) = (x, y) };
    }
    pair.is_some()
}

pub unsafe extern "C" fn mesh_bounds(_: P, min: *mut Vector3f, max: *mut Vector3f) -> bool {
    give(PHYSICS.with_borrow(|p| p.mesh), min, max)
}

pub unsafe extern "C" fn player_box(centre: *mut Vector3f, size: *mut Vector3f) -> bool {
    give(PHYSICS.with_borrow(|p| p.player), centre, size)
}

pub unsafe extern "C" fn cast_ray(
    _: usize,
    from: *const Vector3f,
    to: *const Vector3f,
    push: PushHit,
    user: P,
) -> bool {
    PHYSICS.with_borrow_mut(|p| {
        p.ray = Some(unsafe { (*from, *to) });
        p.ray_ends.push(unsafe { *to });
    });
    let hits = PHYSICS.with_borrow(|p| p.hits.clone());
    for &(dist, body) in hits.iter().flatten() {
        unsafe { push(user, dist, body, &crate::math::v3(0.0, 1.0, 0.0)) };
    }
    hits.is_some()
}

pub unsafe extern "C" fn character_owner(body: usize) -> P {
    PHYSICS.with_borrow(|p| {
        p.owners
            .iter()
            .find(|e| e.0 == body)
            .map_or(std::ptr::null_mut(), |e| e.1 as P)
    })
}

impl FakeEnt {
    pub fn new() -> FakeEnt {
        install(offset_of!(FakeEnt, core), &HOST);
        FakeEnt::default()
    }

    pub fn on_map(map: usize) -> FakeEnt {
        FakeEnt {
            map,
            ..FakeEnt::new()
        }
    }

    pub fn named(name: &str) -> FakeEnt {
        let mut e = FakeEnt::new();
        e.names.set_name(name.as_bytes());
        e.core.mbActive = true;
        e
    }

    pub fn join(&mut self, map: &mut Roster) {
        let ent = self.ptr() as usize;
        unsafe { ohpl_so_roster_add(map, ent, &raw const *self.core, &raw const *self.names) };
    }

    pub fn ptr(&mut self) -> P {
        std::ptr::from_mut(self).cast()
    }
}

fn show(t: Text) -> String {
    String::from_utf8_lossy(unsafe { crate::string_ffi::units(t.p, t.n) }).into_owned()
}

fn show_args(args: *const Arg, n: usize) -> String {
    unsafe { crate::string_ffi::units(args, n) }
        .iter()
        .map(|a| match a.kind {
            ARG_FLOAT => format!(" {}", a.f),
            ARG_INT => format!(" {}", a.i),
            ARG_BOOL => format!(" {}", a.i != 0),
            ARG_ADDRESS => format!(" @{}", a.p as usize),
            ARG_STRING => format!(" '{}'", show(a.s)),
            k => format!(" ?{k}"),
        })
        .collect()
}

pub unsafe extern "C" fn call_entity(e: P, d: Text, a: *const Arg, n: usize, ret: *mut bool) {
    log(format!("call {}{}", show(d), show_args(a, n)));
    if let Some(r) = unsafe { ret.as_mut() } {
        *r = unsafe { (*e.cast::<FakeEnt>()).can_interact };
        PHYSICS.with_borrow(|p| {
            if show(d).starts_with("bool OnStartCheckCollision") {
                *r = p.start_check.unwrap_or(*r);
            } else if show(d).starts_with("bool OnCheckCollision") {
                *r = !p.stop_checks;
            }
        });
    }
}

pub unsafe extern "C" fn call_map(map: usize, d: Text, a: *const Arg, n: usize) {
    let step = unsafe { ohpl_s8d_current().as_ref() }.map(|im| im.time_step);
    log(format!(
        "map {map} {}{} in {step:?}",
        show(d),
        show_args(a, n)
    ));
}

pub unsafe extern "C" fn update_gui_screen(_: P) {
    log("gui screen".into());
}

pub unsafe extern "C" fn gui(e: P, g: *mut Gui) {
    unsafe {
        let e = &*e.cast::<FakeEnt>();
        *g = Gui {
            imgui: e.imgui as *mut ImGui,
            sub_mesh: e.sub_mesh as P,
            sub_mesh_rendered: e.sub_mesh_rendered,
        };
    }
}

pub const SUB: usize = 24;
const ORIGINAL: usize = 1;
const OWN: usize = 2;

thread_local! {
    static MATERIALS: Cell<[*mut MatState; 2]> = const { Cell::new([std::ptr::null_mut(); 2]) };
    static OWN_NAME: RefCell<Option<String>> = const { RefCell::new(None) };
    static TEXTURES_MADE: Cell<usize> = const { Cell::new(0) };
}

pub fn new_material() -> *mut MatState {
    Box::leak(Box::new(MatState::new(true)))
}

pub fn use_materials(e: &FakeEnt) {
    MATERIALS.set(e.materials);
}

pub unsafe extern "C" fn screen_texture(name: Text) -> usize {
    log(format!("texture {}", show(name)));
    TEXTURES_MADE.set(TEXTURES_MADE.get() + 1);
    4 + TEXTURES_MADE.get()
}

pub unsafe extern "C" fn screen_texture_set(_: usize, op: i32, x: i32, y: i32) {
    log(format!("tex {op} {x} {y}"));
}

pub unsafe extern "C" fn screen_buffer(name: Text, texture: usize) -> usize {
    log(format!("buffer {} {texture}", show(name)));
    8
}

pub unsafe extern "C" fn screen_destroy(texture: usize, buffer: usize) {
    log(format!("destroy {texture} {buffer}"));
}

pub unsafe extern "C" fn material(_: P, own: bool) -> P {
    let id = match own {
        true if OWN_NAME.with_borrow(Option::is_none) => 0,
        true => OWN,
        false if MATERIALS.get()[0].is_null() => 0,
        false => ORIGINAL,
    };
    id as P
}

pub fn name_own_material(name: &str) {
    OWN_NAME.set(Some(name.into()));
}

pub unsafe extern "C" fn material_named(_: P, name: Text) -> bool {
    OWN_NAME.with_borrow(|own| own.as_deref() == Some(show(name).as_str()))
}

pub unsafe extern "C" fn material_new(name: Text, _: P) -> P {
    log(format!("new material {}", show(name)));
    name_own_material(&show(name));
    OWN as P
}

pub unsafe extern "C" fn material_state(mat: P) -> *mut MatState {
    MATERIALS.get()[mat as usize - 1]
}

pub unsafe extern "C" fn material_set(_: P, _: P) {
    log("set material".into());
}

pub unsafe extern "C" fn free_vars(_: P) {
    log("free vars".into());
}

pub unsafe extern "C" fn screen_bounds(e: P) -> *mut crate::math::bv::Bv {
    unsafe { &raw mut (*e.cast::<FakeEnt>()).bounds }
}

pub unsafe extern "C" fn bind(_: P, fb: usize, use_pos_and_size: bool, clear: *const f32) {
    let red = unsafe { *clear };
    log(format!("bind {fb} {use_pos_and_size} {red}"));
}

pub unsafe extern "C" fn render_set(_: P, set: *mut crate::gui::g1_set::Pub) {
    let flags = unsafe { ((*set).is_3d, (*set).flip_y) };
    log(format!("render {flags:?}"));
}

pub unsafe extern "C" fn map_or_current(e: P) -> usize {
    if e.is_null() {
        return PHYSICS.with_borrow(|p| p.current_map);
    }
    unsafe { (*e.cast::<FakeEnt>()).map }
}

pub unsafe extern "C" fn names(e: P) -> *mut Names {
    unsafe { &raw mut *(*e.cast::<FakeEnt>()).names }
}

pub unsafe extern "C" fn vars(e: P, instance: bool) -> *const u8 {
    let e = e.cast::<FakeEnt>();
    unsafe {
        if instance {
            (&raw const (*e).instance).cast()
        } else {
            (&raw const (*e).vars).cast()
        }
    }
}

pub unsafe extern "C" fn bodies(e: P, n: *mut usize) -> *const usize {
    unsafe {
        let b = &(*e.cast::<FakeEnt>()).bodies;
        *n = b.len();
        b.as_ptr()
    }
}

pub unsafe extern "C" fn break_joints(_: P) {
    log("break joints".into());
}

pub unsafe extern "C" fn break_callback(_: P) -> usize {
    77
}

pub unsafe extern "C" fn create_entity(
    map: usize,
    name: Text,
    file: Text,
    m: *const Matrixf,
    scale: *const Vector3f,
) -> P {
    let (y, scale) = unsafe { ((*m).m[1][3], (*scale).x) };
    let (name, file) = (show(name), show(file));
    log(format!("create {map} {name} {file} at {y} scale {scale}"));
    SPAWNED.replace(std::ptr::null_mut())
}

pub unsafe extern "C" fn destroy_entity(map: usize, e: P) {
    let name = String::from_utf8_lossy(unsafe { (*names(e)).name() }).into_owned();
    log(format!("destroy {map} {name}"));
}

fn log_effect(kind: &str, map: usize, name: Text, file: Text, m: *const Matrixf) {
    let y = unsafe { (*m).m[1][3] };
    log(format!("{kind} {map} {} {} at {y}", show(name), show(file)));
}

pub unsafe extern "C" fn play_sound(map: usize, name: Text, file: Text, m: *const Matrixf) {
    log_effect("sound", map, name, file, m);
}

pub unsafe extern "C" fn play_particles(map: usize, name: Text, file: Text, m: *const Matrixf) {
    log_effect("particles", map, name, file, m);
}

pub unsafe extern "C" fn own_map(e: P) -> usize {
    unsafe { (*e.cast::<FakeEnt>()).own_map }
}

pub unsafe extern "C" fn arm_contacts(e: P, start: f64) -> bool {
    let armed = unsafe { &mut (*e.cast::<FakeEnt>()).armed_at };
    let first = armed.is_none();
    armed.get_or_insert(start);
    first
}

pub unsafe extern "C" fn set_hooks(
    _: unsafe extern "C" fn(P, P, P, *const Contact, f64),
    _: *const Hooks,
) {
}

const CONTACT_TYPE: usize = 5;
const CONTACT_PROPS: [(&CStr, usize); 5] = [
    (c"mvContactPosition", 1),
    (c"mvForce", 8),
    (c"mfMaxContactNormalSpeed", 0),
    (c"mvContactNormal", 4),
    (c"mfMaxContactTangentSpeed", 7),
];

thread_local! {
    static CONTACT: UnsafeCell<[f32; 11]> = const { UnsafeCell::new([0.0; 11]) };
}

#[unsafe(no_mangle)]
unsafe extern "C" fn ohpl_as2_type_by_name(_: P, name: *const c_char) -> P {
    let known = unsafe { CStr::from_ptr(name) } == c"cPhysicsContactData";
    if known {
        CONTACT_TYPE as P
    } else {
        std::ptr::null_mut()
    }
}

pub(crate) const SAVE_MENU_TYPE: usize = 6;

#[unsafe(no_mangle)]
unsafe extern "C" fn ohpl_as2_obj_type(object: P) -> P {
    unsafe { *object.cast::<usize>() as P }
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as2_type_prop_count(ty: P) -> u32 {
    if ty as usize == SAVE_MENU_TYPE {
        1
    } else {
        CONTACT_PROPS.len() as u32
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn ohpl_as2_type_prop(
    ty: P,
    i: u32,
    name: *mut *const c_char,
    _: *mut c_int,
    offset: *mut c_int,
) -> c_int {
    let (text, at) = if ty as usize == SAVE_MENU_TYPE {
        (c"mbHasSaveFiles", size_of::<usize>())
    } else {
        let (text, slot) = CONTACT_PROPS[i as usize];
        (text, slot * size_of::<f32>())
    };
    unsafe { (*name, *offset) = (text.as_ptr(), at as c_int) };
    0
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as2_create_object(_: P, _: P) -> P {
    CONTACT.with(|c| {
        unsafe { *c.get() = [-1.0; 11] };
        c.get().cast()
    })
}

#[unsafe(no_mangle)]
unsafe extern "C" fn ohpl_as3_release_object(_: P, object: P, ty: P) {
    let fields = unsafe { *object.cast::<[f32; 11]>() };
    log(format!("release {} {fields:?}", ty as usize));
}

pub unsafe extern "C" fn roster(map: usize) -> *const Roster {
    map as *const Roster
}

pub unsafe extern "C" fn sub_meshes(body: usize, ent: P, push: PushSub, user: P) -> bool {
    let key = if ent.is_null() { body } else { ent as usize };
    let found = PHYSICS.with_borrow(|p| {
        p.sub_meshes
            .iter()
            .find(|s| s.0 == key)
            .map(|s| s.1.clone())
    });
    for sub in found.iter().flatten() {
        unsafe { push(user, sub) };
    }
    ent.is_null() || found.is_some()
}

pub unsafe extern "C" fn camera_axes(up: *mut Vector3f, right: *mut Vector3f) {
    unsafe {
        *up = crate::math::v3(0.0, 1.0, 0.0);
        *right = crate::math::v3(1.0, 0.0, 0.0);
    }
}

pub unsafe extern "C" fn mesh_new(_: Text) -> P {
    std::ptr::null_mut()
}

#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn mesh_add_grid(
    _: P,
    _: Text,
    _: Text,
    _: f32,
    _: *const GridVert,
    _: usize,
    _: *const i32,
    _: usize,
) {
}

pub unsafe extern "C" fn mesh_entity(_: P, _: Text, _: P) -> P {
    std::ptr::null_mut()
}

pub unsafe extern "C" fn fog_new(_: P, name: Text, fog: *const Fog) -> P {
    let f = unsafe { &*fog };
    log(format!(
        "fog {} {} {} {} {} {}",
        show(name),
        f.color.g,
        f.start,
        f.end,
        f.falloff,
        f.underwater
    ));
    7 as P
}

pub unsafe extern "C" fn place_liquid(
    mesh: P,
    fog: P,
    _: *const Matrixf,
    _: *const Matrixf,
    position: *const Vector3f,
    visible: bool,
    fog_visible: bool,
) {
    let y = unsafe { (*position).y };
    log(format!(
        "place {} {} at {y} {visible} {fog_visible}",
        mesh as usize, fog as usize
    ));
}

pub unsafe extern "C" fn impact(_: usize, material: Text, speed: f32, push: PushImpact, user: P) {
    log(format!("impact {} {speed}", show(material)));
    unsafe { push(user, Text::new(b"splash.ps"), Text::new(b"splash.snt")) };
}

pub unsafe extern "C" fn player_motion(_: f32, velocity: *mut Vector3f) -> usize {
    let (body, v) = PHYSICS.with_borrow(|p| p.moving);
    unsafe { *velocity = v };
    body
}

pub unsafe extern "C" fn bodies_in_box(
    _: usize,
    _: *const Vector3f,
    _: *const Vector3f,
    push: PushBody,
    user: P,
) -> bool {
    let bodies = PHYSICS.with_borrow(|p| p.in_box.clone());
    for &body in &bodies {
        unsafe { push(user, body) };
    }
    !bodies.is_empty()
}

pub unsafe extern "C" fn underwater(enter: bool) {
    log(format!("underwater {enter}"));
}

pub unsafe extern "C" fn player_camera(pos: *mut Vector3f, forward: *mut Vector3f) -> bool {
    give(PHYSICS.with_borrow(|p| p.camera), pos, forward)
}

pub unsafe extern "C" fn player_dead() -> bool {
    PHYSICS.with_borrow(|p| p.player_dead)
}

pub unsafe extern "C" fn camera_sees(_: *const Vector3f, _: *const Vector3f) -> bool {
    PHYSICS.with_borrow(|p| p.sees)
}

pub fn line_of_sight(_: Vector3f, _: Vector3f, _: P) -> bool {
    PHYSICS.with_borrow_mut(|p| {
        p.sight_lines += 1;
        p.sight_lines <= p.clear_rays
    })
}

pub unsafe extern "C" fn agent_body(e: P) -> usize {
    PHYSICS.with_borrow(|p| {
        p.agents
            .iter()
            .find(|a| a.0 == e as usize)
            .map_or(0, |a| a.1)
    })
}
