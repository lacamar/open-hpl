use std::ffi::c_void;

use super::a4_state::Base;
use super::en1::{self, Pod};
use super::loader::{AeBody, AeCfg, SLOT_AMBIENT, SLOT_ATTACK, load_base};
use crate::math::{matrix_rotate, v3};
use crate::physics::char_conn::CharExt;
use crate::physics::character::CharState;
use crate::resources::vars::Vars;

pub const OP_STR: u32 = 0;
pub const OP_PRELOAD_SOUND: u32 = 1;
pub const OP_ERROR: u32 = 2;
pub const OP_CREATE_BODY: u32 = 3;
pub const OP_PLACE_BODY: u32 = 4;
pub const OP_ATTACK: u32 = 5;
pub const OP_ATTACK_SHAPE: u32 = 6;
pub const OP_PRELOAD_PS: u32 = 7;

const CHAR_STATE_OFFSET: usize = 8;
const CHAR_EXT_OFFSET: usize = 16;
const DAMAGE_TYPES: [&[u8]; 3] = [b"bloodsplat", b"claws", b"slash"];

const F0: [f32; 6] = [0.0; 6];
const I0: [i32; 4] = [0; 4];

#[repr(C)]
pub struct LoadIo {
    pub p: [usize; 4],
    pub f: [f32; 6],
    pub i: [i32; 4],
    pub s: usize,
    pub n: usize,
}

type Call<'a> = dyn FnMut(u32, &mut LoadIo) + 'a;
type Strs = [Vec<u8>; 18];

fn call(h: &mut Call<'_>, op: u32, p0: usize, f: [f32; 6], i: [i32; 4], s: &[u8]) -> usize {
    let (s, n) = (s.as_ptr() as usize, s.len());
    let mut io = LoadIo {
        p: [p0, 0, 0, 0],
        f,
        i,
        s,
        n,
    };
    h(op, &mut io);
    io.p[0]
}

unsafe extern "C" fn collect(strs: *mut c_void, slot: i32, p: *const u8, n: usize) {
    let strs = unsafe { &mut *strs.cast::<Strs>() };
    if let Some(s) = strs.get_mut(slot as usize) {
        *s = unsafe { std::slice::from_raw_parts(p, n) }.to_vec();
    }
}

fn damage_type(h: &mut Call<'_>, s: &[u8]) -> i32 {
    let low = s.to_ascii_lowercase();
    if let Some(k) = DAMAGE_TYPES.iter().position(|n| *n == low) {
        return k as i32;
    }
    let msg = [b"Damage type '", s, b"' does not exist!\n"].concat();
    call(h, OP_ERROR, 0, F0, I0, &msg);
    0
}

fn setup_body(s: &mut CharState, e: &mut CharExt, b: &AeBody, entity: usize, enemy: usize) {
    s.mass = b.mass;
    s.accurate_climbing = b.accurate_climbing;
    s.max_no_slide_slope_cos = b.max_no_slide_slope.cos();
    e.max_push_mass = b.max_push_mass;
    e.push_force = b.push_force;
    e.char_max_push_mass = b.char_max_push_mass;
    e.char_push_force = b.char_push_force;
    s.max_step_height = b.max_step_size;
    s.max_step_height_in_air = b.max_step_size;
    s.step_climb_speed = b.step_climb_speed;
    let ([rx, ry, rz], [tx, ty, tz]) = (b.offset_rot, b.offset_trans);
    let mut m = matrix_rotate(v3(rx, ry, rz), 0);
    let [r0, r1, r2, _] = &mut m.m;
    (r0[3], r1[3], r2[3]) = (tx - 0.0, ty - s.size.y / 2.0, tz - 0.0);
    e.entity_offset = m;
    e.entity = entity;
    e.entity_smooth_y_pos = true;
    e.entity_smooth_y_pos_num = 20;
    e.user_data = enemy;
}

pub(super) unsafe fn after_load(h: &mut Call<'_>, vars: &Vars, hard_mode: bool, objs: [usize; 5]) {
    let [enemy, cfg, a4, entity, en] = objs;
    let (cfg, a4) = unsafe { (&mut *(cfg as *mut AeCfg), &mut *(a4 as *mut Base)) };
    let en = unsafe { &mut *(en as *mut Pod) };
    let mut strs = Strs::default();
    unsafe { load_base(vars, hard_mode, cfg, collect, (&raw mut strs).cast()) };
    for (slot, s) in strs.iter().enumerate().take(SLOT_ATTACK as usize + 3) {
        if slot != SLOT_ATTACK as usize + 1 {
            call(h, OP_STR, 0, F0, [slot as i32, 0, 0, 0], s);
        }
    }
    a4.toughness = cfg.toughness;
    a4.move_speed_anim_mul = cfg.move_speed_anim_mul;
    a4.ambient_min
        .iter_mut()
        .zip(cfg.ambient_min)
        .skip(1)
        .for_each(|(d, s)| *d = s);
    a4.ambient_max
        .iter_mut()
        .zip(cfg.ambient_max)
        .skip(1)
        .for_each(|(d, s)| *d = s);

    let [x, y, z] = cfg.body.size;
    let body = call(h, OP_CREATE_BODY, 0, [x, y, z, 0.0, 0.0, 0.0], I0, &[]);
    unsafe {
        let s = &mut **((body + CHAR_STATE_OFFSET) as *const *mut CharState);
        let e = &mut **((body + CHAR_EXT_OFFSET) as *const *mut CharExt);
        setup_body(s, e, &cfg.body, entity, enemy);
    }
    call(h, OP_PLACE_BODY, body, F0, I0, &[]);

    let [.., normal_sound, normal_kind, door_sound, door_kind] = &strs;
    let attacks = [
        (0, &cfg.normal, normal_sound, normal_kind),
        (1, &cfg.break_door, door_sound, door_kind),
    ];
    for (which, a, sound, kind) in attacks {
        let i = [which, a.strength, damage_type(h, kind), 0];
        let f = [a.min_damage, a.max_damage, a.force, a.max_impulse, 0.0, 0.0];
        call(h, OP_ATTACK, 0, f, i, &[]);
        call(h, OP_PRELOAD_SOUND, 0, F0, I0, sound);
    }
    let ([ox, oy, oz], [sx, sy, sz]) = (cfg.normal.offset, cfg.normal.size);
    call(h, OP_ATTACK_SHAPE, 0, [ox, oy, oz, sx, sy, sz], I0, &[]);

    let ambient = strs.iter().skip(SLOT_AMBIENT as usize).take(3);
    ambient.for_each(|s| _ = call(h, OP_PRELOAD_SOUND, 0, F0, I0, s));

    unsafe { en1::load(en, a4.kind, vars, cfg) };
    let (sounds, systems) = en.preloads(a4.kind);
    for (op, names) in [(OP_PRELOAD_SOUND, sounds), (OP_PRELOAD_PS, systems)] {
        names
            .into_iter()
            .for_each(|s| _ = call(h, op, 0, F0, I0, s));
    }
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ae_after_load(
    host: unsafe extern "C" fn(*mut c_void, u32, *mut LoadIo),
    ctx: *mut c_void,
    vars: *const Vars,
    hard_mode: bool,
    objs: *const [usize; 5],
) {
    let mut call = |op, io: &mut LoadIo| unsafe { host(ctx, op, io) };
    unsafe { after_load(&mut call, &*vars, hard_mode, *objs) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_body_attacks_and_sounds() {
        let mut v = Vars::default();
        let set = "Toughness=3;Body_Mass=40;Body_MaxStepSize=0.5;Body_MaxNoSlideSlopeAngle=60;\
            Body_OffsetTrans=1 2 3;NormalDamageType=Claws;BreakDoorDamageType=fire;\
            NormalAttackStrength=4;NormalAttackHitSound=hit.snt;AmbientSound_Alert=alert.snt;\
            AmbientMinTime_Hunt=5;SplashSound_Run=run.snt;SplashPS_Walk=walk.ps";
        for (k, x) in set.split(';').filter_map(|kv| kv.split_once('=')) {
            v.set(k.as_bytes(), x.as_bytes());
        }
        let mut cfg = AeCfg::default();
        let mut a4: Base = unsafe { std::mem::zeroed() };
        let mut s: CharState = unsafe { std::mem::zeroed() };
        let mut e: CharExt = unsafe { std::mem::zeroed() };
        s.size.y = 2.0;
        let body = [0, &raw mut s as usize, &raw mut e as usize];
        let mut ops: Vec<(u32, [i32; 4], Vec<u8>)> = Vec::new();
        let mut host = |op, io: &mut LoadIo| {
            let s = unsafe { std::slice::from_raw_parts(io.s as *const u8, io.n) };
            ops.push((op, io.i, s.to_vec()));
            if op == OP_CREATE_BODY {
                io.p[0] = body.as_ptr() as usize;
            }
        };
        let null = std::ptr::null_mut();
        let mut c = unsafe { std::mem::zeroed() };
        a4.kind = en1::KIND_LURKER;
        let en = unsafe { en1::new(a4.kind, &raw mut c, null, null.cast(), null) };
        let (cfg_at, a4_at) = (&raw mut cfg as usize, &raw mut a4 as usize);
        let objs = [7, cfg_at, a4_at, 9, en as usize];
        unsafe {
            after_load(&mut host, &v, false, objs);
            en1::free(en);
        }

        assert_eq!(ops.iter().filter(|o| o.0 == OP_STR).count(), 16);
        assert_eq!((a4.toughness, a4.ambient_min[3]), (3, 5.0));
        assert_eq!((s.mass, s.max_step_height_in_air), (40.0, 0.5));
        assert!((s.max_no_slide_slope_cos - 0.5).abs() < 1e-6);
        let t = e.entity_offset.m;
        assert_eq!((t[0][3], t[1][3], t[2][3]), (1.0, 1.0, 3.0));
        assert_eq!((e.entity, e.user_data), (9, 7));
        let of = |op| ops.iter().filter(move |o| o.0 == op);
        let attacks: Vec<_> = of(OP_ATTACK).map(|o| o.1).collect();
        assert_eq!(attacks, [[0, 4, 1, 0], [1, 0, 0, 0]]);
        let errors: Vec<_> = of(OP_ERROR).map(|o| o.2.clone()).collect();
        assert_eq!(errors, [b"Damage type 'fire' does not exist!\n"]);
        let sounds: Vec<_> = of(OP_PRELOAD_SOUND).map(|o| o.2.clone()).collect();
        let want: [&[u8]; 9] = [
            b"hit.snt",
            b"",
            b"",
            b"alert.snt",
            b"",
            b"",
            b"run.snt",
            b"",
            b"",
        ];
        assert_eq!(sounds, want);
        let systems: Vec<_> = of(OP_PRELOAD_PS).map(|o| o.2.clone()).collect();
        assert_eq!(systems, [&b"walk.ps"[..], b"", b"", b""]);
    }
}
