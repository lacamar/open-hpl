use super::a3_host::{Host, Io};
use super::move_normal::{
    self as mv, BobCfg, BobIn, BobState, FallCfg, JumpState, LedgeCfg, MoveMulIn, SpeedCfg,
    SpeedMuls,
};
use crate::engine_api::char::Char;
use crate::types::{Vector2f, Vector3f};
use std::ffi::{CStr, CString, c_char};

mod op {
    pub const CFG_STRING: u32 = 301;
    pub const CFG_VEC2: u32 = 302;
    pub const SOUND: u32 = 303;
    pub const FOOT: u32 = 304;
    pub const BROADCAST: u32 = 305;
    pub const STEP_MATERIAL: u32 = 306;
    pub const PLAYER_Q: u32 = 307;
    pub const HEAD_MOVE: u32 = 308;
    pub const HEAD_SET: u32 = 309;
    pub const CAM_ADD_PITCH: u32 = 310;
    pub const CHANGE_STATE: u32 = 311;
    pub const GIVE_DAMAGE: u32 = 312;
    pub const SET_ACTIVE_SIZE: u32 = 313;
    pub const FITS_FEET: u32 = 314;
    pub const SET_POSITION: u32 = 315;
    pub const WORLD_GRAVITY: u32 = 316;
}

mod q {
    pub const CROUCH_DISABLED: i32 = 0;
    pub const COLLAPSE_ACTIVE: i32 = 1;
    pub const PRESSED_MOVE: i32 = 2;
    pub const PRESSING_RUN: i32 = 3;
    pub const INTERACTION_MUL: i32 = 4;
    pub const SCRIPT_MOVE_MUL: i32 = 5;
    pub const EVENT_MOVE_MUL: i32 = 6;
    pub const HURT_MUL: i32 = 7;
    pub const COLLAPSE_MUL: i32 = 8;
    pub const IN_WATER: i32 = 9;
    pub const WATER_MUL: i32 = 10;
    pub const SCRIPT_RUN_MUL: i32 = 11;
    pub const EVENT_RUN_MUL: i32 = 12;
    pub const SCRIPT_JUMP_MUL: i32 = 13;
    pub const DEFAULT_MASS: i32 = 14;
    pub const NO_FALL_DAMAGE: i32 = 15;
    pub const DRAG_FOOTSTEPS: i32 = 16;
    pub const BODY_SIZE_Y: i32 = 17;
    pub const BODY_CROUCH_SIZE_Y: i32 = 18;
    pub const HARD_MODE: i32 = 19;
    pub const CAMERA_PITCH: i32 = 20;
    pub const LEDGE_HEAD_ADD: i32 = 21;
    pub const CURRENT_MOVE_STATE: i32 = 22;
}

const MOVE_NORMAL: i32 = 0;
const MOVE_CLIMB_LEDGE: i32 = 1;
const HEAD_MAIN: i32 = 0;
const HEAD_BOB: i32 = 1;
const HEAD_CLIMB_LEDGE: i32 = 2;
const DIR_FORWARD: usize = 0;
const DIR_RIGHT: usize = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Normal,
    ClimbLedge,
}

#[derive(Default)]
struct Base {
    max_forward: f32,
    max_backward: f32,
    max_sideway: f32,
    forward_acc: f32,
    sideway_acc: f32,
    forward_deacc: f32,
    sideway_deacc: f32,
    forward_opposite_mul: f32,
    sideway_opposite_mul: f32,
    forward_mul: f32,
    backward_mul: f32,
    sideway_mul: f32,
}

#[derive(Default)]
struct Normal {
    jump_sound: CString,
    crouch_sound: CString,
    stand_sound: CString,
    was_moving: bool,
    speed: SpeedCfg,
    min_hit_ground_bounce_speed: f32,
    running: bool,
    crouching: bool,
    jumping: bool,
    jump_start_force: f32,
    jump_crouch_start_force: f32,
    max_jump_count: f32,
    jump_count: f32,
    bob: BobState,
    bob_cfg: BobCfg,
    was_on_ground: bool,
    fall_bounce_size_mul: f32,
    fall_bounce_speed_mul: f32,
    fall: FallCfg,
    fall_sounds: [CString; 3],
}

#[derive(Default)]
struct Ledge {
    head_move_speed: f32,
    head_move_slowdown_dist: f32,
    cfg: LedgeCfg,
}

pub struct MoveState {
    kind: Kind,
    base: Base,
    normal: Normal,
    ledge: Ledge,
}

struct Cx<'a> {
    h: &'a Host,
    c: Option<Char>,
}

impl Cx<'_> {
    fn io(&self, op: u32, io: &mut Io) -> i32 {
        self.h.raw(op, io)
    }

    fn qb(&self, id: i32) -> bool {
        let mut io = Io::new();
        io.i[0] = id;
        self.io(op::PLAYER_Q, &mut io) != 0
    }

    fn qf(&self, id: i32) -> f32 {
        let mut io = Io::new();
        io.i[0] = id;
        self.io(op::PLAYER_Q, &mut io);
        io.f[0]
    }

    fn cfg(&self, section: &'static CStr, key: &'static CStr) -> f32 {
        self.h.cfg(section, key, 0.0)
    }

    fn cfg_string(
        &self,
        section: &'static CStr,
        key: &'static CStr,
        default: &'static CStr,
    ) -> CString {
        let mut io = Io::new();
        io.p[0] = section.as_ptr().cast_mut().cast();
        io.p[1] = key.as_ptr().cast_mut().cast();
        io.p[2] = default.as_ptr().cast_mut().cast();
        self.io(op::CFG_STRING, &mut io);
        copy_cstr(io.p[0])
    }

    fn cfg_vec2(&self, section: &'static CStr, key: &'static CStr) -> Vector2f {
        let mut io = Io::new();
        io.p[0] = section.as_ptr().cast_mut().cast();
        io.p[1] = key.as_ptr().cast_mut().cast();
        self.io(op::CFG_VEC2, &mut io);
        Vector2f {
            x: io.f[0],
            y: io.f[1],
        }
    }

    fn sound(&self, name: &CStr) {
        let mut io = Io::new();
        io.p[0] = name.as_ptr().cast_mut().cast();
        self.io(op::SOUND, &mut io);
    }

    fn head_move(&self, kind: i32, goal: Vector3f, speed: f32, slowdown: f32) {
        let mut io = Io::new();
        io.i[0] = kind;
        io.f[..5].copy_from_slice(&[goal.x, goal.y, goal.z, speed, slowdown]);
        self.io(op::HEAD_MOVE, &mut io);
    }

    fn vec3_op(&self, code: u32, kind: i32, v: Vector3f) -> i32 {
        let mut io = Io::new();
        io.i[0] = kind;
        io.f[..3].copy_from_slice(&[v.x, v.y, v.z]);
        self.io(code, &mut io)
    }

    fn scalar_op(&self, code: u32, i: i32, f: f32) {
        let mut io = Io::new();
        io.i[0] = i;
        io.f[0] = f;
        self.io(code, &mut io);
    }
}

fn copy_cstr(p: *mut std::ffi::c_void) -> CString {
    if p.is_null() {
        return CString::default();
    }
    unsafe { CStr::from_ptr(p.cast::<c_char>()) }.to_owned()
}

fn name(prefix: &str, a: &str, b: &[u8]) -> CString {
    let mut v = prefix.as_bytes().to_vec();
    v.extend_from_slice(a.as_bytes());
    v.extend_from_slice(b);
    CString::new(v).unwrap_or_default()
}

fn v3(x: f32, y: f32, z: f32) -> Vector3f {
    Vector3f { x, y, z }
}

impl MoveState {
    fn new(cx: &Cx, kind: Kind) -> MoveState {
        let mut m = MoveState {
            kind,
            base: Base::default(),
            normal: Normal::default(),
            ledge: Ledge::default(),
        };
        let s = c"Player_Movement_Default";
        m.base.forward_acc = cx.cfg(s, c"ForwardAcc");
        m.base.sideway_acc = cx.cfg(s, c"SidewayAcc");
        m.base.forward_deacc = cx.cfg(s, c"ForwardDeacc");
        m.base.sideway_deacc = cx.cfg(s, c"SidewayDeacc");
        m.base.forward_opposite_mul = cx.cfg(s, c"ForwardOppositeDirAccMul");
        m.base.sideway_opposite_mul = cx.cfg(s, c"SidewayOppositeDirAccMul");
        m.base.forward_mul = 1.0;
        m.base.backward_mul = 1.0;
        m.base.sideway_mul = 1.0;
        match kind {
            Kind::Normal => m.init_normal(cx),
            Kind::ClimbLedge => m.init_ledge(cx),
        }
        m
    }

    fn init_ledge(&mut self, cx: &Cx) {
        let s = c"Player_Movement_ClimbLedge";
        self.ledge.head_move_speed = cx.cfg(s, c"HeadMoveSpeed");
        self.ledge.head_move_slowdown_dist = cx.cfg(s, c"HeadMoveSlowdownDist");
        self.ledge.cfg.give_control_dist = cx.cfg(s, c"GivePlayerControlDist");
        self.ledge.cfg.pitch_factor = cx.cfg(s, c"MovePitchFactor");
        self.ledge.cfg.max_pitch_speed = cx.cfg(s, c"MaxMovePitchSpeed");
    }

    fn init_normal(&mut self, cx: &Cx) {
        let s = c"Player_Movement_Normal";
        let n = &mut self.normal;
        n.jump_sound = cx.cfg_string(s, c"JumpSound", c"player_jump");
        n.crouch_sound = cx.cfg_string(s, c"CrouchSound", c"player_crouch");
        n.stand_sound = cx.cfg_string(s, c"StandSound", c"player_stand");
        self.base.max_forward = cx.cfg(s, c"MaxForwardSpeed");
        self.base.max_backward = cx.cfg(s, c"MaxBackwardSpeed");
        self.base.max_sideway = cx.cfg(s, c"MaxSidwaySpeed");
        n.speed.run_fwd = cx.cfg(s, c"RunForwardMul");
        n.speed.run_back = cx.cfg(s, c"RunBackwardMul");
        n.speed.run_side = cx.cfg(s, c"RunSidewayMul");
        n.speed.crouch_fwd = cx.cfg(s, c"CrouchForwardMul");
        n.speed.crouch_back = cx.cfg(s, c"CrouchBackwardMul");
        n.speed.crouch_side = cx.cfg(s, c"CrouchSidewayMul");
        n.speed.air_fwd = cx.cfg(s, c"InAirForwardMul");
        n.speed.air_back = cx.cfg(s, c"InAirBackwardMul");
        n.speed.air_side = cx.cfg(s, c"InAirSidewayMul");
        n.max_jump_count = cx.cfg(s, c"MaxJumpCount");
        n.jump_count = n.max_jump_count;
        n.jump_start_force = cx.cfg(s, c"JumpStartForce");
        n.jump_crouch_start_force = cx.cfg(s, c"JumpCrouchStartForce");
        n.bob_cfg.crouch_max = cx.cfg_vec2(s, c"CrouchBobMax");
        n.bob_cfg.walk_max = cx.cfg_vec2(s, c"WalkBobMax");
        n.bob_cfg.run_max = cx.cfg_vec2(s, c"RunBobMax");
        n.bob_cfg.crouch_min_speed = cx.cfg(s, c"CrouchMinBobSpeed");
        n.bob_cfg.crouch_max_speed = cx.cfg(s, c"CrouchMaxBobSpeed");
        n.bob_cfg.walk_min_speed = cx.cfg(s, c"WalkMinBobSpeed");
        n.bob_cfg.walk_max_speed = cx.cfg(s, c"WalkMaxBobSpeed");
        n.bob_cfg.run_min_speed = cx.cfg(s, c"RunMinBobSpeed");
        n.bob_cfg.run_max_speed = cx.cfg(s, c"RunMaxBobSpeed");
        n.bob_cfg.bounce_size = cx.cfg(s, c"GroundBounceSize");
        n.bob_cfg.bounce_speed = cx.cfg(s, c"GroundBounceSpeed");
        n.min_hit_ground_bounce_speed = cx.cfg(s, c"MinHitGroundBounceSpeed");
        let l = c"Player_Movement_ClimbLedge";
        for key in [
            c"CheckUpdatesPerSecond",
            c"ClimbLedgeCheckDistForward",
            c"ClimbLedgeCheckDistFromTop",
            c"ClimbLedgeCheckDistTopToEnd",
            c"CheckMaxPushDist",
        ] {
            cx.cfg(l, key);
        }
        let g = c"Player_General";
        n.fall_bounce_size_mul = cx.cfg(g, c"FallDamageBounceSizeMul");
        n.fall_bounce_speed_mul = cx.cfg(g, c"FallDamageBounceSpeedMul");
        n.fall.speed_min = cx.cfg(g, c"FallDamageSpeed_Min");
        n.fall.damage_min = cx.cfg(g, c"FallDamage_Min");
        n.fall_sounds[0] = cx.cfg_string(g, c"FallDamageSound_Min", c"");
        n.fall.speed_med = cx.cfg(g, c"FallDamageSpeed_Med");
        n.fall.damage_med = cx.cfg(g, c"FallDamage_Med");
        n.fall_sounds[1] = cx.cfg_string(g, c"FallDamageSound_Med", c"");
        n.fall.speed_max = cx.cfg(g, c"FallSpeed_Max");
        n.fall.damage_max = cx.cfg(g, c"FallDamage_Max");
        n.fall_sounds[2] = cx.cfg_string(g, c"FallDamageSound_Max", c"");
    }
}

fn map_enter(m: &mut MoveState, cx: &Cx, callback: usize) {
    if m.kind != Kind::Normal {
        return;
    }
    let Some(c) = cx.c else { return };
    c.set_callback(callback);
    if cx.qf(q::CURRENT_MOVE_STATE) as i32 == MOVE_NORMAL && m.normal.crouching {
        cx.scalar_op(op::SET_ACTIVE_SIZE, 1, 0.0);
    }
}

fn enter(m: &mut MoveState, cx: &Cx, prev: i32) {
    match m.kind {
        Kind::Normal => {
            let n = &mut m.normal;
            n.running = false;
            n.was_moving = false;
            n.was_on_ground = false;
            n.bob.ground_bounce_active = 0;
            n.bob.ground_bounce = 0.0;
            n.bob.bounce_size_mul = 1.0;
            n.bob.bounce_speed_mul = 1.0;
            n.bob.head_bob = Vector3f::default();
            n.bob.prev_count = 0.0;
            n.bob.count = 0.0;
            n.bob.bobbing = 0;
            n.bob.max_goal = n.bob_cfg.walk_max;
            n.bob.cur_max = n.bob.max_goal;
            if prev != MOVE_NORMAL {
                n.crouching = false;
            }
            n.bob.default_fwd_mul = 1.0;
        }
        Kind::ClimbLedge => {
            if let Some(c) = cx.c {
                c.set_force_velocity(Vector3f::default());
            }
            cx.head_move(
                HEAD_CLIMB_LEDGE,
                Vector3f::default(),
                m.ledge.head_move_speed,
                m.ledge.head_move_slowdown_dist,
            );
            cx.sound(c"player_climb");
        }
    }
}

fn leave(m: &mut MoveState, cx: &Cx) {
    if m.kind == Kind::Normal {
        cx.head_move(HEAD_BOB, Vector3f::default(), 0.5, 0.01);
    }
}

fn move_speed_mul(cx: &Cx) -> f32 {
    let interaction = cx.qf(q::INTERACTION_MUL);
    let script = cx.qf(q::SCRIPT_MOVE_MUL);
    let event = cx.qf(q::EVENT_MOVE_MUL);
    let hurt = cx.qf(q::HURT_MUL);
    let collapse = cx.qf(q::COLLAPSE_MUL);
    let in_water = cx.qb(q::IN_WATER);
    let water = if in_water { cx.qf(q::WATER_MUL) } else { 0.0 };
    mv::move_speed_mul(&MoveMulIn {
        interaction,
        script,
        event,
        hurt,
        collapse,
        water,
        in_water: u32::from(in_water),
    })
}

fn run_speed_mul(cx: &Cx) -> f32 {
    cx.qf(q::SCRIPT_RUN_MUL) * cx.qf(q::EVENT_RUN_MUL)
}

fn limits(m: &MoveState, cx: &Cx) {
    let Some(c) = cx.c else { return };
    let muls = SpeedMuls {
        fwd: m.base.forward_mul,
        back: m.base.backward_mul,
        side: m.base.sideway_mul,
        default_fwd: 0.0,
    };
    let lim = mv::move_limits(
        m.base.max_forward,
        m.base.max_backward,
        m.base.max_sideway,
        &muls,
    );
    c.set_max_move_speed(DIR_FORWARD, lim.fwd_pos, lim.fwd_neg);
    c.set_max_move_speed(DIR_RIGHT, lim.side_pos, lim.side_neg);
    c.set_move_acc(
        DIR_FORWARD,
        m.base.forward_acc,
        m.base.forward_deacc,
        m.base.forward_opposite_mul,
    );
    c.set_move_acc(
        DIR_RIGHT,
        m.base.sideway_acc,
        m.base.sideway_deacc,
        m.base.sideway_opposite_mul,
    );
}

fn step_material(cx: &Cx, water: bool) -> Vec<u8> {
    let mut io = Io::new();
    io.i[0] = i32::from(water);
    cx.io(op::STEP_MATERIAL, &mut io);
    copy_cstr(io.p[0]).into_bytes()
}

fn foot_sound(m: &MoveState, cx: &Cx, step: bool) {
    let Some(c) = cx.c else { return };
    let n = &m.normal;
    let material = step_material(cx, cx.qb(q::IN_WATER));
    let sound = if step {
        let mut kind = "walk";
        if n.running {
            kind = "run";
        }
        if n.crouching {
            kind = "sneak";
        }
        if cx.qb(q::DRAG_FOOTSTEPS) {
            kind = "drag";
        }
        name("step_", &format!("{kind}_"), &material)
    } else {
        name("step_run_", "", &material)
    };
    let mut io = Io::new();
    io.p[0] = sound.as_ptr().cast_mut().cast();
    cx.io(op::FOOT, &mut io);
    let (volume, min_distance, max_distance) = (io.f[0], io.f[1], io.f[2]);
    let (volume_mul, distance_mul) = if cx.qb(q::HARD_MODE) && n.running {
        (2.0, 1.25)
    } else {
        (1.0, 1.0)
    };
    let feet = c.feet_position();
    let mut io = Io::new();
    io.f[..6].copy_from_slice(&[
        feet.x + 0.0,
        feet.y + 0.1,
        feet.z + 0.0,
        volume * volume_mul,
        min_distance,
        max_distance * distance_mul,
    ]);
    cx.io(op::BROADCAST, &mut io);
}

fn set_crouch(m: &mut MoveState, cx: &Cx, active: bool) {
    if m.normal.crouching == active {
        return;
    }
    let Some(c) = cx.c else { return };
    if active {
        cx.sound(&m.normal.crouch_sound);
        m.normal.crouching = true;
        cx.scalar_op(op::SET_ACTIVE_SIZE, 1, 0.0);
        let size_diff = cx.qf(q::BODY_SIZE_Y) - cx.qf(q::BODY_CROUCH_SIZE_Y);
        cx.head_move(HEAD_MAIN, v3(0.0, -size_diff, 0.0), 1.3, 0.05);
        return;
    }
    let tests = [
        v3(0.0, 0.001, 0.0),
        v3(0.01, 0.001, 0.0),
        v3(-0.01, 0.001, 0.0),
        v3(0.0, 0.001, 0.01),
        v3(0.0, 0.001, -0.01),
    ];
    let fit = tests.iter().find(|t| {
        let f = c.feet_position();
        cx.vec3_op(op::FITS_FEET, 0, v3(f.x + t.x, f.y + t.y, f.z + t.z)) != 0
    });
    if let Some(t) = fit {
        cx.sound(&m.normal.stand_sound);
        m.normal.crouching = false;
        let p = c.position();
        cx.vec3_op(op::SET_POSITION, 0, v3(p.x + t.x, p.y + t.y, p.z + t.z));
        cx.scalar_op(op::SET_ACTIVE_SIZE, 0, 0.0);
        cx.head_move(HEAD_MAIN, Vector3f::default(), 1.6, 0.05);
    }
}

fn jump(m: &mut MoveState, cx: &Cx) {
    set_crouch(m, cx, false);
    cx.sound(&m.normal.jump_sound);
    let Some(c) = cx.c else { return };
    let n = &mut m.normal;
    let force = mv::jump_force(
        n.crouching,
        n.jump_crouch_start_force,
        n.jump_start_force,
        cx.qf(q::SCRIPT_JUMP_MUL),
        cx.qf(q::DEFAULT_MASS),
    );
    c.add_force(v3(0.0, force, 0.0));
    n.jumping = true;
    n.jump_count = 0.0;
}

fn update_normal(m: &mut MoveState, cx: &Cx, dt: f32) {
    let Some(c) = cx.c else { return };
    m.normal.running = cx.qb(q::PRESSING_RUN);
    let stand = mv::movement_update(
        c.is_on_ground(),
        cx.qb(q::PRESSED_MOVE),
        &mut m.normal.was_moving,
        m.normal.running,
        cx.qb(q::CROUCH_DISABLED),
        cx.qb(q::COLLAPSE_ACTIVE),
    );
    if stand {
        set_crouch(m, cx, false);
    }
    let move_mul = move_speed_mul(cx);
    let run_mul = run_speed_mul(cx);
    let s = mv::speed_multipliers(
        &m.normal.speed,
        move_mul,
        run_mul,
        c.is_on_ground(),
        m.normal.crouching,
        m.normal.running,
    );
    m.base.forward_mul = s.fwd;
    m.base.backward_mul = s.back;
    m.base.sideway_mul = s.side;
    m.normal.bob.default_fwd_mul = s.default_fwd;
    let n = &mut m.normal;
    mv::ground_check(c.is_on_ground(), c.force_velocity().y, &mut n.was_on_ground);
    let mut js = JumpState {
        count: n.jump_count,
        max: n.max_jump_count,
        jumping: u32::from(n.jumping),
    };
    if mv::jump_tick(&mut js, dt) {
        n.jump_count = js.count;
        n.jumping = js.jumping != 0;
        let gravity = c.custom_gravity().unwrap_or_else(|| {
            let mut io = Io::new();
            cx.io(op::WORLD_GRAVITY, &mut io);
            io.v3()
        });
        let force = mv::jump_gravity_force(n.jump_count, n.max_jump_count, gravity.y, c.mass());
        c.add_force(v3(0.0, force, 0.0));
    }
    n.bob_cfg.max_forward_speed = m.base.max_forward;
    let input = BobIn {
        velocity: c.velocity(dt),
        crouching: u32::from(n.crouching),
        running: u32::from(n.running),
        on_ground: u32::from(c.is_on_ground()),
        moved_last_update: u32::from(c.moved_last_update()),
    };
    let footstep = mv::head_bob(&mut n.bob, &n.bob_cfg, &input, dt);
    if footstep {
        foot_sound(m, cx, true);
    }
    cx.vec3_op(op::HEAD_SET, HEAD_BOB, m.normal.bob.head_bob);
}

fn fall_damage(m: &mut MoveState, cx: &Cx, y_speed: f32) -> Option<(f32, CString)> {
    if cx.qb(q::NO_FALL_DAMAGE) {
        return None;
    }
    let n = &mut m.normal;
    let (tier, damage) = mv::fall_damage(&n.fall, y_speed);
    if tier == 0 {
        return None;
    }
    let sound = n
        .fall_sounds
        .get(usize::try_from(tier - 1).unwrap_or(0))?
        .clone();
    n.bob.bounce_size_mul = n.fall_bounce_size_mul;
    n.bob.bounce_speed_mul = n.fall_bounce_speed_mul;
    Some((damage, sound))
}

fn damage_and_sound(cx: &Cx, hit: Option<(f32, CString)>) {
    if let Some((damage, sound)) = hit {
        cx.scalar_op(op::GIVE_DAMAGE, 0, damage);
        cx.sound(&sound);
    }
}

fn mv_ref<'a>(p: *mut MoveState) -> &'a mut MoveState {
    unsafe { &mut *p }
}

fn cx<'a>(h: *const Host, body: usize) -> Cx<'a> {
    Cx {
        h: unsafe { &*h },
        c: unsafe { Char::from_body(body) },
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_new(h: *const Host, kind: i32) -> *mut MoveState {
    let kind = if kind == MOVE_CLIMB_LEDGE {
        Kind::ClimbLedge
    } else {
        Kind::Normal
    };
    Box::into_raw(Box::new(MoveState::new(&cx(h, 0), kind)))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_free(p: *mut MoveState) {
    if !p.is_null() {
        drop(unsafe { Box::from_raw(p) });
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_map_enter(
    p: *mut MoveState,
    h: *const Host,
    body: usize,
    callback: usize,
) {
    map_enter(mv_ref(p), &cx(h, body), callback);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_enter(p: *mut MoveState, h: *const Host, body: usize, prev: i32) {
    enter(mv_ref(p), &cx(h, body), prev);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_leave(p: *mut MoveState, h: *const Host, body: usize) {
    leave(mv_ref(p), &cx(h, body));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_update(p: *mut MoveState, h: *const Host, body: usize, dt: f32) {
    let cx = cx(h, body);
    if mv_ref(p).kind == Kind::Normal {
        update_normal(mv_ref(p), &cx, dt);
    } else {
        let step = {
            let m = mv_ref(p);
            let mut io = Io::new();
            io.i[0] = q::LEDGE_HEAD_ADD;
            cx.io(op::PLAYER_Q, &mut io);
            mv::ledge_update(&m.ledge.cfg, io.v3(), cx.qf(q::CAMERA_PITCH), dt)
        };
        match step {
            Some(add) => cx.scalar_op(op::CAM_ADD_PITCH, 0, add),
            None => cx.scalar_op(op::CHANGE_STATE, MOVE_NORMAL, 0.0),
        }
    }
    limits(mv_ref(p), &cx);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_on_run(
    p: *mut MoveState,
    h: *const Host,
    body: usize,
    active: bool,
) {
    let cx = cx(h, body);
    let m = mv_ref(p);
    if m.kind != Kind::Normal || !active {
        return;
    }
    let on_ground = cx.c.is_some_and(|c| c.is_on_ground());
    if mv::run_pressed_stands(
        cx.qb(q::CROUCH_DISABLED),
        cx.qb(q::COLLAPSE_ACTIVE),
        on_ground,
        cx.qb(q::PRESSED_MOVE),
    ) {
        set_crouch(m, &cx, false);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_on_crouch(
    p: *mut MoveState,
    h: *const Host,
    body: usize,
    active: bool,
) {
    let m = mv_ref(p);
    if m.kind == Kind::Normal && active {
        let target = !m.normal.crouching;
        set_crouch(m, &cx(h, body), target);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_on_jump(
    p: *mut MoveState,
    h: *const Host,
    body: usize,
    active: bool,
) {
    let cx = cx(h, body);
    let m = mv_ref(p);
    let on_ground = cx.c.is_some_and(|c| c.is_on_ground());
    if m.kind == Kind::Normal && mv::jump_starts(active, m.normal.jumping, on_ground) {
        jump(m, &cx);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_set_crouch(
    p: *mut MoveState,
    h: *const Host,
    body: usize,
    active: bool,
) {
    set_crouch(mv_ref(p), &cx(h, body), active);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_jump(p: *mut MoveState, h: *const Host, body: usize) {
    jump(mv_ref(p), &cx(h, body));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_reset_jumping(p: *mut MoveState) {
    mv_ref(p).normal.jumping = false;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_gravity_collide(
    p: *mut MoveState,
    h: *const Host,
    body: usize,
    normal_y: f32,
) {
    let cx = cx(h, body);
    let Some(c) = cx.c else { return };
    let hit = {
        let m = mv_ref(p);
        let n = &mut m.normal;
        let active = n.bob.ground_bounce_active != 0;
        if !mv::bounce_starts(
            normal_y,
            c.force_velocity().y,
            n.min_hit_ground_bounce_speed,
            active,
        ) {
            return;
        }
        n.bob.ground_bounce_active = 1;
        n.bob.bounce_size_mul = 1.0;
        n.bob.bounce_speed_mul = 1.0;
        foot_sound(m, &cx, false);
        fall_damage(m, &cx, c.force_velocity().y)
    };
    damage_and_sound(&cx, hit);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_allows_interaction(p: *const MoveState) -> bool {
    unsafe { (*p).kind == Kind::Normal }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_on_move(p: *const MoveState) -> bool {
    unsafe { (*p).kind == Kind::Normal }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_crouching(p: *const MoveState) -> bool {
    unsafe { (*p).normal.crouching }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_set_crouching(p: *mut MoveState, crouching: bool) {
    mv_ref(p).normal.crouching = crouching;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_running(p: *const MoveState) -> bool {
    unsafe { (*p).normal.running }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_head_bob_count(p: *const MoveState) -> f32 {
    unsafe { (*p).normal.bob.count }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_move_speed_mul(h: *const Host) -> f32 {
    move_speed_mul(&cx(h, 0))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ms_run_speed_mul(h: *const Host) -> f32 {
    run_speed_mul(&cx(h, 0))
}
