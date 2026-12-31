use super::a7_area::{
    A7Area, Pod, T_EXAMINE, T_LADDER, T_LIQUID, T_ROPE, T_SCRIPT, T_SIGN, T_SLIME, T_STICKY, st,
};
use super::a7_shell;
use super::a7_shell_tests as shell;
use super::abody::{self, ADD, NEW, Placement, ROPE_TYPE};
use super::ashell::{self, doc, ent, ladder, ui, var};
use super::aupd::aop;
use super::mhost::{self, A, S};
use crate::engine_api::tests::fake_body;
use crate::luxsave::layout_ar as lay;
use crate::types::{Matrixf, Vector3f};
use std::sync::{Mutex, MutexGuard};

#[derive(Clone)]
struct Op {
    op: i32,
    sub: i32,
    p: [usize; 6],
    i: [i32; 4],
    f: [f32; 3],
    s: [Vec<u8>; 2],
}

static LOG: Mutex<Vec<Op>> = Mutex::new(Vec::new());
static CALLBACK: Mutex<bool> = Mutex::new(false);
static SANITY: Mutex<f32> = Mutex::new(100.0);
static FITS_FROM: Mutex<f32> = Mutex::new(0.0);
static NEW_SHELL: Mutex<(usize, usize)> = Mutex::new((0, 0));

unsafe extern "C" fn fake(o: i32, a: *mut A) {
    let a = unsafe { &mut *a };
    let text = |s: &S| mhost::slice_of(s.p, s.n).to_vec();
    LOG.lock().unwrap().push(Op {
        op: o,
        sub: a.i[0],
        p: a.p,
        i: a.i,
        f: [a.f[0], a.f[1], a.f[2]],
        s: [text(&a.s[0]), text(&a.s[1])],
    });
    match (o, a.i[0]) {
        (aop::AREA, NEW) => (a.r, a.p[1]) = *NEW_SHELL.lock().unwrap(),
        (aop::UI, ui::FACTS) => {
            a.i[1] = i32::from(*CALLBACK.lock().unwrap());
            a.i[2] = 0;
            a.f[0] = *SANITY.lock().unwrap();
            a.p[1..5].copy_from_slice(&[10, 11, 12, 13]);
        }
        (aop::LADDER, ladder::READ) => {
            a.f[..9].copy_from_slice(&[0.6, 1.8, 0.6, 0.0, 1.0, 0.0, 2.0, 1.0, 3.0]);
        }
        (aop::LADDER, ladder::FITS) => a.i[1] = i32::from(a.f[1] >= *FITS_FROM.lock().unwrap()),
        (aop::ENV, _) => {
            a.p[1] = fake_body("env");
            a.f[3..6].copy_from_slice(&[1.0, 4.0, 1.0]);
        }
        (aop::VAR, var::FLOAT) => a.f[0] += 1.0,
        (aop::VAR, var::STRING) => {
            let key = mhost::slice_of(a.s[0].p, a.s[0].n);
            let echo = [&b"Callback"[..], b"Sound", b"PS"]
                .iter()
                .any(|end| key.ends_with(end));
            a.rs[0] = if echo { a.s[0] } else { S::of(b"stone") };
        }
        (aop::MATERIAL, 0) => a.r = 77,
        (aop::MATERIAL, 1) => a.rs[0] = S::of(b"water_mat"),
        (aop::BODY_IDS, 0) => a.i[1..3].copy_from_slice(&[21, 22]),
        (aop::BODY_IDS, 1) => a.r = 91,
        (aop::CFG, 0) => a.f[0] = 2.5,
        (aop::CFG, 1) => a.rs[0] = a.s[1],
        (aop::DOC, doc::STRING) => a.rs[0] = a.s[0],
        (aop::DOC, doc::OPEN) => a.i[1] = 1,
        (aop::DOC, doc::FLOAT) => a.f[0] = 7.0,
        _ => {}
    }
}

fn start() -> MutexGuard<'static, ()> {
    let g = mhost::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    mhost::set_host(Some(fake));
    LOG.lock().unwrap().clear();
    *CALLBACK.lock().unwrap() = false;
    *SANITY.lock().unwrap() = 100.0;
    *FITS_FROM.lock().unwrap() = 0.0;
    g
}

fn area(kind: i32) -> Box<A7Area> {
    Box::new(A7Area::new(kind).unwrap())
}

fn call(method: i32, a: &mut A7Area, io: &mut A) {
    unsafe { ashell::ohpl_a7_area_call(method, a, 5 as *mut _, io) };
}

fn ask(method: i32, a: &mut A7Area) -> A {
    let mut io = A::new();
    call(method, a, &mut io);
    io
}

fn logged(op: i32) -> Vec<Op> {
    LOG.lock()
        .unwrap()
        .iter()
        .filter(|c| c.op == op)
        .cloned()
        .collect()
}

fn ladder_area() -> Box<A7Area> {
    let mut a = area(T_LADDER);
    if let Pod::Ladder(l) = &mut a.pod {
        l.max_y = 5.0;
        l.min_y = 0.0;
    }
    a
}

#[test]
fn ladder_climb_enters_above_the_first_fitting_position() {
    let _g = start();
    *FITS_FROM.lock().unwrap() = 1.15;
    let mut a = ladder_area();
    assert_eq!(ask(ashell::ON_INTERACT, &mut a).i[0], 1);
    let ladder_ops = logged(aop::LADDER);
    let enter = ladder_ops.last().unwrap();
    let last_fit = &ladder_ops[ladder_ops.len() - 2];
    assert_eq!((enter.sub, enter.p[0]), (ladder::ENTER, 5));
    assert_eq!((enter.f[0], enter.f[2]), (last_fit.f[0], last_fit.f[2]));
    assert!(last_fit.f[1] >= 1.15);
    assert!((enter.f[1] - last_fit.f[1] - 0.1).abs() < 1e-5);
}

#[test]
fn ladder_without_room_refuses_the_interaction() {
    let _g = start();
    *FITS_FROM.lock().unwrap() = 1000.0;
    let mut a = ladder_area();
    assert_eq!(ask(ashell::ON_INTERACT, &mut a).i[0], 0);
    assert!(logged(aop::LADDER).iter().all(|c| c.sub != ladder::ENTER));
}

#[test]
fn examine_text_and_sound_follow_sanity() {
    let _g = start();
    let mut a = area(T_EXAMINE);
    if let Pod::Examine(s) = &mut a.pod {
        s.insane_limit = 40.0;
    }
    for (i, v) in [
        (st::DESC_CAT, "cat"),
        (st::DESC_ENTRY, "entry"),
        (st::INSANE_CAT, "icat"),
        (st::INSANE_ENTRY, "ientry"),
        (st::EXAMINE_SOUND, "snd"),
        (st::INSANE_SOUND, "isnd"),
    ] {
        a.strs[i] = v.into();
    }
    for (sanity, text, sound) in [
        (90.0, [b"cat".to_vec(), b"entry".to_vec()], b"snd".to_vec()),
        (
            10.0,
            [b"icat".to_vec(), b"ientry".to_vec()],
            b"isnd".to_vec(),
        ),
    ] {
        LOG.lock().unwrap().clear();
        *SANITY.lock().unwrap() = sanity;
        if let Pod::Examine(s) = &mut a.pod {
            s.play_sound_count = 0.0;
        }
        assert_eq!(ask(ashell::ON_INTERACT, &mut a).i[0], 1);
        let shown = logged(aop::UI);
        assert_eq!((shown[1].sub, &shown[1].s), (ui::MESSAGE, &text));
        assert_eq!((shown[2].sub, &shown[2].s[0]), (ui::GUI_SOUND, &sound));
    }
}

#[test]
fn crosshair_picks_from_the_host_table_and_only_signs_have_focus_text() {
    let _g = start();
    let mut sign = area(T_SIGN);
    sign.strs[st::TEXT_CAT] = b"signs".to_vec();
    assert_eq!(ask(ashell::CROSSHAIR, &mut sign).i[0], 10);
    assert_eq!(ask(ashell::CROSSHAIR, &mut ladder_area()).i[0], 12);
    assert_eq!(ask(ashell::CROSSHAIR, &mut area(T_LIQUID)).i[0], 13);
    let text = ask(ashell::FOCUS_TEXT, &mut sign);
    assert_eq!(
        (text.i[0], mhost::slice_of(text.rs[0].p, text.rs[0].n)),
        (1, &b"signs"[..])
    );
    assert_eq!(ask(ashell::FOCUS_TEXT, &mut ladder_area()).i[0], 0);
}

#[test]
fn init_marks_sticky_areas_for_the_full_game_save() {
    let _g = start();
    let mut a = area(T_STICKY);
    let mut io = A::new();
    io.s[0] = S::of(b"glue");
    call(ashell::INIT, &mut a, &mut io);
    let save = logged(aop::ENT_SAVE);
    assert_eq!((save.len(), save[0].p[0], save[0].i[1]), (1, 5, 1));
    assert_eq!(a.name, b"glue");

    LOG.lock().unwrap().clear();
    call(ashell::INIT, &mut area(T_SIGN), &mut io);
    assert!(logged(aop::ENT_SAVE).is_empty());
    let focus = logged(aop::ENTITY);
    assert_eq!((focus[0].sub, focus[0].f[0]), (ent::MAX_FOCUS, 2.5));
}

#[test]
fn liquid_loads_vars_through_the_loader_and_sets_up_its_surface() {
    let _g = start();
    let mut a = area(T_LIQUID);
    *NEW_SHELL.lock().unwrap() = (9, &raw mut *a as usize);
    let size = Vector3f {
        x: 1.0,
        y: 4.0,
        z: 1.0,
    };
    let at = Placement {
        world: 8,
        size,
        mtx: Matrixf::default(),
    };
    unsafe { abody::load(3, 3, b"water", 1, true, &at) };
    assert!(logged(aop::VAR).iter().all(|c| c.p[0] == 3));
    let found = logged(aop::MATERIAL);
    assert_eq!(
        (found[0].p[0], found[0].p[1], found[0].s[0].as_slice()),
        (9, 8, &b"stone"[..])
    );
    assert_eq!(a.material, 77);
    let Pod::Liquid(l) = a.pod else { panic!() };
    assert_eq!((l.density, l.player_speed_mul), (1.0, 1.8));
    assert_eq!(l.surface_plane, [0.0, 1.0, 0.0, -2.0]);
}

#[test]
fn rope_loader_reads_the_file_and_creates_no_body() {
    let _g = start();
    let mut a = area(T_ROPE);
    *NEW_SHELL.lock().unwrap() = (9, &raw mut *a as usize);
    let mut mtx = Matrixf::default();
    mtx.m[0][3] = 1.0;
    mtx.m[1][3] = 2.0;
    mtx.m[2][3] = 3.0;
    let at = Placement {
        world: 8,
        size: Vector3f::default(),
        mtx,
    };
    unsafe { abody::load(3, ROPE_TYPE, b"rope", 1, false, &at) };
    let areas: Vec<i32> = logged(aop::AREA).iter().map(|c| c.sub).collect();
    assert_eq!(areas, [NEW, ADD]);
    let Pod::Rope(r) = a.pod else { panic!() };
    assert_eq!(
        r.start_pos,
        Vector3f {
            x: 1.0,
            y: 2.0,
            z: 3.0
        }
    );
    assert_eq!(logged(aop::SET_ACTIVE)[0].i[0], 0);
    assert_eq!((r.segment_length, r.radius), (7.0, 7.0));
    let docs: Vec<i32> = logged(aop::DOC).iter().map(|c| c.sub).collect();
    assert_eq!(
        (docs.first(), docs.last()),
        (Some(&doc::OPEN), Some(&doc::CLOSE))
    );
}

#[test]
fn script_areas_interact_only_with_a_callback() {
    let _g = start();
    let mut a = area(T_SCRIPT);
    assert_eq!(ask(ashell::ON_INTERACT, &mut a).i[0], 0);
    assert_eq!(ask(ashell::CAN_INTERACT, &mut a).i[0], 0);
    *CALLBACK.lock().unwrap() = true;
    assert_eq!(ask(ashell::ON_INTERACT, &mut a).i[0], 1);
    assert_eq!(ask(ashell::CAN_INTERACT, &mut a).i[0], 1);
}

#[test]
fn strings_and_save_data_go_through_the_entry() {
    let _g = start();
    let mut a = area(T_SIGN);
    a.strs[st::TEXT_ENTRY] = b"entry".to_vec();
    let mut io = A::new();
    io.i[0] = st::TEXT_ENTRY as i32;
    call(ashell::STR, &mut a, &mut io);
    assert_eq!(mhost::slice_of(io.rs[0].p, io.rs[0].n), b"entry");

    let mut d = shell::zeroed::<lay::cLuxArea_Sign_SaveData>();
    io = A::new();
    io.p[0] = std::ptr::from_mut(&mut *d) as usize;
    io.p[1] = 8;
    a.base.body_id = 7;
    call(ashell::SAVE, &mut a, &mut io);
    let mut b = area(T_SIGN);
    call(ashell::LOAD, &mut b, &mut io);
    assert_eq!(
        (b.base.body_id, b.strs[st::TEXT_ENTRY].as_slice()),
        (7, &b"entry"[..])
    );
    let body = logged(aop::AREA);
    assert_eq!(
        (body[0].sub, body[0].p[0], body[0].p[1]),
        (abody::BODY, 5, 8)
    );
}

fn init(a: &mut A7Area) {
    *NEW_SHELL.lock().unwrap() = (9, std::ptr::from_mut(a) as usize);
    let at = Placement {
        world: 8,
        size: Vector3f::default(),
        mtx: Matrixf::default(),
    };
    let kind = match a.pod {
        Pod::Script(_) => T_SCRIPT,
        Pod::Sticky(_) => T_STICKY,
        Pod::Slime(_) => T_SLIME,
        _ => ROPE_TYPE,
    };
    unsafe { abody::load(3, kind, b"area", 1, true, &at) };
}

#[test]
fn script_loader_binds_each_callback_to_its_own_slot() {
    let _g = start();
    init(&mut area(T_SCRIPT));
    let bound: Vec<(i32, Vec<u8>)> = logged(aop::ENTITY)
        .into_iter()
        .filter(|c| c.sub != ent::MAX_FOCUS)
        .map(|c| (c.sub, c.s[0].clone()))
        .collect();
    assert_eq!(
        bound,
        [
            (ent::LOOK_AT, b"PlayerLookAtCallback".to_vec()),
            (ent::INTERACT, b"PlayerInteractCallback".to_vec()),
        ]
    );
}

#[test]
fn sticky_loader_preloads_sounds_and_particles_apart() {
    let _g = start();
    init(&mut area(T_STICKY));
    let preloaded: Vec<(i32, Vec<u8>)> = logged(aop::PRELOAD)
        .into_iter()
        .map(|c| (c.sub, c.s[0].clone()))
        .collect();
    assert_eq!(
        preloaded,
        [
            (0, b"AttachSound".to_vec()),
            (0, b"DetachSound".to_vec()),
            (1, b"AttachPS".to_vec()),
            (1, b"DetachPS".to_vec()),
        ]
    );
}

#[test]
fn slime_loader_reads_strings_from_the_config() {
    let _g = start();
    let mut a = area(T_SLIME);
    init(&mut a);
    assert_eq!(a.strs[st::SLIME_SOUND], b"SlimeType0_AttackSound");
    assert_eq!(a.strs[st::SLIME_PS], b"SlimeType0_AttackPS");
}

#[test]
fn rope_loader_takes_strings_from_the_settings_file() {
    let _g = start();
    let mut a = area(T_ROPE);
    init(&mut a);
    assert_eq!(a.strs[st::ROPE_MATERIAL], b"Material");
    assert_eq!(a.strs[st::ROPE_SOUND], b"Sound");
}

#[test]
fn liquid_save_writes_the_material_name() {
    let _g = start();
    let mut a = area(T_LIQUID);
    a.material = 77;
    let mut d = shell::zeroed::<lay::cLuxArea_Liquid_SaveData>();
    let mut io = A::new();
    io.p[0] = std::ptr::from_mut(&mut *d) as usize;
    call(ashell::SAVE, &mut a, &mut io);
    assert_eq!(a7_shell::read_str(&d.msPhysicsMaterial), b"water_mat");
}

#[test]
fn sticky_attachment_is_saved_and_found_by_entity_then_body_id() {
    let _g = start();
    let mut a = area(T_STICKY);
    if let Pod::Sticky(s) = &mut a.pod {
        s.attached_body = 50;
    }
    let mut d = shell::zeroed::<lay::cLuxArea_Sticky_SaveData>();
    let mut io = A::new();
    io.p[0] = std::ptr::from_mut(&mut *d) as usize;
    io.p[1] = 8;
    call(ashell::SAVE, &mut a, &mut io);
    assert_eq!((d.mlAttachedEntityID, d.mlAttachedBodyID), (21, 22));
    let mut b = area(T_STICKY);
    call(ashell::LOAD, &mut b, &mut io);
    let lookup = logged(aop::BODY_IDS).pop().unwrap();
    assert_eq!((lookup.p[0], lookup.i[1], lookup.i[2]), (5, 21, 22));
    let Pod::Sticky(s) = b.pod else { panic!() };
    assert_eq!(s.attached_body, 91);
}

#[test]
fn ladder_setup_takes_its_extent_from_the_body() {
    let _g = start();
    let mut a = area(T_LADDER);
    unsafe { ashell::setup(&raw mut *a, 5) };
    let Pod::Ladder(l) = a.pod else { panic!() };
    assert_eq!((l.max_y, l.min_y), (2.0, -2.0));
    assert_eq!(
        l.forward,
        Vector3f {
            x: 0.0,
            y: 0.0,
            z: 1.0
        }
    );
}

#[test]
fn start_rotation_faces_against_the_ladder_forward() {
    let _g = start();
    let mut a = area(T_LADDER);
    if let Pod::Ladder(l) = &mut a.pod {
        l.forward.x = 1.0;
    }
    let io = ask(ashell::START_ROTATION, &mut a);
    assert_eq!(io.i[0], 0);
    let back = -1.5 * std::f32::consts::PI;
    assert!((io.f[1] - back).abs() < 1e-3, "{:?}", io.f);
}

#[test]
fn update_passes_the_step_to_the_area() {
    let _g = start();
    let mut a = area(T_EXAMINE);
    if let Pod::Examine(s) = &mut a.pod {
        s.play_sound_count = 1.0;
    }
    let mut io = A::new();
    io.f[0] = 0.25;
    call(ashell::UPDATE, &mut a, &mut io);
    let Pod::Examine(s) = a.pod else { panic!() };
    assert_eq!(s.play_sound_count, 0.75);
}

#[test]
fn detach_releases_the_attached_body() {
    let _g = start();
    let mut a = area(T_STICKY);
    if let Pod::Sticky(s) = &mut a.pod {
        s.attached_body = fake_body("stuck");
    }
    a.strs[st::DETACH_SOUND] = b"pop".to_vec();
    ask(ashell::DETACH, &mut a);
    assert_eq!(logged(aop::FX)[0].s[0], b"pop");
    let Pod::Sticky(s) = a.pod else { panic!() };
    assert_eq!(s.attached_body, 0);
}
