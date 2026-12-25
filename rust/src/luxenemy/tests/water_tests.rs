use super::super::a4_state::{H, Io as A4Io, OP_ANIM_PREV_TIME, OP_ANIM_TIME, Table};
use super::super::water::*;
use super::*;
use crate::physics::surf;
use std::ffi::{CStr, c_void};

const ANIM: usize = 0x90;
const SURFACE_Y: f32 = 4.0;

struct Pool {
    in_water: bool,
    anim: usize,
    surface: *mut c_void,
    events: Vec<(i32, f32)>,
    splashes: Vec<(i32, String, [f32; 3])>,
}

unsafe extern "C" fn call(ctx: *mut c_void, op: u32, io: *mut A4Io) -> i32 {
    let (pool, io) = unsafe { (&mut *ctx.cast::<Pool>(), &mut *io) };
    match op {
        OP_WATER => {
            (io.p[0], io.p[1]) = (pool.anim as *mut c_void, pool.surface);
            io.f[0] = SURFACE_Y;
            return pool.in_water.into();
        }
        OP_ANIM_PREV_TIME => io.f[0] = 1.0,
        OP_ANIM_TIME => io.f[0] = 1.5,
        OP_ANIM_EVENT_COUNT => return pool.events.len() as i32,
        OP_ANIM_EVENT => {
            let (kind, time) = pool.events[io.i[0] as usize];
            io.f[0] = time;
            return kind;
        }
        OP_WATER_SPLASH => {
            let name = unsafe { CStr::from_ptr(io.p[0].cast_const().cast()) };
            let name = name.to_str().expect("ascii").to_owned();
            let [x, y, z, ..] = io.f;
            pool.splashes.push((io.i[0], name, [x, y, z]));
        }
        _ => panic!("unexpected op {op}"),
    }
    0
}

unsafe extern "C" fn no_op(_: i32, _: *mut crate::physics::wreg::Wa) -> usize {
    0
}

fn splashes(
    names: [&[u8]; 2],
    events: &[(i32, f32)],
    edit: impl FnOnce(&mut Pool),
) -> Vec<(i32, String, [f32; 3])> {
    let state = surf::new(no_op, 0);
    let rs = unsafe { (*state).rs };
    let fast = surf::create_impact(rs, 5.0, false) as *mut surf::Impact;
    let slow = surf::create_impact(rs, 1.0, false) as *mut surf::Impact;
    unsafe {
        (*fast).strs = [b"fast.snt".to_vec(), b"fast.ps".to_vec()];
        (*slow).strs = names.map(<[u8]>::to_vec);
    }
    let mut surface = [0_usize, 0, state as usize];
    let mut pool = Pool {
        in_water: true,
        anim: ANIM,
        surface: surface.as_mut_ptr().cast(),
        events: events.to_vec(),
        splashes: Vec::new(),
    };
    edit(&mut pool);
    let table = Table {
        ctx: (&raw mut pool).cast(),
        call,
    };
    let mut body = Fake::new();
    body.pos = v3(1.0, 2.0, 3.0);
    splash_on_step(&H(&table), &mut body);
    surf::free(rs);
    pool.splashes
}

#[test]
fn a_step_event_in_the_frame_splashes_at_the_water_surface() {
    let at = [1.0, SURFACE_Y + 0.01, 3.0];
    let step = [(0, 1.2), (EVENT_STEP, 1.0)];
    let both = splashes([b"wade.snt", b"wade.ps"], &step, |_| {});
    let expected = [
        (SPLASH_PS, "wade.ps".to_owned(), at),
        (SPLASH_SOUND, "wade.snt".to_owned(), at),
    ];
    assert_eq!(both, expected);
    let sound = splashes([b"wade.snt", b""], &step, |_| {});
    assert_eq!(sound, expected[1..]);
}

#[test]
fn no_splash_without_water_animation_or_step_event() {
    let names: [&[u8]; 2] = [b"wade.snt", b"wade.ps"];
    let step = [(EVENT_STEP, 1.2)];
    assert!(splashes(names, &step, |p| p.in_water = false).is_empty());
    assert!(splashes(names, &step, |p| p.anim = 0).is_empty());
    assert!(splashes(names, &step, |p| p.surface = std::ptr::null_mut()).is_empty());
    for miss in [(EVENT_STEP, 0.9), (EVENT_STEP, 1.5), (3, 1.2)] {
        assert!(splashes(names, &[miss], |_| {}).is_empty(), "{miss:?}");
    }
}
