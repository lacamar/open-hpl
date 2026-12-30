use super::driver::tests::{HOST, log};
use super::driver::{ARG_ADDRESS, ARG_FLOAT, ARG_INT, ARG_STRING, Arg, Contact, Gui, Text};
use super::ent_core::Core;
use super::names::Names;
use super::natives::install;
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
    pub collides: bool,
    pub bounds: crate::math::bv::Bv,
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
        e.collides = true;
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

pub unsafe extern "C" fn set_contact_hooks(
    _: unsafe extern "C" fn(P),
    _: unsafe extern "C" fn(P, P, P, *const Contact),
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

#[unsafe(no_mangle)]
extern "C" fn ohpl_as2_type_prop_count(_: P) -> u32 {
    CONTACT_PROPS.len() as u32
}

#[unsafe(no_mangle)]
unsafe extern "C" fn ohpl_as2_type_prop(
    _: P,
    i: u32,
    name: *mut *const c_char,
    _: *mut c_int,
    offset: *mut c_int,
) -> c_int {
    let (text, slot) = CONTACT_PROPS[i as usize];
    unsafe { (*name, *offset) = (text.as_ptr(), (slot * size_of::<f32>()) as c_int) };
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

pub unsafe extern "C" fn entities_collide(a: P, b: P) -> bool {
    let other = String::from_utf8_lossy(unsafe { &*names(b) }.name());
    log(format!("collide {other}"));
    unsafe { (*a.cast::<FakeEnt>()).collides }
}

pub unsafe extern "C" fn box_collides(e: P, min: *const Vector3f, max: *const Vector3f) -> bool {
    let (a, b) = unsafe { (*min, *max) };
    log(format!(
        "box {} {} {} {} {} {}",
        a.x, a.y, a.z, b.x, b.y, b.z
    ));
    unsafe { (*e.cast::<FakeEnt>()).collides }
}
