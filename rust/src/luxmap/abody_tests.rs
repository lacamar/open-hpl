use super::a7_area::{
    A7Area, T_EXAMINE, T_LADDER, T_ROPE, T_SCRIPT, T_SIGN, T_SLIME, T_STICKY, st,
};
use super::a7_ffi::Ctx;
use super::a7_shell::V;
use super::a7_shell_tests as shell;
use super::abody::{self, ADD, BODY, DESTROY, MOVE, NEW, Placement, ROPE_TYPE};
use super::aupd::{self, aop, body_at};
use super::mhost::{self, A, op};
use crate::engine_api::tests::fake_body;
use crate::luxsave::layout_ar as lay;
use crate::types::{Matrixf, Vector3f};
use std::sync::Mutex;

type Call = (i32, i32, [usize; 3], [i32; 3], [f32; 3], Vec<u8>, [f32; 16]);

static LOG: Mutex<Vec<Call>> = Mutex::new(Vec::new());
static REPLY: Mutex<(usize, usize)> = Mutex::new((0, 0));
static PARENT: Mutex<(i32, usize)> = Mutex::new((0, 0));
static RESPAWN: Mutex<Option<(usize, usize)>> = Mutex::new(None);
static AT_SETUP: Mutex<Vec<(bool, bool)>> = Mutex::new(Vec::new());

const PROP: usize = 40;
const BODY_COUNT: i32 = 3;

unsafe extern "C" fn fake(o: i32, a: *mut A) {
    let a = unsafe { &mut *a };
    let s = mhost::slice_of(a.s[0].p, a.s[0].n).to_vec();
    let (p, i, f) = (
        [a.p[0], a.p[1], a.p[2]],
        [a.i[0], a.i[1], a.i[2]],
        [a.f[0], a.f[1], a.f[2]],
    );
    LOG.lock().unwrap().push((o, a.i[0], p, i, f, s, a.m));
    let (kind, parent) = *PARENT.lock().unwrap();
    match (o, a.i[0]) {
        (aop::AREA, NEW) => (a.r, a.p[1]) = *REPLY.lock().unwrap(),
        (aop::DUMP_AREA, _) => (a.p[2], a.p[3]) = *REPLY.lock().unwrap(),
        (op::ENT_KIND, _) => a.i[0] = kind,
        (op::COLLIDER, 0) => a.i[0] = BODY_COUNT,
        (op::COLLIDER, 1) => a.r = parent,
        (aop::AREA, BODY) => {
            if let Some((area, body)) = *RESPAWN.lock().unwrap() {
                unsafe { (*(area as *mut A7Area)).body = body };
            }
        }
        (aop::ENV, _) => {
            if let Some((area, body)) = *RESPAWN.lock().unwrap() {
                a.p[1] = body;
                let area = unsafe { &*(area as *const A7Area) };
                let seen = (body_at(body).active(), area.strs[st::MATERIAL].is_empty());
                AT_SETUP.lock().unwrap().push(seen);
            }
        }
        _ => {}
    }
}

fn setup(shell: usize, area: usize) -> std::sync::MutexGuard<'static, ()> {
    let g = mhost::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    mhost::set_host(Some(fake));
    LOG.lock().unwrap().clear();
    *REPLY.lock().unwrap() = (shell, area);
    g
}

fn ops() -> Vec<(i32, i32)> {
    LOG.lock().unwrap().iter().map(|c| (c.0, c.1)).collect()
}

fn at(size: Vector3f, mtx: Matrixf) -> Placement {
    Placement {
        world: 8,
        size,
        mtx,
    }
}

#[test]
fn loader_creates_the_area_and_body_then_vars_add_active_setup() {
    let mut a = Box::new(A7Area::new(T_STICKY).unwrap());
    let _g = setup(9, &raw mut *a as usize);
    let mut mtx = Matrixf::default();
    mtx.m[1][3] = 2.5;
    let size = Vector3f {
        x: 1.0,
        y: 2.0,
        z: 3.0,
    };
    unsafe { abody::load(3, 4, b"stick", 12, true, &at(size, mtx)) };
    let seen = ops();
    let area: Vec<(i32, i32)> = seen
        .iter()
        .filter(|c| c.0 == aop::AREA || c.0 == aop::SET_ACTIVE)
        .copied()
        .collect();
    let want = [
        (aop::AREA, NEW),
        (aop::AREA, BODY),
        (aop::AREA, ADD),
        (aop::SET_ACTIVE, 1),
    ];
    assert_eq!(area, want);
    let vars = seen.iter().position(|c| c.0 == aop::VAR).unwrap();
    let add = seen.iter().position(|&c| c == (aop::AREA, ADD)).unwrap();
    assert!(vars > 1 && vars < add);
    let log = LOG.lock().unwrap().clone();
    assert_eq!(
        (log[0].3, log[0].5.as_slice()),
        ([NEW, 4, 12], b"stick".as_slice())
    );
    assert_eq!(
        (log[1].2[..2].to_vec(), log[1].4, log[1].6[7]),
        (vec![9, 8], [1.0, 2.0, 3.0], 2.5)
    );
    assert_eq!((log[add].2[0], log[add + 1].2[0]), (9, 9));
    assert_eq!((a.base.size, a.base.mtx), (size, mtx));
}

#[test]
fn loader_without_a_loading_map_stops_after_new() {
    let _g = setup(0, 0);
    let size = Vector3f {
        x: 1.0,
        y: 1.0,
        z: 1.0,
    };
    unsafe { abody::load(3, 0, b"x", 1, false, &at(size, Matrixf::default())) };
    assert_eq!(ops(), [(aop::AREA, NEW)]);
}

#[test]
fn area_types_map_onto_their_family_blocks() {
    let kinds: Vec<i32> = (-1..10).map(abody::kind_of).collect();
    assert_eq!(kinds, [T_ROPE, 0, 3, 5, 6, 7, 2, 1, 4, T_SLIME, T_SLIME]);
}

#[test]
fn open_binds_the_type_and_slots_and_close_destroys_the_body() {
    let _g = setup(0, 0);
    let mut ctx = Ctx::default();
    let o = unsafe { abody::ohpl_a7_area_open(&raw mut ctx, 4) };
    let a = unsafe { &mut *o.area };
    assert_eq!((a.base.area_type, ctx.areas.len()), (4, 1));
    assert_eq!(o.pod, a.pod_ptr());
    unsafe { *o.body = 77 };
    unsafe { abody::ohpl_a7_area_close(&raw mut ctx, o.area, 5 as *mut _) };
    assert_eq!(ops(), [(aop::AREA, DESTROY)]);
    assert_eq!(LOG.lock().unwrap()[0].2[..2], [5, 77]);
    assert!(ctx.areas.is_empty());

    let rope = unsafe { abody::ohpl_a7_area_open(&raw mut ctx, ROPE_TYPE) };
    assert_eq!(unsafe { (*rope.area).base.area_type }, T_ROPE);
    unsafe { abody::ohpl_a7_area_close(&raw mut ctx, rope.area, 5 as *mut _) };
    assert_eq!(ops().len(), 1);
}

fn v(x: f32, y: f32, z: f32) -> Vector3f {
    Vector3f { x, y, z }
}

struct Scene {
    a: Box<A7Area>,
    ctx: Box<Ctx>,
    parent: usize,
    _g: std::sync::MutexGuard<'static, ()>,
}

fn scene(kind: i32) -> Scene {
    let g = setup(0, 0);
    let (body, parent) = (fake_body("area"), fake_body("crate"));
    body_at(body).set_position(v(3.0, 1.0, 0.0));
    body_at(parent).set_position(v(1.0, 0.0, 0.0));
    *PARENT.lock().unwrap() = (0, parent);
    let mut a = Box::new(A7Area::new(kind).unwrap());
    a.body = body;
    let mut ctx = Box::<Ctx>::default();
    let prop = super::a7_map::Entity { p: PROP, typed: 0 };
    ctx.map.add_entity(prop, b"Crate", 5, false, false, false);
    Scene {
        a,
        ctx,
        parent,
        _g: g,
    }
}

impl Scene {
    fn attach(&mut self, prop: &[u8], index: i32) {
        unsafe { abody::attach_to_body(&raw mut *self.a, &raw mut *self.ctx, prop, index) };
    }

    fn moves_after_update(&mut self) -> Vec<(usize, [f32; 3])> {
        LOG.lock().unwrap().clear();
        unsafe { aupd::update(&raw mut *self.a, 7, &raw mut *self.ctx, 0.0) };
        let log = LOG.lock().unwrap();
        let moves = log.iter().filter(|c| (c.0, c.1) == (aop::AREA, MOVE));
        moves.map(|c| (c.2[1], c.4)).collect()
    }
}

#[test]
fn attached_script_area_follows_its_prop() {
    let mut s = scene(T_SCRIPT);
    s.attach(b"crate", 2);
    assert_eq!(
        (s.a.prop_name.as_slice(), s.a.base.body_id, s.a.parent_body),
        (b"crate".as_slice(), 2, s.parent)
    );
    assert_eq!(s.a.base.rel_offset, v(2.0, 1.0, 0.0));
    body_at(s.parent).set_position(v(5.0, 0.0, 2.0));
    assert_eq!(s.moves_after_update(), [(s.a.body, [4.0, 0.0, 2.0])]);
}

#[test]
fn area_types_with_their_own_update_do_not_follow() {
    for kind in [T_SIGN, T_LADDER, T_EXAMINE, T_SLIME] {
        let mut s = scene(kind);
        s.attach(b"crate", 0);
        assert_eq!(s.a.parent_body, s.parent);
        assert!(s.moves_after_update().is_empty());
    }
}

#[test]
fn failed_attach_detaches_and_keeps_the_body_id() {
    let cases = [
        (b"gone".as_slice(), 0, 0),
        (b"crate", 1, 0),
        (b"crate", 0, BODY_COUNT),
        (b"crate", 0, -1),
    ];
    for (prop, kind, index) in cases {
        let mut s = scene(T_SCRIPT);
        s.attach(b"crate", 1);
        PARENT.lock().unwrap().0 = kind;
        s.attach(prop, index);
        assert_eq!(
            (s.a.prop_name.len(), s.a.parent_body, s.a.base.body_id),
            (0, 0, 1)
        );
        assert!(s.moves_after_update().is_empty());
    }
}

#[test]
fn script_attach_resolves_the_area_block_and_map() {
    let mut s = scene(T_SCRIPT);
    *REPLY.lock().unwrap() = (&raw mut *s.a as usize, &raw mut *s.ctx as usize);
    unsafe { abody::attach_entity(9, b"crate", 0) };
    assert_eq!(s.a.parent_body, s.parent);
    let log = LOG.lock().unwrap();
    assert_eq!((log[0].0, log[0].2[0]), (aop::DUMP_AREA, 9));
}

#[test]
fn reattach_after_load_keeps_the_saved_offset() {
    let mut s = scene(T_SCRIPT);
    s.a.base.rel_offset = v(0.5, 0.25, 0.0);
    unsafe { abody::ohpl_a7_area_reattach(&raw mut *s.a, &raw mut *s.ctx) };
    assert!(ops().is_empty());
    s.a.prop_name = b"crate".to_vec();
    s.a.base.body_id = 2;
    unsafe { abody::ohpl_a7_area_reattach(&raw mut *s.a, &raw mut *s.ctx) };
    assert_eq!(
        (s.a.parent_body, s.a.base.rel_offset, s.a.base.body_id),
        (s.parent, v(0.5, 0.25, 0.0), 2)
    );
}

#[test]
fn set_active_reaches_the_area_body() {
    let mut s = scene(T_SCRIPT);
    unsafe { abody::ohpl_a7_area_set_active(&raw mut *s.a, false) };
    assert!(!body_at(s.a.body).active());
    unsafe { abody::ohpl_a7_area_set_active(&raw mut *s.a, true) };
    assert!(body_at(s.a.body).active());
    s.a.body = 0;
    unsafe { abody::ohpl_a7_area_set_active(&raw mut *s.a, true) };
}

#[test]
fn load_restores_base_then_body_active_setup_and_type_fields() {
    let mut s = scene(T_LADDER);
    let mut saved = Box::new(A7Area::new(T_LADDER).unwrap());
    saved.base.size = v(1.0, 2.0, 3.0);
    saved.base.mtx.m[1][3] = 2.5;
    saved.base.rel_offset = v(4.0, 5.0, 6.0);
    saved.base.body_id = 7;
    saved.prop_name = b"crate".to_vec();
    saved.strs[st::MATERIAL] = b"cat".to_vec();
    let t = shell::vt();
    let vt = unsafe { V::new(&t) };
    let mut d = shell::zeroed::<lay::cLuxArea_Ladder_SaveData>();
    unsafe { saved.save(std::ptr::from_mut(&mut *d).cast(), &vt) };
    for active in [false, true] {
        d.mbActive = u8::from(active);
        let fresh = fake_body("fresh");
        body_at(fresh).ent().set_active(!active);
        s.a.body = 0;
        s.a.strs[st::MATERIAL].clear();
        *RESPAWN.lock().unwrap() = Some((&raw mut *s.a as usize, fresh));
        AT_SETUP.lock().unwrap().clear();
        LOG.lock().unwrap().clear();
        let data = std::ptr::from_ref(&*d).cast();
        unsafe { abody::load_area(&raw mut *s.a, data, 9, 8, &vt) };
        assert_eq!(ops(), [(aop::AREA, BODY), (aop::ENV, 0)]);
        let log = LOG.lock().unwrap().clone();
        assert_eq!(
            (log[0].2[..2].to_vec(), log[0].4),
            (vec![9, 8], [1.0, 2.0, 3.0])
        );
        assert_eq!((log[0].6[7], log[1].2[0]), (2.5, 9));
        *RESPAWN.lock().unwrap() = None;
        assert_eq!(*AT_SETUP.lock().unwrap(), [(active, true)]);
    }
    assert_eq!(s.a.base, {
        let mut want = saved.base;
        want.area_type = s.a.base.area_type;
        want
    });
    assert_eq!(s.a.prop_name, b"crate");
    assert_eq!(s.a.strs[st::MATERIAL], b"cat");
}

#[test]
fn rope_load_creates_no_area_body() {
    let mut s = scene(T_ROPE);
    let t = shell::vt();
    let mut d = shell::zeroed::<lay::cLuxRope_SaveData>();
    for f in [
        &mut d.msEndPosNode,
        &mut d.msStartBody,
        &mut d.msEndBody,
        &mut d.msMaterial,
        &mut d.msSound,
    ] {
        f[0] = b"".as_ptr() as u64;
    }
    let data = std::ptr::from_ref(&*d).cast();
    LOG.lock().unwrap().clear();
    let vt = unsafe { V::new(&t) };
    unsafe { abody::load_area(&raw mut *s.a, data, 0, 0, &vt) };
    assert!(ops().is_empty());
}
