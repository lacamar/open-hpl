use super::a7_area::{A7Area, T_ROPE, T_SLIME, T_STICKY};
use super::a7_ffi::Ctx;
use super::abody::{self, ADD, BODY, DESTROY, LOAD_VARS, NEW, Placement, ROPE_TYPE, SETUP};
use super::aupd::aop;
use super::mhost::{self, A};
use crate::types::{Matrixf, Vector3f};
use std::sync::Mutex;

type Call = (i32, i32, [usize; 3], [i32; 3], [f32; 3], Vec<u8>, [f32; 16]);

static LOG: Mutex<Vec<Call>> = Mutex::new(Vec::new());
static REPLY: Mutex<(usize, usize)> = Mutex::new((0, 0));

unsafe extern "C" fn fake(o: i32, a: *mut A) {
    let a = unsafe { &mut *a };
    let s = mhost::slice_of(a.s[0].p, a.s[0].n).to_vec();
    let (p, i, f) = (
        [a.p[0], a.p[1], a.p[2]],
        [a.i[0], a.i[1], a.i[2]],
        [a.f[0], a.f[1], a.f[2]],
    );
    LOG.lock().unwrap().push((o, a.i[0], p, i, f, s, a.m));
    if (o, a.i[0]) == (aop::AREA, NEW) {
        (a.r, a.p[1]) = *REPLY.lock().unwrap();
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
    let want = [NEW, BODY, LOAD_VARS, ADD, -1, SETUP].map(|s| (aop::AREA, s));
    let want = want.map(|c| if c.1 < 0 { (aop::SET_ACTIVE, 1) } else { c });
    assert_eq!(ops(), want);
    let log = LOG.lock().unwrap().clone();
    assert_eq!(
        (log[0].3, log[0].5.as_slice()),
        ([NEW, 4, 12], b"stick".as_slice())
    );
    assert_eq!(
        (log[1].2[..2].to_vec(), log[1].4, log[1].6[7]),
        (vec![9, 8], [1.0, 2.0, 3.0], 2.5)
    );
    assert_eq!(
        (log[2].2, log[3].2[0], log[4].2[0], log[5].2[..2].to_vec()),
        ([9, 8, 3], 9, 9, vec![9, 8])
    );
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
    assert_eq!((o.base, o.pod), (a.base_ptr(), a.pod_ptr()));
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
