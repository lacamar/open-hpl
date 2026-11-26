//! Data of the Grunt and WaterLurker shell `cLuxEnemyRs`: loader variables, the pointers the
//! Rust handlers read, and the save data state fix-up. The shell keeps a pointer to a [`Pod`].

use super::ctx::{Ctx, Env, P};
use super::ffi::{CHost, OhplGa3Host};
use super::loader::{AeCfg, AePig, ohpl_ae_load_pig};
use super::manpig::PigCtx;
use super::tesla::Tesla;
use super::waterlurker::WlCtx;
use crate::ffi::slice;
use crate::resources::vars::Vars;
use std::ptr::null_mut;

const KIND_LURKER: i32 = 1;
const KIND_PIG: i32 = 2;

const STATE_PIG_START: i32 = 17;
const STATE_LAST: i32 = 21;
const SPLASH: [&str; 4] = ["Walk", "Run", "Eat", "Attack"];

#[derive(Default)]
struct PigVars {
    last_short_miss: bool,
    force_charge: bool,
    flee_invisible_count: f32,
    threaten_on_alert: bool,
    flee_from_player: bool,
    auto_disable_after_flee: bool,
    idle_behavior: i32,
    patrol_move_speed: i32,
    allow_zero_wait: bool,
    damage_mul: f32,
    run_speed_mul: f32,
    play_activate_sound: bool,
    hunt_pause_time_mul: f32,
    tesla_notice: f32,
    check_flash_light: f32,
    lantern_sensitivity: f32,
}

#[repr(C)]
pub struct PigSave {
    threaten_on_alert: bool,
    flee_from_player: bool,
    auto_disable_after_flee: bool,
    allow_zero_wait: bool,
    tesla_terror: bool,
    tesla_fade_disabled: bool,
    tesla_sound_disabled: bool,
    tesla_easy_escape_disabled: bool,
    lantern_sensitivity: f32,
    idle_behavior: i32,
    patrol_move_speed: i32,
    run_speed_mul: f32,
    damage_mul: f32,
    hunt_pause_time_mul: f32,
    current_move_type: i32,
}

#[repr(C)]
pub struct PigInstance {
    threaten_on_alert: bool,
    flee_from_player: bool,
    auto_disable_after_flee: bool,
    allow_zero_wait: bool,
    play_activate_sound: bool,
    damage_mul: f32,
    run_speed_mul: f32,
    lantern_sensitivity: f32,
    hunt_pause_time_mul: f32,
    idle_behavior: *const u8,
    idle_behavior_len: usize,
    patrol_move_speed: *const u8,
    patrol_move_speed_len: usize,
}

pub struct Pod {
    pv: PigVars,
    pig_ctx: PigCtx,
    tesla: Tesla,
    move_type: i32,
    extra: [Vec<u8>; 2],
    wait_time: f32,
    alert_run_towards_count: f32,
    pig: AePig,
    wl: WlCtx,
    height: f32,
    eat_damage: f32,
    after_attack: f32,
    /// Slots 0-2 (Grunt): notice, give up, enabled sound.
    grunt: [Vec<u8>; 3],
    /// Slots 3-6 (WaterLurker): splash particle systems.
    ps: [Vec<u8>; 4],
    /// Slots 7-10 (WaterLurker): splash sounds.
    snd: [Vec<u8>; 4],
}

/// # Safety
/// `ctx` is the live `OhplGa3Ctx` of the enemy; `sanity` points at its sanity flag.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_new(
    kind: i32,
    ctx: *mut Ctx,
    sanity: P<bool>,
    in_lantern: P<f32>,
    disable_triggers: P<bool>,
) -> *mut Pod {
    let wl = kind == KIND_LURKER;
    let mut p = Box::new(Pod {
        pv: PigVars {
            damage_mul: 1.0,
            run_speed_mul: 1.0,
            ..Default::default()
        },
        pig_ctx: PigCtx {
            last_short_miss: null_mut(),
            force_charge: null_mut(),
            flee_invisible_count: null_mut(),
            threaten_on_alert: null_mut(),
            flee_from_player: null_mut(),
            auto_disable_after_flee: null_mut(),
            idle_behavior: null_mut(),
            patrol_move_speed: null_mut(),
            allow_zero_wait: null_mut(),
            damage_mul: null_mut(),
            run_speed_mul: null_mut(),
            play_activate_sound: null_mut(),
            hunt_pause_time_mul: null_mut(),
            is_tesla: null_mut(),
            tesla_notice: null_mut(),
            in_lantern_count: in_lantern,
            check_flash_light: null_mut(),
            lantern_sensitivity: null_mut(),
            disable_triggers,
        },
        tesla: Tesla::default(),
        move_type: 0,
        extra: Default::default(),
        wait_time: 0.0,
        alert_run_towards_count: 0.0,
        pig: AePig::default(),
        wl: WlCtx {
            player_detection_height: null_mut(),
            after_attack_pause: null_mut(),
            causes_sanity_decrease: sanity,
        },
        height: 0.0,
        eat_damage: 0.0,
        after_attack: 0.0,
        grunt: Default::default(),
        ps: Default::default(),
        snd: Default::default(),
    });
    // SAFETY: caller contract; the box is never moved, so the pointers stay valid until `ohpl_en1_free`.
    let c = unsafe { &mut *ctx };
    if wl {
        p.wl.player_detection_height = &mut p.height;
        p.wl.after_attack_pause = &mut p.after_attack;
        return Box::into_raw(p);
    }
    if kind == KIND_PIG {
        let q = &mut p.pig_ctx;
        let v = &mut p.pv;
        q.last_short_miss = &mut v.last_short_miss;
        q.force_charge = &mut v.force_charge;
        q.flee_invisible_count = &mut v.flee_invisible_count;
        q.threaten_on_alert = &mut v.threaten_on_alert;
        q.flee_from_player = &mut v.flee_from_player;
        q.auto_disable_after_flee = &mut v.auto_disable_after_flee;
        q.idle_behavior = &mut v.idle_behavior;
        q.patrol_move_speed = &mut v.patrol_move_speed;
        q.allow_zero_wait = &mut v.allow_zero_wait;
        q.damage_mul = &mut v.damage_mul;
        q.run_speed_mul = &mut v.run_speed_mul;
        q.play_activate_sound = &mut v.play_activate_sound;
        q.hunt_pause_time_mul = &mut v.hunt_pause_time_mul;
        q.is_tesla = &mut p.pig.is_tesla;
        q.tesla_notice = &mut v.tesla_notice;
        q.check_flash_light = &mut v.check_flash_light;
        q.lantern_sensitivity = &mut v.lantern_sensitivity;
        c.wait_time = &mut p.wait_time;
        c.alert_run_towards_count = &mut p.alert_run_towards_count;
        c.groggy_damage_count = &mut p.pig.groggy_damage_count;
        c.alert_to_hunt_distance = &mut p.pig.alert_to_hunt_distance;
        c.alert_to_instant_hunt_distance = &mut p.pig.alert_to_instant_hunt_distance;
        c.hunt_pause_min_time = &mut p.pig.hunt_pause_min_time;
        c.hunt_pause_max_time = &mut p.pig.hunt_pause_max_time;
        c.increase_alert_speed_distance = &mut p.pig.increase_alert_speed_distance;
        c.increased_alert_speed_mul = &mut p.pig.increased_alert_speed_mul;
        c.alert_run_towards_to_hunt_limit = &mut p.pig.alert_run_towards_to_hunt_limit;
        c.alert_run_towards_check_distance = &mut p.pig.alert_run_towards_check_distance;
    } else {
        c.wait_time = &mut p.wait_time;
        c.alert_run_towards_count = &mut p.alert_run_towards_count;
        c.groggy_damage_count = &mut p.pig.groggy_damage_count;
        c.alert_to_hunt_distance = &mut p.pig.alert_to_hunt_distance;
        c.alert_to_instant_hunt_distance = &mut p.pig.alert_to_instant_hunt_distance;
        c.hunt_pause_min_time = &mut p.pig.hunt_pause_min_time;
        c.hunt_pause_max_time = &mut p.pig.hunt_pause_max_time;
        c.increase_alert_speed_distance = &mut p.pig.increase_alert_speed_distance;
        c.increased_alert_speed_mul = &mut p.pig.increased_alert_speed_mul;
        c.alert_run_towards_to_hunt_limit = &mut p.pig.alert_run_towards_to_hunt_limit;
        c.alert_run_towards_check_distance = &mut p.pig.alert_run_towards_check_distance;
        c.idle_extra_time_min = &mut p.pig.idle_extra_time_min;
        c.idle_extra_time_max = &mut p.pig.idle_extra_time_max;
        c.idle_extra_num = &mut p.pig.idle_extra_num;
    }
    Box::into_raw(p)
}

/// # Safety
/// `p` came from `ohpl_en1_new` and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_free(p: *mut Pod) {
    if !p.is_null() {
        // SAFETY: caller contract.
        drop(unsafe { Box::from_raw(p) });
    }
}

/// `LoadVariables` of the Grunt or the WaterLurker.
///
/// # Safety
/// `p`, `v` and `cfg` are live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_load(p: *mut Pod, kind: i32, v: *const Vars, cfg: *mut AeCfg) {
    // SAFETY: caller contract.
    let (p, v) = unsafe { (&mut *p, &*v) };
    let s = |n: &str| v.get(n.as_bytes()).unwrap_or_default().to_vec();
    if kind != KIND_LURKER {
        for (d, n) in p
            .grunt
            .iter_mut()
            .zip(["NoticeSound", "GiveUpNoticeSound", "EnabledSound"])
        {
            *d = s(n);
        }
        // SAFETY: `cfg` live, `p.pig` is a field of the live pod.
        let pig = kind == KIND_PIG;
        if pig {
            for (d, n) in p.extra.iter_mut().zip(["ChaseSound", "TeslaSoundLoop"]) {
                *d = s(n);
            }
        }
        unsafe { ohpl_ae_load_pig(v, pig, cfg, &mut p.pig) };
        return;
    }
    p.height = v.get_float(b"PlayerDetectionHeight", 0.6);
    p.eat_damage = v.get_float(b"EatDamage", 0.0);
    p.after_attack = v.get_float(b"AfterAttackPauseTime", 0.0);
    for ((n, ps), snd) in SPLASH.iter().zip(&mut p.ps).zip(&mut p.snd) {
        *ps = s(&format!("SplashPS_{n}"));
        *snd = s(&format!("SplashSound_{n}"));
    }
}

/// The string in a slot (grunt, then splash particle systems, then splash sounds); the bytes stay valid until the next load.
///
/// # Safety
/// `p` live, `len` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_str(p: *const Pod, slot: usize, len: *mut usize) -> *const u8 {
    // SAFETY: caller contract.
    let (p, len) = unsafe { (&*p, &mut *len) };
    let s = p
        .grunt
        .iter()
        .chain(&p.ps)
        .chain(&p.snd)
        .chain(&p.extra)
        .nth(slot)
        .map_or(&[][..], Vec::as_slice);
    *len = s.len();
    s.as_ptr()
}

/// # Safety
/// `p` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_wl_ctx(p: *const Pod) -> *const WlCtx {
    // SAFETY: caller contract.
    unsafe { &(*p).wl }
}

/// # Safety
/// `p` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_height(p: *const Pod) -> f32 {
    // SAFETY: caller contract.
    unsafe { (*p).height }
}

/// # Safety
/// `p` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_set_height(p: *mut Pod, h: f32) {
    // SAFETY: caller contract.
    unsafe { (*p).height = h }
}

/// # Safety
/// `p` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_eat_damage(p: *const Pod) -> f32 {
    // SAFETY: caller contract.
    unsafe { (*p).eat_damage }
}

/// `InRangeOfFood`: the food is within the detection height of the feet.
///
/// # Safety
/// `p` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_in_range_of_food(p: *const Pod, y_dist: f32) -> bool {
    // SAFETY: caller contract.
    y_dist.abs() <= unsafe { (*p).height }
}

/// Saves of the other pig types hold states of the pig range; these enemies cannot be in it.
///
/// # Safety
/// The three pointers are live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_fix_states(cur: *mut i32, next: *mut i32, prev: *mut i32) {
    for s in [cur, next, prev] {
        // SAFETY: caller contract.
        let s = unsafe { &mut *s };
        if *s >= STATE_PIG_START {
            *s = STATE_LAST;
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_pig_ctx(p: *const Pod) -> *const PigCtx {
    unsafe { &(*p).pig_ctx }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_pig_instance(p: *mut Pod, i: *const PigInstance) -> i32 {
    let (p, i) = unsafe { (&mut *p, &*i) };
    let v = &mut p.pv;
    v.threaten_on_alert = i.threaten_on_alert;
    v.flee_from_player = i.flee_from_player;
    v.auto_disable_after_flee = i.auto_disable_after_flee;
    v.allow_zero_wait = i.allow_zero_wait;
    v.damage_mul = i.damage_mul;
    v.run_speed_mul = i.run_speed_mul;
    v.play_activate_sound = i.play_activate_sound;
    v.lantern_sensitivity = i.lantern_sensitivity;
    v.hunt_pause_time_mul = i.hunt_pause_time_mul;
    let (idle, speed) = unsafe {
        (
            slice(i.idle_behavior, i.idle_behavior_len),
            slice(i.patrol_move_speed, i.patrol_move_speed_len),
        )
    };
    let mut bad = 0;
    v.idle_behavior = match idle {
        b"None" => 0,
        b"Stalk" => 1,
        b"Track" => 2,
        _ => {
            bad |= 1;
            0
        }
    };
    v.patrol_move_speed = match speed {
        b"Run" => 1,
        b"Walk" => 0,
        _ => {
            bad |= 2;
            0
        }
    };
    bad
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_pig_save(p: *const Pod, out: *mut PigSave) {
    let (p, o) = unsafe { (&*p, &mut *out) };
    let (v, t) = (&p.pv, &p.tesla);
    *o = PigSave {
        threaten_on_alert: v.threaten_on_alert,
        flee_from_player: v.flee_from_player,
        auto_disable_after_flee: v.auto_disable_after_flee,
        allow_zero_wait: v.allow_zero_wait,
        tesla_terror: t.terror,
        tesla_fade_disabled: t.fade_disabled,
        tesla_sound_disabled: t.sound_disabled,
        tesla_easy_escape_disabled: t.easy_escape_disabled,
        lantern_sensitivity: v.lantern_sensitivity,
        idle_behavior: v.idle_behavior,
        patrol_move_speed: v.patrol_move_speed,
        run_speed_mul: v.run_speed_mul,
        damage_mul: v.damage_mul,
        hunt_pause_time_mul: v.hunt_pause_time_mul,
        current_move_type: p.move_type,
    };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_pig_load(p: *mut Pod, i: *const PigSave) {
    let (p, i) = unsafe { (&mut *p, &*i) };
    let v = &mut p.pv;
    v.threaten_on_alert = i.threaten_on_alert;
    v.flee_from_player = i.flee_from_player;
    v.auto_disable_after_flee = i.auto_disable_after_flee;
    v.allow_zero_wait = i.allow_zero_wait;
    v.lantern_sensitivity = i.lantern_sensitivity;
    v.idle_behavior = i.idle_behavior;
    v.patrol_move_speed = i.patrol_move_speed;
    v.run_speed_mul = i.run_speed_mul;
    v.damage_mul = i.damage_mul;
    v.hunt_pause_time_mul = i.hunt_pause_time_mul;
    p.tesla.terror = i.tesla_terror;
    p.tesla.fade_disabled = i.tesla_fade_disabled;
    p.tesla.sound_disabled = i.tesla_sound_disabled;
    p.tesla.easy_escape_disabled = i.tesla_easy_escape_disabled;
    p.move_type = i.current_move_type;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_move_type(p: *const Pod) -> i32 {
    unsafe { (*p).move_type }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_set_move_type(p: *mut Pod, t: i32) {
    unsafe { (*p).move_type = t }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_is_tesla(p: *const Pod) -> bool {
    unsafe { (*p).pig.is_tesla }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_tesla_light_colors(p: *mut Pod, h: *const OhplGa3Host) {
    let mut h = unsafe { CHost(&*h) };
    unsafe { (*p).tesla.after_world_load(&mut h) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_tesla_update(
    p: *mut Pod,
    c: *const Ctx,
    h: *const OhplGa3Host,
    dt: f32,
) {
    unsafe {
        if !(*p).pig.is_tesla {
            return;
        }
        let mut h = CHost(&*h);
        let mut e = Env::new(&*c, &mut h);
        let (n, w) = (&raw mut (*p).pv.tesla_notice, &raw mut (*p).wait_time);
        (*p).tesla.update(&mut e, n, w, dt);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_tesla_set_active(p: *mut Pod, h: *const OhplGa3Host, on: bool) {
    unsafe {
        if (*p).pig.is_tesla {
            let mut h = CHost(&*h);
            (*p).tesla
                .set_active(&mut h, on, &raw mut (*p).pv.tesla_notice);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_tesla_hide(p: *const Pod, h: *const OhplGa3Host) {
    unsafe {
        if (*p).pig.is_tesla {
            super::tesla::hide(&mut CHost(&*h));
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_tesla_reset(p: *mut Pod, h: *const OhplGa3Host) {
    unsafe {
        if (*p).pig.is_tesla {
            (*p).tesla.reset_effects(&mut CHost(&*h));
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_tesla_force_sighting(p: *mut Pod, h: *const OhplGa3Host) {
    unsafe {
        if (*p).pig.is_tesla {
            (*p).tesla.force_sighting(&mut CHost(&*h));
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_tesla_set(
    p: *mut Pod,
    h: *const OhplGa3Host,
    which: i32,
    on: bool,
) {
    unsafe {
        let t = &mut (*p).tesla;
        match which {
            0 => t.fade_disabled = on,
            1 => {
                t.sound_disabled = on;
                if on {
                    Tesla::fade_out_sound(&mut CHost(&*h));
                }
            }
            _ => t.easy_escape_disabled = on,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::MaybeUninit;

    fn ctx() -> Ctx {
        // SAFETY: `Ctx` holds raw pointers only; all zero is a valid value.
        unsafe { MaybeUninit::<Ctx>::zeroed().assume_init() }
    }

    #[test]
    fn grunt_ctx_points_into_pod_and_loads() {
        let mut v = Vars::default();
        v.set(b"NoticeSound", b"n.snt");
        v.set(b"GroggyDamageCount", b"2.5");
        let (mut c, mut cfg, mut sanity) = (ctx(), AeCfg::default(), true);
        // SAFETY: live locals, pod freed once.
        unsafe {
            let p = ohpl_en1_new(0, &mut c, &mut sanity, null_mut(), null_mut());
            ohpl_en1_load(p, 0, &v, &mut cfg);
            assert_eq!(*c.groggy_damage_count, 2.5);
            assert_eq!(*c.idle_extra_num, 3);
            let mut n = 0;
            let s = ohpl_en1_str(p, 0, &mut n);
            assert_eq!(std::slice::from_raw_parts(s, n), b"n.snt");
            ohpl_en1_free(p);
        }
    }

    #[test]
    fn lurker_loads_and_checks_food_range() {
        let mut v = Vars::default();
        v.set(b"SplashSound_Eat", b"eat.snt");
        let (mut c, mut cfg, mut sanity) = (ctx(), AeCfg::default(), true);
        // SAFETY: live locals, pod freed once.
        unsafe {
            let p = ohpl_en1_new(1, &mut c, &mut sanity, null_mut(), null_mut());
            ohpl_en1_load(p, 1, &v, &mut cfg);
            assert_eq!(ohpl_en1_height(p), 0.6);
            assert!(ohpl_en1_in_range_of_food(p, -0.6));
            assert!(!ohpl_en1_in_range_of_food(p, 0.61));
            let w = &*ohpl_en1_wl_ctx(p);
            ohpl_en1_set_height(p, 1.5);
            assert_eq!(*w.player_detection_height, 1.5);
            let mut n = 0;
            let s = ohpl_en1_str(p, 9, &mut n);
            assert_eq!(std::slice::from_raw_parts(s, n), b"eat.snt");
            ohpl_en1_free(p);
        }
    }

    #[test]
    fn pig_states_are_reset() {
        let (mut a, mut b, mut c) = (3, 17, 20);
        // SAFETY: live locals.
        unsafe { ohpl_en1_fix_states(&mut a, &mut b, &mut c) };
        assert_eq!((a, b, c), (3, STATE_LAST, STATE_LAST));
    }
}
