use super::*;
use crate::math::{IDENTITY, v3};
use crate::somaent::attach::{AttachState, ohpl_se_attachment_get, ohpl_se_attachment_set};
use crate::somaent::driver::tests::{MESH, log, take};
use crate::somaent::fake::FakeEnt;
use crate::somaent::fake::PHYSICS;
use crate::somalux::roster::Roster;
use crate::somascript::s2_as::testreg;
use std::cell::RefCell;

#[derive(Default)]
struct World {
    body_names: Vec<(usize, &'static str)>,
    subs: Vec<(usize, Matrixf)>,
    set: Vec<(usize, Matrixf)>,
    parts: AttachParts,
    sockets: Vec<(&'static str, usize, Matrixf, usize)>,
    focus: usize,
    playing: bool,
    sound_alive: bool,
    class: &'static str,
    parts_of: Vec<(i32, usize, &'static str)>,
}

thread_local! {
    static WORLD: RefCell<World> = RefCell::default();
}

const MAP: usize = 0x40;
const SOUND: usize = 0x90;
const PARTICLES: usize = 0xa0;
const BONE: usize = 0x70;

fn shown(t: Text) -> String {
    String::from_utf8_lossy(bytes(t)).into_owned()
}

fn moved(x: f32, y: f32, z: f32) -> Matrixf {
    let mut m = IDENTITY;
    (m.m[0][3], m.m[1][3], m.m[2][3]) = (x, y, z);
    m
}

unsafe extern "C" fn body_name(b: P) -> Text {
    let found = WORLD.with_borrow(|w| w.body_names.iter().find(|e| e.0 == b as usize).map(|e| e.1));
    Text::new(found.unwrap_or("").as_bytes())
}

unsafe extern "C" fn body_id(b: P) -> i32 {
    b as i32 * 10
}

unsafe extern "C" fn sub_mesh(_: P, i: i32) -> P {
    WORLD.with_borrow(|w| w.subs.get(i as usize).map_or(0, |s| s.0)) as P
}

unsafe extern "C" fn local_matrix(e: P, m: *mut Matrixf) {
    let found = WORLD.with_borrow(|w| w.subs.iter().find(|s| s.0 == e as usize).map(|s| s.1));
    unsafe { *m = found.unwrap_or(IDENTITY) };
}

unsafe extern "C" fn set_entity_matrix(e: P, m: *const Matrixf) {
    let m = unsafe { *m };
    WORLD.with_borrow_mut(|w| w.set.push((e as usize, m)));
}

unsafe extern "C" fn world_matrix(e: P, m: *mut Matrixf) {
    let at = if std::ptr::eq(e, MESH) { 5.0 } else { 7.0 };
    unsafe { *m = moved(at, 0.0, 0.0) };
}

unsafe extern "C" fn set_entity_position(e: P, v: *const Vector3f) {
    let v = unsafe { *v };
    log(format!("position {} {}", e as usize, v.x));
}

unsafe extern "C" fn add_child(p: P, c: P) {
    log(format!("child {} {}", p as usize, c as usize));
}

unsafe extern "C" fn attach_parts(_: P, out: *mut AttachParts) {
    WORLD.with_borrow(|w| unsafe {
        *out = AttachParts {
            camera: w.parts.camera,
            main_body: w.parts.main_body,
            mesh: w.parts.mesh,
            player_body: w.parts.player_body,
        }
    });
}

unsafe extern "C" fn anim_playing(_: P) -> bool {
    WORLD.with_borrow(|w| w.playing)
}

unsafe extern "C" fn play_animation(_: P, n: Text, fade: f32, looping: bool, _: Text) -> i32 {
    log(format!("play {} {fade} {looping}", shown(n)));
    0
}

unsafe extern "C" fn queue_animation(_: P, n: Text, looping: bool) {
    log(format!("queue {} {looping}", shown(n)));
}

unsafe extern "C" fn anim_name(_: P, i: i32) -> Text {
    Text::new(if i == 2 { b"idle" } else { b"" })
}

unsafe extern "C" fn clear_gui_input() {
    log("clear input".into());
}

unsafe extern "C" fn set_input_focus(g: P, mouse: bool) {
    WORLD.with_borrow_mut(|w| w.focus = g as usize);
    log(format!("focus {} {mouse}", g as usize));
}

unsafe extern "C" fn script_focus() -> P {
    WORLD.with_borrow(|w| w.focus) as P
}

unsafe extern "C" fn world_of_map(m: usize) -> P {
    m as P
}

unsafe extern "C" fn world_of_mesh(_: P) -> P {
    MAP as P
}

unsafe extern "C" fn create_sound(_: P, n: Text, f: Text, remove: bool) -> P {
    log(format!("sound {} {} {remove}", shown(n), shown(f)));
    SOUND as P
}

unsafe extern "C" fn create_particles(_: P, n: Text, f: Text) -> P {
    log(format!("particles {} {}", shown(n), shown(f)));
    PARTICLES as P
}

unsafe extern "C" fn sound_entity(s: P) -> P {
    (s as usize + 1) as P
}

unsafe extern "C" fn sound_exists(_: P, _: P, _: i32) -> bool {
    WORLD.with_borrow(|w| w.sound_alive)
}

unsafe extern "C" fn sound_fade(_: P, fade_in: bool) {
    log(format!("sound fade {fade_in}"));
}

unsafe extern "C" fn dont_save(e: P) {
    log(format!("unsaved {}", e as usize));
}

unsafe extern "C" fn entity_name(_: P) -> Text {
    Text::new(b"mesh")
}

unsafe extern "C" fn socket(_: P, i: i32, out: *mut Socket) -> bool {
    WORLD.with_borrow(|w| {
        let found = w.sockets.get(i as usize);
        if let Some(&(name, bone, offset, node)) = found {
            unsafe {
                *out = Socket {
                    name: Text::new(name.as_bytes()),
                    bone: bone as P,
                    offset,
                    node: node as P,
                }
            };
        }
        found.is_some()
    })
}

unsafe extern "C" fn new_socket_node(_: P, i: i32) {
    WORLD.with_borrow_mut(|w| w.sockets[i as usize].3 = 0x100 + i as usize);
}

unsafe extern "C" fn set_node_matrix(n: P, m: *const Matrixf) {
    log(format!("node {} {}", n as usize, unsafe { (*m).m[0][3] }));
}

unsafe extern "C" fn bone_matrix(_: P, m: *mut Matrixf) {
    unsafe { *m = moved(3.0, 0.0, 0.0) };
}

unsafe extern "C" fn bone_add(b: P, e: P) {
    log(format!("bone {} {}", b as usize, e as usize));
}

unsafe extern "C" fn str_ref(_: P, _: i32) -> P {
    unreachable!("str_ref")
}

unsafe extern "C" fn var_ref(_: P, _: Text) -> P {
    unreachable!("var_ref")
}

unsafe extern "C" fn script_class(_: P) -> Text {
    Text::new(WORLD.with_borrow(|w| w.class).as_bytes())
}

unsafe extern "C" fn set_active(_: P, _: bool) {
    unreachable!("set_active")
}

unsafe extern "C" fn set_matrix(_: P, m: *const Matrixf) {
    log(format!("pose {}", unsafe { (*m).m[0][3] }));
}

unsafe extern "C" fn set_saved(_: P, _: bool) {
    unreachable!("set_saved")
}

unsafe extern "C" fn set_effects(_: P, on: bool, fade: bool) {
    log(format!("effects {on} {fade}"));
}

unsafe extern "C" fn enable_body(b: P) {
    log(format!("enable {}", b as usize));
}

unsafe extern "C" fn release(e: P) {
    log(format!("release {}", e as usize));
}

unsafe extern "C" fn main_body(_: P) -> P {
    WORLD.with_borrow(|w| w.parts.main_body) as P
}

unsafe extern "C" fn soma_body(_: P) -> P {
    0x55 as P
}

unsafe extern "C" fn joints(_: P, _: *mut usize) -> *const P {
    unreachable!("joints")
}

unsafe extern "C" fn wake(_: P) {
    unreachable!("wake")
}

unsafe extern "C" fn auto_sleep(_: P, _: bool) {
    unreachable!("auto_sleep")
}

unsafe extern "C" fn limit_max_speed(_: P, max: bool) -> f32 {
    if max { 30.0 } else { 2.0 }
}

unsafe extern "C" fn record_limit_sound(_: P, max: bool, n: Text, min_speed: f32, max_speed: f32) {
    log(format!("limit {max} {} {min_speed} {max_speed}", shown(n)));
}

unsafe extern "C" fn call_int(_: P, _: Text, _: i32, _: P) -> i32 {
    unreachable!("call_int")
}

unsafe extern "C" fn normalize_animations(_: P, _: bool) {
    unreachable!("normalize_animations")
}

unsafe extern "C" fn anim_state(_: P, _: i32) -> P {
    unreachable!("anim_state")
}

unsafe extern "C" fn anim_pause(_: P, _: i32, _: bool) {
    unreachable!("anim_pause")
}

unsafe extern "C" fn create_gui(_: P, s: *const Vector2f, c: *const Color, o: *const Color) {
    let (s, c, o) = unsafe { (*s, *c, *o) };
    log(format!("gui {} {} {}", s.x, c.r, o.r));
}

unsafe extern "C" fn setup_gui_screen(_: P, n: Text) -> bool {
    log(format!("screen {}", shown(n)));
    shown(n) == "screen"
}

unsafe extern "C" fn set_gui_3d(_: P, c: *const Color) {
    log(format!("3d {}", unsafe { (*c).r }));
}

unsafe extern "C" fn warning(t: Text) {
    log(shown(t));
}

unsafe extern "C" fn error(_: Text) {
    unreachable!("error")
}

unsafe extern "C" fn part(_: P, kind: i32, i: i32, p: *mut P, n: *mut Text) -> bool {
    WORLD.with_borrow(|w| {
        let found = w.parts_of.iter().filter(|e| e.0 == kind).nth(i as usize);
        if let Some(&(_, ptr, name)) = found {
            unsafe {
                *p = ptr as P;
                *n = Text::new(name.as_bytes());
            }
        }
        found.is_some()
    })
}

unsafe extern "C" fn add_connection(_: P, n: Text, other: Text, invert: bool, states: i32) {
    log(format!(
        "connect {} {} {invert} {states}",
        shown(n),
        shown(other)
    ));
}

unsafe extern "C" fn remove_connections(_: P, n: *const Text) {
    let name = unsafe { n.as_ref() }.map(|&n| shown(n));
    log(format!("disconnect {name:?}"));
}

unsafe extern "C" fn add_collide(_: P, child: Text, func: Text) {
    log(format!("collide {} {}", shown(child), shown(func)));
}

unsafe extern "C" fn remove_collide(_: P, n: Text) {
    log(format!("uncollide {}", shown(n)));
}

unsafe extern "C" fn has_collide(_: P) -> bool {
    unreachable!("has_collide")
}

static FAKE: MethodHost = MethodHost {
    str_ref,
    var_ref,
    script_class,
    set_active,
    set_matrix,
    set_saved,
    set_effects,
    enable_body,
    release,
    main_body,
    soma_body,
    body_name,
    body_id,
    joints,
    wake,
    auto_sleep,
    limit_max_speed,
    set_limit_sound: record_limit_sound,
    sub_mesh,
    local_matrix,
    world_matrix,
    set_entity_matrix,
    set_entity_position,
    add_child,
    attach_parts,
    call_int,
    anim_playing,
    play_animation,
    queue_animation,
    normalize_animations,
    anim_state,
    anim_pause,
    anim_name,
    create_gui,
    setup_gui_screen,
    set_gui_3d,
    warning,
    clear_gui_input,
    set_input_focus,
    script_focus,
    world_of_map,
    world_of_mesh,
    create_sound,
    create_particles,
    sound_entity,
    sound_exists,
    sound_fade,
    dont_save,
    entity_name,
    error,
    part,
    add_connection,
    remove_connections,
    add_collide,
    remove_collide,
    has_collide,
    socket,
    new_socket_node,
    set_node_matrix,
    bone_matrix,
    bone_add,
};

fn entity() -> FakeEnt {
    set_host(&FAKE);
    WORLD.take();
    take();
    let mut e = FakeEnt::named("door");
    e.map = MAP;
    e
}

fn world(change: impl FnOnce(&mut World)) {
    WORLD.with_borrow_mut(change);
}

#[test]
fn body_lookup_matches_full_name_or_underscore_suffix() {
    let mut e = entity();
    e.bodies = vec![1, 2, 3];
    world(|w| w.body_names = vec![(1, "doorlid"), (2, "door_lid"), (3, "lid")]);
    assert_eq!(body_index(e.ptr(), b"lid"), 1);
    assert_eq!(body_index(e.ptr(), b"doorlid"), 0);
    assert_eq!(body_index(e.ptr(), b"hinge"), -1);
    assert_eq!(body_from_id(e.ptr(), 30) as usize, 3);
    assert!(body_from_id(e.ptr(), 4).is_null());
}

#[test]
fn mesh_scale_rescales_sub_meshes_in_place_and_never_by_zero() {
    let mut e = entity();
    e.core.mvMeshScaleMul = v3(1.0, 1.0, 1.0);
    world(|w| w.subs = vec![(0x20, moved(4.0, 0.0, 0.0))]);
    set_mesh_scale(e.ptr(), v3(1.0, 1.0, 1.0));
    assert!(WORLD.with_borrow(|w| w.set.is_empty()));
    set_mesh_scale(e.ptr(), v3(2.0, 0.0, 2.0));
    let (sub, m) = WORLD.with_borrow(|w| w.set[0]);
    assert_eq!((sub, m.m[0][3], m.m[0][0]), (0x20, 4.0, 2.001));
    assert_eq!(e.core.mvMeshScaleMul.y, 0.001);
}

#[test]
fn entity_sound_attaches_to_the_body_or_sits_at_its_position() {
    let mut e = entity();
    world(|w| w.parts.main_body = 0x50);
    assert!(play_entity_sound(e.ptr(), b"hit", b"", true, true).is_null());
    assert!(take().is_empty());
    assert_eq!(
        play_entity_sound(e.ptr(), b"hit", b"a.snt", true, true) as usize,
        SOUND
    );
    assert_eq!(take(), ["sound door_hit a.snt true", "child 80 145"]);
    play_entity_sound(e.ptr(), b"hit", b"a.snt", false, false);
    assert_eq!(take(), ["sound door_hit a.snt false", "position 145 7"]);
}

#[test]
fn attach_entity_prefers_camera_then_body_then_mesh_then_player() {
    let mut e = entity();
    world(|w| {
        w.parts = AttachParts {
            camera: 1,
            main_body: 2,
            mesh: 3,
            player_body: 4,
        }
    });
    assert_eq!(attach_entity(e.ptr()) as usize, 1);
    world(|w| w.parts.camera = 0);
    assert_eq!(attach_entity(e.ptr()) as usize, 2);
    e.core.meType = TYPE_AGENT;
    assert_eq!(attach_entity(e.ptr()) as usize, 3);
    world(|w| w.parts.mesh = 0);
    assert!(attach_entity(e.ptr()).is_null());
    e.core.meType = TYPE_PLAYER;
    world(|w| w.parts.main_body = 0);
    assert_eq!(attach_entity(e.ptr()) as usize, 4);
}

#[test]
fn gui_focus_needs_a_gui_and_only_releases_its_own_focus() {
    let mut e = entity();
    assert!(!set_gui_focused(e.ptr(), true, true));
    e.imgui = 0x30;
    assert!(set_gui_focused(e.ptr(), true, false));
    assert!(e.core.mbGuiDirty);
    assert_eq!(take(), ["clear input", "focus 48 false"]);
    world(|w| w.focus = 0x31);
    set_gui_focused(e.ptr(), false, true);
    assert_eq!(take(), ["clear input"]);
    world(|w| w.focus = 0x30);
    set_gui_focused(e.ptr(), false, true);
    assert_eq!(take(), ["clear input", "focus 0 false"]);
}

#[test]
fn vector_variables_add_and_fall_back_to_zero() {
    let mut e = entity();
    inc_vector(e.ptr(), b"p", [1.5, -2.0]);
    inc_vector(e.ptr(), b"p", [0.25, 1.0]);
    assert_eq!(names(e.ptr()).var(b"p"), b"1.75 -1");
    assert_eq!(vector::<2>(e.ptr(), b"p"), [1.75, -1.0]);
    assert_eq!(vector::<3>(e.ptr(), b"p"), [0.0; 3]);
}

#[test]
fn sockets_place_nodes_and_attach_event_entities() {
    let mut e = entity();
    world(|w| {
        w.parts.mesh = MESH as usize;
        w.sockets = vec![
            ("hand", BONE, moved(1.0, 0.0, 0.0), 0),
            ("top", 0, moved(2.0, 0.0, 0.0), 0),
        ];
    });
    assert!(socket_matrix(e.ptr(), b"foot").is_none());
    assert_eq!(socket_matrix(e.ptr(), b"hand").unwrap().m[0][3], 4.0);
    assert_eq!(socket_matrix(e.ptr(), b"top").unwrap().m[0][3], 7.0);
    assert!(socket_node(e.ptr(), 2).is_null());
    assert_eq!(socket_node(e.ptr(), 1) as usize, 0x101);
    assert_eq!(take(), ["node 257 7"]);
    assert_eq!(socket_node(e.ptr(), 1) as usize, 0x101);
    assert!(take().is_empty());
    attach_event_entity(e.ptr(), b"hand", 9 as P);
    assert_eq!(take(), ["bone 112 9"]);
    attach_event_entity(e.ptr(), b"top", 9 as P);
    attach_event_entity(e.ptr(), b"none", 9 as P);
    assert_eq!(take(), ["child 16 9", "child 16 9"]);
}

#[test]
fn loop_sound_restarts_only_when_it_changes() {
    let mut e = entity();
    world(|w| w.parts.mesh = 2);
    animation_event(e.ptr(), MESH, EVENT_PLAY_LOOP, b"hum", b"");
    assert_eq!(
        take(),
        [
            "sound door_LoopAnimSound hum true",
            "sound fade true",
            "unsaved 145",
            "child 2 145"
        ]
    );
    world(|w| w.sound_alive = true);
    animation_event(e.ptr(), MESH, EVENT_PLAY_LOOP, b"hum", b"");
    assert!(take().is_empty());
    animation_event(e.ptr(), MESH, EVENT_STOP_LOOP, b"hum", b"");
    assert_eq!(take(), ["sound fade false"]);
    assert_eq!(names(e.ptr()).loop_sound, 0);
    assert!(names(e.ptr()).str_at(ANIM_LOOP_SOUND).is_empty());
}

#[test]
fn animation_events_create_unsaved_entities_and_report_messages() {
    let mut e = entity();
    world(|w| w.parts.mesh = 2);
    animation_event(e.ptr(), MESH, EVENT_CREATE_PARTICLE, b"dust", b"");
    assert_eq!(
        take(),
        [
            "particles mesh_AnimEvent dust",
            "unsaved 160",
            "child 2 160"
        ]
    );
    animation_event(e.ptr(), MESH, EVENT_PLAY_SOUND, b"", b"");
    animation_event(e.ptr(), MESH, EVENT_MESSAGE, b"3", b"");
    assert!(take().is_empty());
    set_callback(e.ptr(), ANIM_MESSAGE_CALLBACK, b"OnMsg");
    e.core.mlCurrentAnim = 2;
    animation_event(e.ptr(), MESH, EVENT_MESSAGE, b"3", b"");
    let got = take();
    assert!(got[0].starts_with("map 64 void OnMsg(const tString &in, const tString &in, int)"));
    assert!(got[0].contains("door") && got[0].contains("idle") && got[0].contains('3'));
    assert!(!names(e.ptr()).str_at(ANIM_MESSAGE_CALLBACK).is_empty());
    e.core.mbAnimMessageCallbackAutoRemove = true;
    animation_event(e.ptr(), MESH, EVENT_MESSAGE, b"3", b"");
    assert!(names(e.ptr()).str_at(ANIM_MESSAGE_CALLBACK).is_empty());
}

#[test]
fn append_queues_behind_a_running_animation() {
    let mut e = entity();
    append_animation(e.ptr(), b"open", true);
    world(|w| w.playing = true);
    append_animation(e.ptr(), b"close", false);
    assert_eq!(take(), ["play open 0 true", "queue close false"]);
}

#[test]
fn look_at_callback_takes_every_option_and_restarts_the_countdown() {
    let mut e = entity();
    set_look_at(e.ptr(), b"Seen", true, false, true, 4.0, 0.5);
    assert_eq!(names(e.ptr()).str_at(LOOK_AT_CALLBACK), b"Seen");
    let c = &e.core;
    assert!(c.mbLookAtCallbackAutoRemove && !c.mbLookAtCheckCenter && c.mbLookAtCheckRay);
    assert_eq!(
        (c.mfLookAtMaxDistance, c.mfLookAtDelay, c.mfLookAtCountdown),
        (4.0, 0.5, -1.0)
    );
}

fn native(ty: &str, decl_start: &str) -> usize {
    testreg::REG.with(|r| r.borrow_mut().clear());
    register(Engine(std::ptr::null_mut()), ty);
    testreg::REG.with(|r| {
        r.borrow()
            .iter()
            .position(|n| {
                n.0.as_deref() == Some(ty.as_bytes()) && n.1.starts_with(decl_start.as_bytes())
            })
            .unwrap_or_else(|| panic!("{decl_start} not registered"))
    })
}

fn invoke<T: Default + Copy>(e: &mut FakeEnt, decl_start: &str, slots: &[*mut c_void]) -> T {
    let index = native("cLuxProp", decl_start);
    let mut out = T::default();
    let mut f = Frame::mock(e.ptr(), (&raw mut out).cast());
    for (i, &p) in slots.iter().enumerate() {
        f.set_slot(i, p);
    }
    testreg::REG.with(|r| testreg::call(&r.borrow()[index].2, &f));
    out
}

fn slot<T>(v: &mut T) -> *mut c_void {
    std::ptr::from_mut(v).cast()
}

struct Str(Box<(*const &'static [u8], &'static [u8])>);

impl Str {
    fn new(s: &'static str) -> Str {
        let mut b = Box::new((std::ptr::null(), s.as_bytes()));
        b.0 = &raw const b.1;
        Str(b)
    }

    fn slot(&mut self) -> *mut c_void {
        slot(&mut self.0.0)
    }
}

#[test]
fn only_props_get_the_custom_break_native() {
    let has = |ty: &str| {
        testreg::REG.with(|r| r.borrow_mut().clear());
        register(Engine(std::ptr::null_mut()), ty);
        testreg::REG.with(|r| {
            r.borrow()
                .iter()
                .any(|n| n.1.starts_with(b"void SetUseCustomBreakBehaviour"))
        })
    };
    assert!(has("cLuxProp") && !has("cLuxArea"));
}

#[test]
fn parts_are_listed_by_kind_and_found_by_name_suffix() {
    let mut e = entity();
    world(|w| {
        w.parts_of = vec![
            (PART_LIGHT, 1, "door_lamp"),
            (PART_BILLBOARD, 2, "door_halo"),
            (PART_BILLBOARD, 3, "door_glow"),
            (PART_SOUND, 4, "door_lamp"),
        ]
    });
    let mut name = Str::new("lamp");
    let light: usize = invoke(&mut e, "iLight@ GetLightFromName", &[name.slot()]);
    let sound: usize = invoke(
        &mut e,
        "cSoundEntity@ GetSoundEntityFromName",
        &[name.slot()],
    );
    let lens: usize = invoke(&mut e, "cLensFlare@ GetLensFlareFromName", &[name.slot()]);
    assert_eq!((light, sound, lens), (1, 4, 0));
    assert_eq!(invoke::<i32>(&mut e, "int GetBillboardNum", &[]), 2);
    for (mut index, want) in [(1i32, 3usize), (2, 0), (-1, 0)] {
        let got: usize = invoke(&mut e, "cBillboard@ GetBillboard(int", &[slot(&mut index)]);
        assert_eq!(got, want, "index {index}");
    }
}

#[test]
fn class_name_prefers_the_script_class() {
    let mut e = entity();
    assert_eq!(class_name_field(e.ptr()), CLASS_NAME);
    world(|w| w.class = "cScrDoor");
    assert_eq!(class_name_field(e.ptr()), SCRIPT_CLASS_NAME);
    assert_eq!(names(e.ptr()).str_at(SCRIPT_CLASS_NAME), b"cScrDoor");
}

#[test]
fn main_body_falls_back_to_the_agent_body() {
    let mut e = entity();
    assert_eq!(
        invoke::<usize>(&mut e, "iPhysicsBody@ GetMainBody", &[]),
        0x55
    );
    world(|w| w.parts.main_body = 0x50);
    assert_eq!(
        invoke::<usize>(&mut e, "iPhysicsBody@ GetMainBody", &[]),
        0x50
    );
}

#[test]
fn effects_stay_off_while_the_entity_is_inactive() {
    let mut e = entity();
    let (mut on, mut fade) = (true, false);
    for active in [false, true] {
        e.core.mbActive = active;
        invoke::<u8>(
            &mut e,
            "void SetEffectsActive",
            &[slot(&mut on), slot(&mut fade)],
        );
        assert!(e.core.mbEffectsActive);
    }
    assert_eq!(take(), ["effects false false", "effects true false"]);
}

#[test]
fn global_space_animation_resets_the_mesh_once() {
    let mut e = entity();
    e.core.mvScale = v3(2.0, 2.0, 2.0);
    let (mut anim, mut callback) = (Str::new("walk"), Str::new(""));
    let (mut fade, mut looping, mut transition, mut global) = (0.5f32, true, true, true);
    for _ in 0..2 {
        invoke::<i32>(
            &mut e,
            "int PlayAnimation",
            &[
                anim.slot(),
                slot(&mut fade),
                slot(&mut looping),
                slot(&mut transition),
                callback.slot(),
                slot(&mut global),
            ],
        );
    }
    assert!(e.core.mbGlobalSpaceAnim);
    assert_eq!(take(), ["play walk 0.5 true", "play walk 0.5 true"]);
    let set = WORLD.with_borrow(|w| w.set.clone());
    assert_eq!(
        (set.len(), set[0].0, set[0].1.m[0][0]),
        (1, MESH as usize, 2.0)
    );
}

#[test]
fn connections_and_collide_callbacks_use_the_other_entity_name() {
    let mut e = entity();
    let mut other = FakeEnt::named("lever");
    set_host(&FAKE);
    let (mut handle, mut none) = (other.ptr(), std::ptr::null_mut::<c_void>());
    let (mut name, mut func) = (Str::new("link"), Str::new("OnHit"));
    let (mut invert, mut states) = (true, 2i32);
    for target in [&mut none, &mut handle] {
        invoke::<u8>(
            &mut e,
            "void AddConnection",
            &[
                name.slot(),
                slot(target),
                slot(&mut invert),
                slot(&mut states),
            ],
        );
    }
    for target in [&mut none, &mut handle] {
        invoke::<u8>(
            &mut e,
            "void AddCollideCallback",
            &[slot(target), func.slot()],
        );
    }
    invoke::<u8>(&mut e, "void RemoveConnection", &[name.slot()]);
    invoke::<u8>(&mut e, "void RemoveAllConnections", &[]);
    invoke::<u8>(&mut e, "void RemoveCollideCallback", &[name.slot()]);
    assert_eq!(
        take(),
        [
            "connect link lever true 2",
            "collide lever OnHit",
            "disconnect Some(\"link\")",
            "disconnect None",
            "uncollide link"
        ]
    );
}

#[test]
fn script_variables_are_stored_as_text() {
    let mut e = entity();
    let mut key = Str::new("k");
    let mut value = 0.1f32;
    invoke::<u8>(&mut e, "void SetVarFloat", &[key.slot(), slot(&mut value)]);
    assert_eq!(
        names(e.ptr()).var(b"k"),
        float_to_string(0.1, 20, false).as_slice()
    );
    assert!(names(e.ptr()).var(b"k").starts_with(b"0.1"));
    let mut color = Color {
        r: 1.0,
        g: 0.5,
        b: 0.0,
        a: 0.25,
    };
    let mut reference = &raw mut color;
    invoke::<u8>(
        &mut e,
        "void SetVarColor",
        &[key.slot(), slot(&mut reference)],
    );
    assert_eq!(names(e.ptr()).var(b"k"), b"1 0.5 0 0.25");
    let got: [f32; 4] = invoke(&mut e, "cColor GetVarColor", &[key.slot()]);
    assert_eq!(got, [1.0, 0.5, 0.0, 0.25]);
}

#[test]
fn limit_sound_keeps_the_max_speed_above_the_min_speed() {
    let _e = entity();
    set_limit_sound(1 as P, false, b"a", 5.0);
    set_limit_sound(1 as P, true, b"b", 5.0);
    assert_eq!(take(), ["limit false a 5 15", "limit true b 5 30"]);
}

#[test]
fn gui_setup_colours_the_screen_or_warns_about_a_missing_sub_mesh() {
    let mut e = entity();
    let color = |r| Color {
        r,
        ..Default::default()
    };
    let size = Vector2f { x: 640.0, y: 480.0 };
    let (mul, clear, offline) = (color(1.0), color(2.0), color(3.0));
    create_and_setup_gui(e.ptr(), b"screen", &mul, &clear, &offline, &size);
    assert_eq!(take(), ["gui 640 2 3", "screen screen", "3d 1"]);
    create_and_setup_gui(e.ptr(), b"gone", &mul, &clear, &offline, &size);
    assert_eq!(take()[2], "SOMA: GUI submesh 'gone' not found on 'door'\n");
    e.imgui = 0x30;
    create_and_setup_gui(e.ptr(), b"screen", &mul, &clear, &offline, &size);
    assert!(take().is_empty());
}

fn with_parent(run: impl FnOnce(P, P)) {
    let mut child = entity();
    let mut parent = FakeEnt::named("cart");
    parent.bodies = vec![0x20];
    child.bodies = vec![0x30];
    let mut roster = Box::<Roster>::default();
    parent.join(&mut roster);
    PHYSICS.with_borrow_mut(|p| p.current_map = &raw const *roster as usize);
    world(|w| {
        w.body_names = vec![(0x20, "cart_wheel")];
        w.subs = vec![(0x20, moved(4.0, 0.0, 0.0))];
    });
    run(child.ptr(), parent.ptr());
    PHYSICS.with_borrow_mut(|p| p.current_map = 0);
}

fn attach(child: P, parent: P, body: usize, socket: &[u8], snap: bool, locked: bool) {
    unsafe {
        ohpl_se_attach_to(
            child,
            parent,
            body as P,
            Text::new(socket),
            true,
            snap,
            locked,
        )
    };
}

fn attached(ent: P) -> bool {
    let mut state = std::mem::MaybeUninit::uninit();
    unsafe { ohpl_se_attachment_get(ent, state.as_mut_ptr()) }
}

#[test]
fn attached_child_follows_its_parent_body_and_lets_go_when_the_body_leaves() {
    with_parent(|child, parent| {
        attach(child, parent, 0x20, b"", true, true);
        assert_eq!(take(), ["pose 4"]);
        unsafe { ohpl_se_update_attachment(child) };
        assert!(take().is_empty());
        world(|w| w.subs = vec![(0x20, moved(9.0, 0.0, 0.0))]);
        unsafe { ohpl_se_update_attachment(child) };
        let seen = take();
        assert_eq!(seen[..2], ["pose 5", "enable 48"]);
        assert!(seen[2].starts_with("call void OnAttachmentUpdate"));
        unsafe { &mut *parent.cast::<FakeEnt>() }.bodies.clear();
        unsafe { ohpl_se_update_attachment(child) };
        assert!(take().is_empty() && !attached(child));
    });
}

#[test]
fn attaching_to_nothing_or_itself_drops_the_old_attachment() {
    with_parent(|child, parent| {
        for target in [std::ptr::null_mut(), child] {
            attach(child, parent, 0x20, b"", false, false);
            assert!(attached(child));
            attach(child, target, 0, b"", false, false);
            assert!(!attached(child));
        }
    });
}

#[test]
fn missing_socket_warns_and_follows_the_parent_entity() {
    with_parent(|child, parent| {
        world(|w| w.parts.camera = 0x60);
        attach(child, parent, 0, b"hook", false, false);
        assert_eq!(take(), ["SOMA: socket 'hook' not found on 'cart'\n"]);
        unsafe { ohpl_se_update_attachment(child) };
        assert!(attached(child));
        assert_eq!(WORLD.with_borrow(|w| w.set[0].0), 0x60);
    });
}

#[test]
fn body_by_name_takes_the_suffix_match_and_ignores_an_empty_name() {
    with_parent(|_, parent| {
        let find = |n: &[u8]| unsafe { ohpl_se_body_by_name(parent, Text::new(n)) } as usize;
        assert_eq!(
            (find(b"wheel"), find(b"cart_wheel"), find(b"")),
            (0x20, 0x20, 0)
        );
    });
}

#[test]
fn destroying_releases_the_cpp_members() {
    let mut e = entity();
    let core = Box::into_raw(Box::default());
    let names = Box::into_raw(Box::default());
    unsafe { ohpl_se_destroy(e.ptr(), core, names) };
    assert_eq!(take(), [format!("release {}", e.ptr() as usize)]);
}

#[test]
fn saved_attachment_state_reads_back_field_for_field() {
    let mut e = entity();
    let state = AttachState {
        parent: Text::new(b"cart"),
        socket: Text::new(b"hook"),
        body: 0x20 as P,
        parent_prev: moved(1.0, 0.0, 0.0),
        offset: moved(2.0, 0.0, 0.0),
        use_rotation: true,
        locked: false,
    };
    let mut read = std::mem::MaybeUninit::uninit();
    let read = unsafe {
        ohpl_se_attachment_set(e.ptr(), &state);
        assert!(ohpl_se_attachment_get(e.ptr(), read.as_mut_ptr()));
        read.assume_init()
    };
    assert_eq!(
        (shown(read.parent), shown(read.socket)),
        ("cart".into(), "hook".into())
    );
    assert_eq!(read.body as usize, 0x20);
    assert_eq!((read.parent_prev.m[0][3], read.offset.m[0][3]), (1.0, 2.0));
    assert_eq!((read.use_rotation, read.locked), (true, false));
    unsafe { ohpl_se_remove_attachment(e.ptr()) };
    assert!(!attached(e.ptr()));
}
