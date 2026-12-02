use super::a3_host::{Host, Io, Ptr};
use super::move_state::{
    MoveState, ohpl_ms_enter, ohpl_ms_free, ohpl_ms_gravity_collide, ohpl_ms_jump, ohpl_ms_new,
    ohpl_ms_on_crouch, ohpl_ms_on_jump, ohpl_ms_update,
};
use crate::physics::char_conn::CharExt;
use crate::physics::character::CharState;
use std::ffi::{CStr, c_char};

const CFG_FLOAT: u32 = 130;
const GOLDEN: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/golden/MOV/mov-00_rainy_hall.txt"
));

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_whitespace()
        .find_map(|t| t.strip_prefix(key).and_then(|v| v.strip_prefix('=')))
}

fn bits(line: &str, key: &str) -> Option<f32> {
    u32::from_str_radix(field(line, key)?, 16)
        .ok()
        .map(f32::from_bits)
}

#[test]
fn move_limits_replay_the_recorded_cpp_frames() {
    use super::move_normal::{SpeedCfg, move_limits, speed_multipliers};
    let cfg = SpeedCfg {
        crouch_fwd: 0.65,
        crouch_back: 0.65,
        crouch_side: 0.65,
        run_fwd: 1.7,
        run_back: 1.7,
        run_side: 1.7,
        air_fwd: 0.75,
        air_back: 0.75,
        air_side: 0.75,
    };
    let mut checked = 0;
    let mut prev_normal = false;
    for line in GOLDEN.lines().filter(|l| l.starts_with("f ")) {
        let was_normal = std::mem::replace(&mut prev_normal, field(line, "ms") == Some("0"));
        if field(line, "ms") != Some("0") || !was_normal {
            continue;
        }
        let flag = |k: &str| field(line, k) == Some("1");
        let (Some(mm), Some(rm)) = (bits(line, "mmul"), bits(line, "rmul")) else {
            continue;
        };
        let m = speed_multipliers(&cfg, mm, rm, flag("ground"), flag("crouch"), flag("run"));
        let l = move_limits(2.5, 2.0, 2.25, &m);
        let got = [
            bits(line, "maxfp"),
            bits(line, "maxfn"),
            bits(line, "maxsp"),
            bits(line, "maxsn"),
        ];
        let want = [l.fwd_pos, l.fwd_neg, l.side_pos, l.side_neg].map(Some);
        assert_eq!(got, want, "{line}");
        checked += 1;
    }
    assert!(checked > 600);
}

struct Sim {
    log: Vec<String>,
    q: [f32; 32],
    fits: bool,
}

fn text(p: Ptr) -> String {
    unsafe { CStr::from_ptr(p.cast::<c_char>()) }
        .to_string_lossy()
        .into_owned()
}

extern "C" fn call(ctx: Ptr, op: u32, io: *mut Io) -> i32 {
    let sim = unsafe { &mut *ctx.cast::<Sim>() };
    let io = unsafe { &mut *io };
    match op {
        CFG_FLOAT => {
            sim.log
                .push(format!("cfg {} {}", text(io.p[0]), text(io.p[1])));
            io.f[0] = 2.0;
        }
        301 => {
            sim.log
                .push(format!("str {} {}", text(io.p[0]), text(io.p[1])));
            io.p[0] = io.p[2];
        }
        302 => {
            sim.log
                .push(format!("vec2 {} {}", text(io.p[0]), text(io.p[1])));
            io.f[0] = 0.5;
            io.f[1] = 0.25;
        }
        303 => sim.log.push(format!("sound {}", text(io.p[0]))),
        304 => {
            sim.log.push(format!("foot {}", text(io.p[0])));
            io.f[..3].copy_from_slice(&[1.0, 2.0, 3.0]);
        }
        305 => sim.log.push(format!("broadcast {:?}", &io.f[..6])),
        306 => {
            sim.log.push(format!("material {}", io.i[0]));
            io.p[0] = c"rock".as_ptr().cast_mut().cast();
        }
        307 => {
            let id = io.i[0] as usize;
            io.f[0] = sim.q.get(id).copied().unwrap_or_default();
            return i32::from(io.f[0] != 0.0);
        }
        308 => sim
            .log
            .push(format!("head_move {} {:?}", io.i[0], &io.f[..5])),
        309 => sim
            .log
            .push(format!("head_set {} {:?}", io.i[0], &io.f[..3])),
        310 => sim.log.push(format!("pitch {}", io.f[0])),
        311 => sim.log.push(format!("change_state {}", io.i[0])),
        312 => sim.log.push(format!("damage {}", io.f[0])),
        313 => sim.log.push(format!("active_size {}", io.i[0])),
        314 => {
            sim.log.push(format!("fits {:?}", &io.f[..3]));
            return i32::from(sim.fits);
        }
        315 => sim.log.push(format!("set_position {:?}", &io.f[..3])),
        316 => io.f[1] = -9.8,
        _ => {}
    }
    0
}

struct Rig {
    sim: Box<Sim>,
    host: Host,
    body: Box<[usize; 3]>,
    state: Box<CharState>,
    ext: Box<CharExt>,
}

impl Rig {
    fn new() -> Rig {
        let mut sim = Box::new(Sim {
            log: Vec::new(),
            q: [0.0; 32],
            fits: true,
        });
        sim.q[4] = 1.0;
        sim.q[5] = 1.0;
        sim.q[6] = 1.0;
        sim.q[7] = 1.0;
        sim.q[8] = 1.0;
        sim.q[11] = 1.0;
        sim.q[12] = 1.0;
        sim.q[13] = 1.0;
        sim.q[14] = 70.0;
        sim.q[17] = 1.8;
        sim.q[18] = 1.0;
        let host = Host {
            ctx: (&mut *sim as *mut Sim).cast(),
            call,
        };
        let mut state: Box<CharState> = Box::new(unsafe { std::mem::zeroed() });
        let mut ext: Box<CharExt> = Box::new(unsafe { std::mem::zeroed() });
        state.size.y = 1.8;
        state.mass = 70.0;
        state.on_ground_count = 1;
        let mut body = Box::new([0usize; 3]);
        body[1] = (&mut *state as *mut CharState) as usize;
        body[2] = (&mut *ext as *mut CharExt) as usize;
        Rig {
            sim,
            host,
            body,
            state,
            ext,
        }
    }

    fn body(&self) -> usize {
        self.body.as_ptr() as usize
    }

    fn take(&mut self) -> Vec<String> {
        std::mem::take(&mut self.sim.log)
    }

    fn new_state(&mut self, kind: i32) -> *mut MoveState {
        unsafe { ohpl_ms_new(&self.host, kind) }
    }
}

const DEFAULT_CFG: [&str; 6] = [
    "ForwardAcc",
    "SidewayAcc",
    "ForwardDeacc",
    "SidewayDeacc",
    "ForwardOppositeDirAccMul",
    "SidewayOppositeDirAccMul",
];

#[test]
fn normal_config_reads_keep_the_cpp_order() {
    let mut r = Rig::new();
    let p = r.new_state(0);
    let log = r.take();
    unsafe { ohpl_ms_free(p) };
    let want: Vec<String> = DEFAULT_CFG
        .iter()
        .map(|k| format!("cfg Player_Movement_Default {k}"))
        .chain(
            [
                "str Player_Movement_Normal JumpSound",
                "str Player_Movement_Normal CrouchSound",
                "str Player_Movement_Normal StandSound",
                "cfg Player_Movement_Normal MaxForwardSpeed",
                "cfg Player_Movement_Normal MaxBackwardSpeed",
                "cfg Player_Movement_Normal MaxSidwaySpeed",
                "cfg Player_Movement_Normal RunForwardMul",
                "cfg Player_Movement_Normal RunBackwardMul",
                "cfg Player_Movement_Normal RunSidewayMul",
                "cfg Player_Movement_Normal CrouchForwardMul",
                "cfg Player_Movement_Normal CrouchBackwardMul",
                "cfg Player_Movement_Normal CrouchSidewayMul",
                "cfg Player_Movement_Normal InAirForwardMul",
                "cfg Player_Movement_Normal InAirBackwardMul",
                "cfg Player_Movement_Normal InAirSidewayMul",
                "cfg Player_Movement_Normal MaxJumpCount",
                "cfg Player_Movement_Normal JumpStartForce",
                "cfg Player_Movement_Normal JumpCrouchStartForce",
                "vec2 Player_Movement_Normal CrouchBobMax",
                "vec2 Player_Movement_Normal WalkBobMax",
                "vec2 Player_Movement_Normal RunBobMax",
                "cfg Player_Movement_Normal CrouchMinBobSpeed",
                "cfg Player_Movement_Normal CrouchMaxBobSpeed",
                "cfg Player_Movement_Normal WalkMinBobSpeed",
                "cfg Player_Movement_Normal WalkMaxBobSpeed",
                "cfg Player_Movement_Normal RunMinBobSpeed",
                "cfg Player_Movement_Normal RunMaxBobSpeed",
                "cfg Player_Movement_Normal GroundBounceSize",
                "cfg Player_Movement_Normal GroundBounceSpeed",
                "cfg Player_Movement_Normal MinHitGroundBounceSpeed",
                "cfg Player_Movement_ClimbLedge CheckUpdatesPerSecond",
                "cfg Player_Movement_ClimbLedge ClimbLedgeCheckDistForward",
                "cfg Player_Movement_ClimbLedge ClimbLedgeCheckDistFromTop",
                "cfg Player_Movement_ClimbLedge ClimbLedgeCheckDistTopToEnd",
                "cfg Player_Movement_ClimbLedge CheckMaxPushDist",
                "cfg Player_General FallDamageBounceSizeMul",
                "cfg Player_General FallDamageBounceSpeedMul",
                "cfg Player_General FallDamageSpeed_Min",
                "cfg Player_General FallDamage_Min",
                "str Player_General FallDamageSound_Min",
                "cfg Player_General FallDamageSpeed_Med",
                "cfg Player_General FallDamage_Med",
                "str Player_General FallDamageSound_Med",
                "cfg Player_General FallSpeed_Max",
                "cfg Player_General FallDamage_Max",
                "str Player_General FallDamageSound_Max",
            ]
            .map(String::from),
        )
        .collect();
    assert_eq!(log, want);
}

#[test]
fn ledge_config_reads_keep_the_cpp_order() {
    let mut r = Rig::new();
    let p = r.new_state(1);
    let log = r.take();
    unsafe { ohpl_ms_free(p) };
    let want: Vec<String> = DEFAULT_CFG
        .iter()
        .map(|k| format!("cfg Player_Movement_Default {k}"))
        .chain(
            [
                "HeadMoveSpeed",
                "HeadMoveSlowdownDist",
                "GivePlayerControlDist",
                "MovePitchFactor",
                "MaxMovePitchSpeed",
            ]
            .map(|k| format!("cfg Player_Movement_ClimbLedge {k}")),
        )
        .collect();
    assert_eq!(log, want);
}

#[test]
fn crouch_then_stand_up_keep_the_cpp_order() {
    let mut r = Rig::new();
    let p = r.new_state(0);
    let body = r.body();
    unsafe { ohpl_ms_enter(p, &r.host, body, 1) };
    r.take();
    unsafe { ohpl_ms_on_crouch(p, &r.host, body, true) };
    assert_eq!(
        r.take(),
        [
            "sound player_crouch",
            "active_size 1",
            "head_move 0 [0.0, -0.79999995, 0.0, 1.3, 0.05]"
        ]
    );
    r.state.position.y = 1.0;
    unsafe { ohpl_ms_on_crouch(p, &r.host, body, true) };
    assert_eq!(
        r.take(),
        [
            "fits [0.0, 0.101000026, 0.0]",
            "sound player_stand",
            "set_position [0.0, 1.001, 0.0]",
            "active_size 0",
            "head_move 0 [0.0, 0.0, 0.0, 1.6, 0.05]"
        ]
    );
    unsafe { ohpl_ms_free(p) };
}

#[test]
fn jump_adds_force_after_the_jump_sound() {
    let mut r = Rig::new();
    let p = r.new_state(0);
    let body = r.body();
    r.take();
    unsafe { ohpl_ms_on_jump(p, &r.host, body, true) };
    assert_eq!(r.take(), ["sound player_jump"]);
    assert_eq!(r.state.force.y, 2.0 * 70.0);
    unsafe { ohpl_ms_on_jump(p, &r.host, body, true) };
    assert!(r.take().is_empty());
    unsafe { ohpl_ms_free(p) };
}

#[test]
fn landing_plays_the_step_then_hurts_then_plays_the_fall_sound() {
    let mut r = Rig::new();
    let p = r.new_state(0);
    let body = r.body();
    r.take();
    r.state.velocity.y = -3.0;
    unsafe { ohpl_ms_gravity_collide(p, &r.host, body, 1.0) };
    assert_eq!(
        r.take(),
        [
            "material 0",
            "foot step_run_rock",
            "broadcast [0.0, -0.79999995, 0.0, 1.0, 2.0, 3.0]",
            "damage 2",
            "sound "
        ]
    );
    r.state.velocity.y = -1.0;
    unsafe { ohpl_ms_gravity_collide(p, &r.host, body, 1.0) };
    assert!(r.take().is_empty());
    unsafe { ohpl_ms_free(p) };
}

#[test]
fn ledge_update_changes_state_when_the_head_is_back() {
    let mut r = Rig::new();
    let p = r.new_state(1);
    let body = r.body();
    r.take();
    unsafe { ohpl_ms_update(p, &r.host, body, 0.016) };
    assert_eq!(r.take(), ["change_state 0"]);
    assert_eq!(r.state.max_pos_move_speed, [0.0, 0.0]);
    assert_eq!(r.state.move_acc, [2.0, 2.0]);
    unsafe { ohpl_ms_free(p) };
}

#[test]
fn jump_command_plays_the_jump_sound() {
    let mut r = Rig::new();
    let p = r.new_state(0);
    let body = r.body();
    r.take();
    unsafe { ohpl_ms_jump(p, &r.host, body) };
    assert_eq!(r.take(), ["sound player_jump"]);
    assert!(r.ext.callback == 0);
    unsafe { ohpl_ms_free(p) };
}
