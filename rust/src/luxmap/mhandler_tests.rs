//! Map handler against a fake host: call order of a map change, current-map switch and pause bookkeeping.

use super::a7_ffi::Ctx;
use super::a7_map::{K_DISSOLVE, K_ENTITY, K_MAP, K_POS, K_START, K_USEITEM};
use super::mhandler::{H, Handler, hop};
use super::mhandler_ffi::ohpl_a13_handler_new;
use super::mhost::{self, A, S, op};
use super::mmap::{M, new_ctx};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

static LOG: Mutex<Vec<i32>> = Mutex::new(Vec::new());
static CTX: Mutex<usize> = Mutex::new(0);
static ARGS: Mutex<Vec<(i32, usize, i32)>> = Mutex::new(Vec::new());
static HEAR_OK: AtomicBool = AtomicBool::new(true);
static CONFIG_SAVED: Mutex<Vec<(i32, i32)>> = Mutex::new(Vec::new());

unsafe extern "C" fn fake(o: i32, a: *mut A) {
    let a = unsafe { &mut *a };
    LOG.lock().unwrap().push(o);
    ARGS.lock().unwrap().push((o, a.p[0], a.i[0]));
    if o == hop::CONFIG {
        CONFIG_SAVED.lock().unwrap().push((a.i[0], a.i[1]));
    }
    match o {
        hop::MAP_CTX => a.r = *CTX.lock().unwrap(),
        hop::MAP_NEW => {
            *CTX.lock().unwrap() = a.p[0];
            a.r = 0x77;
        }
        hop::FADE if a.i[0] == 2 => a.i[0] = 0,
        hop::HEARABLES => {
            a.i[0] = i32::from(HEAR_OK.load(Ordering::Relaxed));
            a.rs[0] = S::of(b"grunt\0\0brute\0");
        }
        hop::SOUND_INFO => a.rs[0] = S::of(b"grunt_step"),
        hop::CONFIG if a.i[0] == 0 => a.i[0] = 1,
        op::LOG => {}
        _ => {}
    }
}

fn setup() -> (H, std::sync::MutexGuard<'static, ()>) {
    let g = mhost::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    mhost::set_host(Some(fake));
    LOG.lock().unwrap().clear();
    ARGS.lock().unwrap().clear();
    *CTX.lock().unwrap() = Box::into_raw(Box::<Ctx>::default()) as usize;
    let h = Handler::create();
    // SAFETY: just created, leaked for the test.
    let h = unsafe { H::new(h) };
    h.init(0x99);
    (h, g)
}

fn ops() -> Vec<i32> {
    std::mem::take(&mut *LOG.lock().unwrap())
}

#[test]
fn change_map_fades_out_and_disables_the_player() {
    let (h, _g) = setup();
    h.change_map(b"03_dungeon", b"start", b"snd_a", b"snd_b");
    assert_eq!(ops(), [hop::PLAY_GUI_SOUND, hop::FADE, hop::PLAYER_ACTIVE]);
}

#[test]
fn pause_and_resume_reach_the_engine_once() {
    let (h, _g) = setup();
    h.pause_sounds();
    h.pause_sounds();
    h.resume_sounds();
    h.resume_sounds();
    assert_eq!(ops(), [hop::SOUND_ALL, hop::SOUND_ALL]);
}

#[test]
fn first_map_goes_through_the_enter_plan() {
    let (h, _g) = setup();
    h.set_current_map(0x10, false, true, b"start");
    let kinds: Vec<i32> = ops()
        .into_iter()
        .filter(|o| matches!(*o, hop::MODULE_MSG | hop::SET_CURRENT | hop::VIEW))
        .collect();
    assert_eq!(
        kinds,
        [
            hop::SET_CURRENT,
            hop::MODULE_MSG,
            hop::MODULE_MSG,
            hop::VIEW
        ]
    );
}

#[test]
fn no_change_pending_does_not_start_a_map_change() {
    let (h, _g) = setup();
    h.update(0.016);
    let o = ops();
    assert_eq!(o.first(), Some(&hop::CLEAR_RENDER_LISTS));
    assert!(!o.contains(&hop::SAVE_PENDING));
}

fn drops() -> Vec<(usize, i32)> {
    std::mem::take(&mut *ARGS.lock().unwrap())
        .into_iter()
        .filter(|(o, _, _)| *o == op::DROP)
        .map(|(_, p, k)| (p, k))
        .collect()
}

#[test]
fn map_context_drops_engine_objects_through_the_host() {
    let (_h, _g) = setup();
    let ctx = new_ctx();
    for kind in [K_ENTITY, K_DISSOLVE, K_START, K_POS, K_USEITEM] {
        let f = unsafe { &*ctx }.map.foreign(kind);
        unsafe { f.destroy(0x40 + kind) };
    }
    assert_eq!(
        drops(),
        [(0x40, 0), (0x41, 1), (0x43, 3), (0x44, 4), (0x45, 5)]
    );
    drop(unsafe { Box::from_raw(ctx) });
}

#[test]
fn load_map_hands_the_new_context_to_the_map_and_destroy_frees_it() {
    let (h, _g) = setup();
    let cmap = h.load_map(b"01_cellar.map", false);
    assert_eq!(cmap, 0x77);
    let ctx = *CTX.lock().unwrap() as *mut Ctx;
    assert_eq!(unsafe { M::new(ctx) }.cmap_ptr(), 0x77);
    ops();
    h.destroy_map(cmap, false);
    assert!(ops().contains(&op::WORLD_DESTROY));
    assert_eq!(drops(), [(0x77, K_MAP as i32)]);
}

#[test]
fn handler_new_installs_the_host() {
    let _g = mhost::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    mhost::set_host(None);
    LOG.lock().unwrap().clear();
    let h = ohpl_a13_handler_new(0x99, Some(fake));
    unsafe { H::new(h) }.pause_sounds();
    assert_eq!(ops(), [hop::SOUND_ALL]);
}

fn args_of(o: i32) -> Vec<(usize, i32)> {
    let args = std::mem::take(&mut *ARGS.lock().unwrap());
    args.into_iter()
        .filter(|a| a.0 == o)
        .map(|a| (a.1, a.2))
        .collect()
}

#[test]
fn hearables_and_started_sounds_go_through_the_host() {
    let (h, _g) = setup();
    h.load_hearables();
    assert_eq!(h.st().hearable, [&b"grunt"[..], b"", b"brute"]);
    HEAR_OK.store(false, Ordering::Relaxed);
    h.load_hearables();
    HEAR_OK.store(true, Ordering::Relaxed);
    assert_eq!(h.st().hearable.len(), 3);
    h.sound_entity_started(0x5a);
    assert_eq!(ops()[1..], [hop::HEARABLES, op::LOG, hop::SOUND_INFO]);
    assert_eq!(args_of(hop::SOUND_INFO), [(0x5a, 0)]);
}

#[test]
fn draw_sets_physics_state_only_with_a_physics_world() {
    use super::mshell::draw::*;
    let (h, _g) = setup();
    h.draw(0x31, false);
    h.st().physics_world = 0x8;
    h.draw(0x31, false);
    h.draw(0x31, true);
    let kinds: Vec<i32> = args_of(hop::DRAW).into_iter().map(|a| a.1).collect();
    let solid = [DEBUG_SOLID, ACTORS_SOLID];
    assert_eq!(
        kinds,
        [&solid[..], &[PHYSICS_STATE], &solid, &[TRANSLUCENT]].concat()
    );
}

#[test]
fn view_with_a_world_keeps_its_physics_world() {
    let (h, _g) = setup();
    let props = &mut unsafe { &mut *(*CTX.lock().unwrap() as *mut Ctx) }.props;
    props.phys = 0x66;
    h.set_current_map(0x10, false, true, b"start");
    assert_eq!(h.st().physics_world, 0);
    props.world = 0x55;
    h.set_current_map(0x20, false, true, b"start");
    assert_eq!(h.st().physics_world, 0x66);
    assert!(args_of(hop::VIEW).contains(&(0x55, 0)));
}

#[test]
fn user_config_reads_and_writes_show_commentary() {
    let (h, _g) = setup();
    h.user_config(false);
    assert!(h.show_commentary());
    h.set_show_raw(false);
    h.user_config(true);
    assert_eq!(*CONFIG_SAVED.lock().unwrap(), [(0, 0), (1, 0)]);
}
