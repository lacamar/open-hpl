//! Data of the Grunt and WaterLurker shell `cLuxEnemyRs`: loader variables, the pointers the
//! Rust handlers read, and the save data state fix-up. The shell keeps a pointer to a [`Pod`].

use super::a4_state::{Ga3Via, H, Table};
use super::ctx::{Ctx, Env, P};
use super::engine::Door;
use super::host::Host;
use super::loader::{AeCfg, AePig, ohpl_ae_load_pig};
use super::manpig::PigCtx;
use super::tesla::Tesla;
use super::waterlurker::WlCtx;
use crate::resources::vars::Vars;
use std::ffi::c_void;
use std::ptr::null_mut;

pub(super) const KIND_LURKER: i32 = 1;
pub(super) const KIND_PIG: i32 = 2;

const STATE_PIG_START: i32 = 17;
const STATE_LAST: i32 = 21;
const SPLASH: [&str; 4] = ["Walk", "Run", "Eat", "Attack"];

#[derive(Default)]
pub(super) struct PigVars {
    last_short_miss: bool,
    force_charge: bool,
    flee_invisible_count: f32,
    threaten_on_alert: bool,
    flee_from_player: bool,
    auto_disable_after_flee: bool,
    idle_behavior: i32,
    patrol_move_speed: i32,
    allow_zero_wait: bool,
    pub(super) damage_mul: f32,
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

pub struct Pod {
    pub(super) pv: PigVars,
    pub(super) pig_ctx: PigCtx,
    tesla: Tesla,
    pub(super) move_type: i32,
    pub(super) extra: [Vec<u8>; 2],
    wait_time: f32,
    alert_run_towards_count: f32,
    pig: AePig,
    pub(super) wl: WlCtx,
    pub(super) height: f32,
    pub(super) eat_damage: f32,
    after_attack: f32,
    pub(super) grunt: [Vec<u8>; 3],
    pub(super) ps: [Vec<u8>; 4],
    pub(super) snd: [Vec<u8>; 4],
    pub(super) hunt: (*mut c_void, i32),
    pub(super) doors: Vec<Door>,
}

pub(super) unsafe fn new(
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
        hunt: (null_mut(), -1),
        doors: Vec::new(),
    });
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

pub(super) unsafe fn free(p: *mut Pod) {
    if !p.is_null() {
        // SAFETY: caller contract.
        drop(unsafe { Box::from_raw(p) });
    }
}

pub(super) unsafe fn load(p: &mut Pod, kind: i32, v: &Vars, cfg: *mut AeCfg) {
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

impl Pod {
    pub(super) fn preloads(&self, kind: i32) -> (Vec<&[u8]>, Vec<&[u8]>) {
        let [notice, _, enabled] = &self.grunt;
        let [chase, _] = &self.extra;
        let (sounds, systems): (Vec<_>, &[_]) = match kind {
            KIND_LURKER => (self.snd.iter().collect(), &self.ps),
            KIND_PIG => (vec![notice, enabled, chase], &[]),
            _ => (vec![notice, enabled], &[]),
        };
        (
            sounds.into_iter().map(Vec::as_slice).collect(),
            systems.iter().map(Vec::as_slice).collect(),
        )
    }

    pub(super) fn load_instance(&mut self, kind: i32, v: &Vars) -> Vec<Vec<u8>> {
        match kind {
            KIND_PIG => self.load_pig_instance(v),
            KIND_LURKER => {
                let height = v.get_float(b"PlayerDetectionHeight", 0.0);
                if height > 0.0 {
                    self.height = height;
                }
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    fn load_pig_instance(&mut self, v: &Vars) -> Vec<Vec<u8>> {
        let mut errors = Vec::new();
        let p = &mut self.pv;
        p.threaten_on_alert = v.get_bool(b"ThreatenOnAlert", false);
        p.flee_from_player = v.get_bool(b"FleeFromPlayer", false);
        p.auto_disable_after_flee = v.get_bool(b"AutoDisableAfterFlee", false);
        p.allow_zero_wait = v.get_bool(b"AllowZeroNodeWaitTimes", false);
        p.play_activate_sound = v.get_bool(b"PlayActivateSound", true);
        p.damage_mul = v.get_float(b"DamageMul", 1.0);
        p.run_speed_mul = v.get_float(b"RunSpeedMul", 1.0);
        p.lantern_sensitivity = v.get_float(b"LanternSensitivity", 1.0);
        p.hunt_pause_time_mul = v.get_float(b"HuntPauseTimeMul", 1.0);
        p.idle_behavior = match v.get(b"IdleBehavior").unwrap_or(b"None") {
            b"None" => 0,
            b"Stalk" => 1,
            b"Track" => 2,
            other => {
                errors.push(
                    [
                        b"eLuxIdleBehavior behavior '",
                        other,
                        b"' does not exist!\n",
                    ]
                    .concat(),
                );
                0
            }
        };
        p.patrol_move_speed = match v.get(b"PatrolMoveSpeed").unwrap_or(b"Walk") {
            b"Walk" => 0,
            b"Run" => 1,
            other => {
                let end = b"' does not exist, falling back to walk!\n";
                errors.push([b"eLuxEnemyMoveSpeed '", other, end].concat());
                0
            }
        };
        errors
    }

    pub(super) fn is_tesla(&self) -> bool {
        self.pig.is_tesla
    }

    pub(super) fn store_light_colors(&mut self, h: &mut dyn Host) {
        self.tesla.after_world_load(h);
    }

    pub(super) fn reset_tesla(&mut self, h: &mut dyn Host) {
        if self.is_tesla() {
            self.tesla.reset_effects(h);
        }
    }
}

pub(super) unsafe fn set_tesla_active(p: *mut Pod, h: &mut dyn Host, on: bool) {
    unsafe {
        if (*p).pig.is_tesla {
            (*p).tesla.set_active(h, on, &raw mut (*p).pv.tesla_notice);
        }
    }
}

pub(super) unsafe fn update_tesla(p: *mut Pod, e: &mut Env, dt: f32) {
    unsafe {
        if (*p).pig.is_tesla {
            let (n, w) = (&raw mut (*p).pv.tesla_notice, &raw mut (*p).wait_time);
            (*p).tesla.update(e, n, w, dt);
        }
    }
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
pub unsafe extern "C" fn ohpl_en1_tesla_force_sighting(p: *mut Pod, h: *const Table) {
    unsafe {
        if (*p).pig.is_tesla {
            (*p).tesla.force_sighting(&mut Ga3Via(&H(&*h)));
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_en1_tesla_set(p: *mut Pod, h: *const Table, which: i32, on: bool) {
    unsafe {
        let t = &mut (*p).tesla;
        match which {
            0 => t.fade_disabled = on,
            1 => {
                t.sound_disabled = on;
                if on {
                    Tesla::fade_out_sound(&mut Ga3Via(&H(&*h)));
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

    fn vars(pairs: &[(&str, &str)]) -> Vars {
        let mut v = Vars::default();
        for (name, value) in pairs {
            v.set(name.as_bytes(), value.as_bytes());
        }
        v
    }

    fn pod(kind: i32, c: &mut Ctx) -> &'static mut Pod {
        unsafe { &mut *new(kind, c, null_mut(), null_mut(), null_mut()) }
    }

    #[test]
    fn grunt_ctx_points_into_pod_and_loads() {
        let v = vars(&[
            ("NoticeSound", "n.snt"),
            ("GiveUpNoticeSound", "g.snt"),
            ("EnabledSound", "e.snt"),
            ("GroggyDamageCount", "2.5"),
        ]);
        let (mut c, mut cfg) = (ctx(), AeCfg::default());
        let p = pod(0, &mut c);
        unsafe { load(p, 0, &v, &mut cfg) };
        assert_eq!(
            unsafe { (*c.groggy_damage_count, *c.idle_extra_num) },
            (2.5, 3)
        );
        let sounds: [&[u8]; 2] = [b"n.snt", b"e.snt"];
        assert_eq!(p.preloads(0), (sounds.to_vec(), Vec::new()));
        unsafe { free(p) };
    }

    #[test]
    fn pig_also_preloads_its_chase_sound() {
        let v = vars(&[("ChaseSound", "c.snt"), ("TeslaSoundLoop", "loop.snt")]);
        let (mut c, mut cfg) = (ctx(), AeCfg::default());
        let p = pod(KIND_PIG, &mut c);
        unsafe { load(p, KIND_PIG, &v, &mut cfg) };
        let sounds: [&[u8]; 3] = [b"", b"", b"c.snt"];
        assert_eq!(p.preloads(KIND_PIG), (sounds.to_vec(), Vec::new()));
        unsafe { free(p) };
    }

    #[test]
    fn lurker_loads_preloads_splashes_and_checks_food_range() {
        let v = vars(&[
            ("SplashSound_Eat", "eat.snt"),
            ("SplashPS_Attack", "attack.ps"),
        ]);
        let (mut c, mut cfg) = (ctx(), AeCfg::default());
        let p = pod(KIND_LURKER, &mut c);
        unsafe { load(p, KIND_LURKER, &v, &mut cfg) };
        assert_eq!(p.height, 0.6);
        assert!(unsafe { ohpl_en1_in_range_of_food(p, -0.6) });
        assert!(!unsafe { ohpl_en1_in_range_of_food(p, 0.61) });
        let sounds: [&[u8]; 4] = [b"", b"", b"eat.snt", b""];
        let systems: [&[u8]; 4] = [b"", b"", b"", b"attack.ps"];
        assert_eq!(p.preloads(KIND_LURKER), (sounds.to_vec(), systems.to_vec()));
        unsafe { free(p) };
    }

    #[test]
    fn lurker_instance_height_only_replaces_a_positive_value() {
        let mut c = ctx();
        let p = pod(KIND_LURKER, &mut c);
        p.height = 0.6;
        for (value, expected) in [("0", 0.6), ("-1", 0.6), ("1.5", 1.5)] {
            p.load_instance(KIND_LURKER, &vars(&[("PlayerDetectionHeight", value)]));
            assert_eq!(unsafe { *p.wl.player_detection_height }, expected);
        }
        unsafe { free(p) };
    }

    #[test]
    fn pig_instance_reads_its_variables_and_reports_unknown_names() {
        let mut c = ctx();
        let p = pod(KIND_PIG, &mut c);
        let set = [
            ("ThreatenOnAlert", "true"),
            ("FleeFromPlayer", "true"),
            ("AutoDisableAfterFlee", "true"),
            ("AllowZeroNodeWaitTimes", "true"),
            ("PlayActivateSound", "false"),
            ("DamageMul", "2"),
            ("RunSpeedMul", "3"),
            ("LanternSensitivity", "4"),
            ("HuntPauseTimeMul", "5"),
            ("IdleBehavior", "Track"),
            ("PatrolMoveSpeed", "Run"),
        ];
        assert!(p.load_instance(KIND_PIG, &vars(&set)).is_empty());
        let v = &p.pv;
        let flags = [
            v.threaten_on_alert,
            v.flee_from_player,
            v.auto_disable_after_flee,
            v.allow_zero_wait,
        ];
        assert_eq!((flags, v.play_activate_sound), ([true; 4], false));
        let muls = [
            v.damage_mul,
            v.run_speed_mul,
            v.lantern_sensitivity,
            v.hunt_pause_time_mul,
        ];
        assert_eq!(muls, [2.0, 3.0, 4.0, 5.0]);
        assert_eq!((v.idle_behavior, v.patrol_move_speed), (2, 1));

        let wrong = [("IdleBehavior", "Sleep"), ("PatrolMoveSpeed", "Fly")];
        let errors = p.load_instance(KIND_PIG, &vars(&wrong));
        assert_eq!(
            errors,
            [
                &b"eLuxIdleBehavior behavior 'Sleep' does not exist!\n"[..],
                b"eLuxEnemyMoveSpeed 'Fly' does not exist, falling back to walk!\n",
            ]
        );
        assert_eq!((p.pv.idle_behavior, p.pv.patrol_move_speed), (0, 0));
        assert!(p.load_instance(KIND_PIG, &vars(&[])).is_empty());
        assert!(p.pv.play_activate_sound && !p.pv.threaten_on_alert);
        unsafe { free(p) };
    }

    #[test]
    fn pig_states_are_reset() {
        let (mut a, mut b, mut c) = (3, 17, 20);
        // SAFETY: live locals.
        unsafe { ohpl_en1_fix_states(&mut a, &mut b, &mut c) };
        assert_eq!((a, b, c), (3, STATE_LAST, STATE_LAST));
    }
}
