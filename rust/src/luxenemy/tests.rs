use super::ctx::{Ctx, Env, g};
use super::grunt::{self, GruntHandler};
use super::host::*;
use super::loader::AeCfg;
use super::machine::*;
use super::mover::{MOVE_RUNNING, MOVE_STOPPED, MOVE_WALKING, MoverParams, MoverState};
use super::pathfinder::{NodeQuery, PfWin, node_at_pos, update_moving};
use crate::math::{Vector3f, c_srand, v3};

#[derive(Default)]
struct Fix {
    queue: Queue,
    cur: i32,
    next: i32,
    prev: i32,
    disabled: bool,
    mover: MoverState,
    pf_moving: bool,
    pf_goal: [f32; 3],
    pf_win: PfWin,
    look_count: f32,
    los_count: i32,
    can_see: bool,
    detected: bool,
    in_range: bool,
    check_door_count: f32,
    stuck_at_door: bool,
    stuck_door_id: i32,
    last_pos_count: f32,
    last_known: [f32; 3],
    fov_mul: f32,
    sight_range: f32,
    health: f32,
    blind: bool,
    darkness_sight_range: f32,
    in_darkness_light_level: f32,
    crouch_visible_range_mul: f32,
    skip_visibility_handicaps: bool,
    fov: f32,
    fov_x_mul: f32,
    activation_distance: f32,
    max_regen_health: f32,
    regen_health_speed: f32,
    damage_count: f32,
    temp_pos: [f32; 3],
    temp_val: f32,
    temp_val_l: f32,
    attack_hit_counter: i32,
    forward_speed: f32,
    backward_speed: f32,
    forward_acc: f32,
    forward_deacc: f32,
    def_forward_speed: [[f32; 2]; 2],
    def_backward_speed: [[f32; 2]; 2],
    def_forward_acc: [[f32; 2]; 2],
    def_forward_deacc: [[f32; 2]; 2],
    pose: i32,
    start_position: [f32; 3],
    hear_volume: f32,
    player_search_time: f32,
    normal_attack_distance: f32,
    cur_patrol: i32,
    is_seen_by_player: bool,
    auto_remove_at_path_end: bool,
    wait_time: f32,
    alert_run_towards_count: f32,
    groggy_damage_count: f32,
    alert_to_hunt_distance: f32,
    alert_to_instant_hunt_distance: f32,
    hunt_pause_min_time: f32,
    hunt_pause_max_time: f32,
    increase_alert_speed_distance: f32,
    increased_alert_speed_mul: f32,
    alert_run_towards_to_hunt_limit: f32,
    alert_run_towards_check_distance: f32,
    idle_extra_time_min: f32,
    idle_extra_time_max: f32,
    idle_extra_num: i32,
    cfg: AeCfg,
}

macro_rules! build_ctx {
    ($f:expr; $($n:ident),*) => { Ctx { $($n: (&raw mut $f.$n).cast()),* } };
}

impl Fix {
    fn new() -> Box<Self> {
        let mut f = Box::<Self>::default();
        f.next = 0;
        f.cur = STATE_LAST;
        f.prev = STATE_LAST;
        f.fov = 6.0;
        f.fov_x_mul = 1.0;
        f.fov_mul = 1.0;
        f.sight_range = 20.0;
        f.health = 100.0;
        f.activation_distance = 10.0;
        f.idle_extra_num = 3;
        f.idle_extra_time_min = 2.0;
        f.idle_extra_time_max = 6.0;
        f.normal_attack_distance = 1.5;
        f.groggy_damage_count = 5.0;
        f.stuck_door_id = -1;
        f.mover = MoverState::default();
        f
    }

    fn ctx(&mut self) -> Ctx {
        build_ctx!(self; queue, cur, next, prev, disabled, mover, pf_moving, pf_goal, pf_win, look_count,
            los_count, can_see, detected, in_range, check_door_count, stuck_at_door, stuck_door_id,
            last_pos_count, last_known, fov_mul, sight_range, health, blind, darkness_sight_range,
            in_darkness_light_level, crouch_visible_range_mul, skip_visibility_handicaps, fov, fov_x_mul,
            activation_distance, max_regen_health, regen_health_speed, damage_count, temp_pos, temp_val,
            temp_val_l, attack_hit_counter, forward_speed, backward_speed, forward_acc, forward_deacc,
            def_forward_speed, def_backward_speed, def_forward_acc, def_forward_deacc, pose, start_position,
            hear_volume, player_search_time, normal_attack_distance, cur_patrol, is_seen_by_player,
            auto_remove_at_path_end, wait_time, alert_run_towards_count, groggy_damage_count,
            alert_to_hunt_distance, alert_to_instant_hunt_distance, hunt_pause_min_time, hunt_pause_max_time,
            increase_alert_speed_distance, increased_alert_speed_mul, alert_run_towards_to_hunt_limit,
            alert_run_towards_check_distance, idle_extra_time_min, idle_extra_time_max, idle_extra_num, cfg)
    }
}

struct Fake {
    pos: Vector3f,
    last_pos: Vector3f,
    feet: Vector3f,
    forward: Vector3f,
    size: Vector3f,
    yaw: f32,
    move_speed: f32,
    vel: Vector3f,
    player_pos: Vector3f,
    dead: bool,
    path: Vec<Vector3f>,
    nodes: Vec<Vector3f>,
    bv_hit: bool,
    patrols: i32,
    log: Vec<String>,
}

impl Fake {
    fn new() -> Self {
        Self {
            pos: v3(0.0, 1.0, 0.0),
            last_pos: v3(0.0, 1.0, 0.0),
            feet: v3(0.0, 0.0, 0.0),
            forward: v3(0.0, 0.0, -1.0),
            size: v3(0.8, 1.8, 0.8),
            yaw: 0.0,
            move_speed: 0.0,
            vel: v3(0.0, 0.0, 0.0),
            player_pos: v3(10.0, 1.0, 0.0),
            dead: false,
            path: Vec::new(),
            nodes: Vec::new(),
            bv_hit: false,
            patrols: 0,
            log: Vec::new(),
        }
    }
}

fn put(io: &mut Io, v: Vector3f) {
    io.v[0] = a_of(v);
}

impl Host for Fake {
    fn call(&mut self, op: u32, io: &mut Io) -> i32 {
        match op {
            OP_STEP_SIZE => io.f[0] = 1.0 / 60.0,
            OP_BODY_POS => put(io, self.pos),
            OP_BODY_LAST_POS => put(io, self.last_pos),
            OP_BODY_FEET => put(io, self.feet),
            OP_BODY_SIZE => put(io, self.size),
            OP_BODY_FORWARD => put(io, self.forward),
            OP_BODY_YAW => io.f[0] = self.yaw,
            OP_BODY_MOVE_SPEED_FWD => io.f[0] = self.move_speed,
            OP_BODY_VELOCITY | OP_PLAYER_VELOCITY => put(io, self.vel),
            OP_PLAYER_POS => put(io, self.player_pos),
            OP_PLAYER_FEET => put(io, self.player_pos),
            OP_PLAYER_DEAD => return i32::from(self.dead),
            OP_PLAYER_TERROR => io.f[0] = 0.0,
            OP_PF_PATH_LEN => return self.path.len() as i32,
            OP_PF_PATH_BACK => put(io, self.path.last().copied().unwrap_or_default()),
            OP_PF_PATH_POP => {
                self.path.pop();
            }
            OP_PF_PATH_CLEAR => self.path.clear(),
            OP_BV_CONTAINS => return i32::from(self.bv_hit),
            OP_NC_PRESENT => return 1,
            OP_NC_COUNT => return self.nodes.len() as i32,
            OP_NC_ITER_BEGIN => return self.nodes.len() as i32,
            OP_NC_ITER_NODE => {
                put(
                    io,
                    self.nodes
                        .get(io.i[0] as usize)
                        .copied()
                        .unwrap_or_default(),
                );
                return 1;
            }
            OP_NC_FREE_PATH => return 1,
            OP_PATROL_COUNT => return self.patrols,
            OP_PLAY_ANIM => {
                self.log.push(format!("anim {} {}", io.i[0], io.i[1]));
                return 1;
            }
            OP_BODY_MOVE_FWD => self.log.push("move".into()),
            OP_BODY_ADD_YAW => {
                self.yaw += io.f[0];
                self.log.push(format!("yaw {}", io.f[0]));
            }
            OP_ANIM_EXISTS => return 0,
            OP_PF_MOVE_TO => self.log.push(format!("moveto {:?}", io.v[0])),
            OP_PF_STOP => self.log.push("stop".into()),
            OP_SET_ACTIVE_FALSE => self.log.push("setactive".into()),
            other => self.log.push(format!("op{other}")),
        }
        0
    }
}

struct Recorder<'a> {
    st: StatePtrs,
    q: *mut Queue,
    log: &'a mut Vec<String>,
    on_msg: Option<fn(&StatePtrs, *mut Queue, &Msg)>,
}

impl Handler for Recorder<'_> {
    fn event(&mut self, state: i32, ev: i32, msg: Option<&Msg>) -> bool {
        if state < 0 {
            return false;
        }
        self.log
            .push(format!("{state}:{ev}:{}", msg.map_or(-1, |m| m.ty)));
        if let (Some(m), Some(f)) = (msg, self.on_msg) {
            f(&self.st, self.q, m);
        }
        true
    }
}

fn st_of(f: &mut Fix) -> StatePtrs {
    StatePtrs {
        cur: &raw mut f.cur,
        next: &raw mut f.next,
        prev: &raw mut f.prev,
    }
}

#[test]
fn scheduler_orders_enter_update_messages() {
    let mut f = Fix::new();
    let st = st_of(&mut f);
    let q: *mut Queue = &raw mut f.queue;
    for (ty, t, local) in [(1, 0.0, false), (2, 0.05, false), (3, 0.0, true)] {
        send_message(
            q,
            st.cur(),
            false,
            false,
            ty,
            t,
            local,
            v3(0.0, 0.0, 0.0),
            0.0,
            0,
        );
    }
    let mut log = Vec::new();
    let mut r = Recorder {
        st,
        q,
        log: &mut log,
        on_msg: None,
    };
    update_state_machine(&st, q, 0.02, &mut r);
    // A local message queued while no state exists is global.
    assert_eq!(log, ["0:0:-1", "0:2:-1", "0:3:1", "0:3:3"]);
    assert_eq!(f.queue.msgs.len(), 1);
    assert_eq!(f.queue.msgs[0].ty, 2);
}

#[test]
fn handler_pushes_are_seen_in_the_same_pass_and_state_changes_apply_after() {
    fn on_msg(st: &StatePtrs, q: *mut Queue, m: &Msg) {
        if m.ty == 1 {
            send_message(
                q,
                st.cur(),
                false,
                false,
                4,
                0.0,
                false,
                v3(0.0, 0.0, 0.0),
                0.0,
                0,
            );
            st.change_state(7);
        }
    }
    let mut f = Fix::new();
    let st = st_of(&mut f);
    let q: *mut Queue = &raw mut f.queue;
    send_message(
        q,
        STATE_LAST,
        false,
        false,
        1,
        0.0,
        false,
        v3(0.0, 0.0, 0.0),
        0.0,
        0,
    );
    let mut log = Vec::new();
    let mut r = Recorder {
        st,
        q,
        log: &mut log,
        on_msg: Some(on_msg),
    };
    update_state_machine(&st, q, 0.02, &mut r);
    assert_eq!(
        log,
        ["0:0:-1", "0:2:-1", "0:3:1", "0:3:4", "0:1:-1", "7:0:-1"]
    );
    assert_eq!((f.prev, f.cur), (0, 7));
}

#[test]
fn send_filters() {
    let mut f = Fix::new();
    let q: *mut Queue = &raw mut f.queue;
    let z = v3(0.0, 0.0, 0.0);
    assert!(!send_message(q, 0, true, false, 1, 0.0, false, z, 0.0, 0));
    assert!(!send_message(
        q,
        0,
        false,
        true,
        MSG_SOUND_HEARD,
        0.0,
        false,
        z,
        0.0,
        0
    ));
    assert!(send_message(
        q,
        0,
        false,
        true,
        MSG_PLAYER_IN_RANGE,
        0.0,
        false,
        z,
        0.0,
        0
    ));
    assert!(send_message(
        q,
        0,
        false,
        true,
        MSG_END_OF_PATH,
        0.0,
        true,
        z,
        0.0,
        0
    ));
    assert_eq!(f.queue.msgs.last().map(|m| m.state), Some(0));
}

fn mover_cfg() -> AeCfg {
    AeCfg {
        turn_min_break_angle: 0.5,
        turn_break_mul: 0.4,
        turn_speed_mul: 3.0,
        turn_max_speed: 2.0,
        move_speed_anim_mul: 1.0,
        stopped_to_walk: [0.2, 0.2],
        walk_to_stopped: [0.1, 0.1],
        walk_to_run: [3.0, 3.0],
        run_to_walk: [2.5, 2.5],
        ..AeCfg::default()
    }
}

fn params() -> MoverParams {
    let mut f = Fix::new();
    f.cfg = mover_cfg();
    MoverParams::of(&f.ctx())
}

#[test]
fn mover_params_come_from_the_enemy_config_and_pose() {
    let mut f = Fix::new();
    (f.cfg, f.pose) = (mover_cfg(), 1);
    f.cfg.walk_to_run = [3.0, 4.0];
    let expected = MoverParams {
        turn_min_break_angle: 0.5,
        turn_break_mul: 0.4,
        turn_speed_mul: 3.0,
        turn_max_speed: 2.0,
        move_speed_anim_mul: 1.0,
        pose: 1,
        stopped_to_walk: [0.2, 0.2],
        walk_to_stopped: [0.1, 0.1],
        walk_to_run: [3.0, 4.0],
        run_to_walk: [2.5, 2.5],
    };
    assert_eq!(MoverParams::of(&f.ctx()), expected);
}

#[test]
fn mover_stuck_and_move_state() {
    let mut m = MoverState::default();
    let mut h = Fake::new();
    h.move_speed = 1.0;
    let p = params();
    for _ in 0..30 {
        m.on_update(&p, 1.0 / 60.0, &mut h);
    }
    assert!(m.stuck_counter > 0.4);
    assert_eq!(m.move_state, MOVE_WALKING - 1);
    h.vel = v3(0.0, 0.0, -3.5);
    h.last_pos = v3(0.0, 1.0, 0.07);
    h.pos = v3(0.0, 1.0, 0.0);
    m.on_update(&p, 1.0 / 60.0, &mut h);
    m.on_update(&p, 1.0 / 60.0, &mut h);
    assert_eq!(m.move_state, MOVE_RUNNING);
    assert!(h.log.iter().any(|l| l == "anim 2 0"));
    assert!(h.log.iter().any(|l| l == "anim 3 0"));
}

#[test]
fn mover_turn_ends_close_to_goal() {
    let mut m = MoverState::default();
    let mut h = Fake::new();
    m.turn_to_angle(0.0005);
    m.on_update(&params(), 1.0 / 60.0, &mut h);
    assert!(!m.turning);
    m.turn_to_angle(1.0);
    m.on_update(&params(), 1.0 / 60.0, &mut h);
    assert!(h.yaw > 0.0 && m.turn_speed > 0.0);
}

#[test]
fn update_moving_reaches_node_and_ends_path() {
    let mut f = Fix::new();
    f.pf_moving = true;
    f.pf_goal = [3.0, 0.0, 0.0];
    let c = f.ctx();
    let mut h = Fake::new();
    h.path = vec![v3(1.0, 0.0, 0.0), v3(2.0, 0.0, 0.0)];
    h.bv_hit = true;
    {
        let mut e = Env::new(&c, &mut h);
        update_moving(&mut e);
    }
    assert_eq!(h.path.len(), 1);
    assert!(g(c.pf_moving));
    h.path.clear();
    {
        let mut e = Env::new(&c, &mut h);
        update_moving(&mut e);
    }
    assert!(!f.pf_moving);
    assert_eq!(f.queue.msgs.last().map(|m| m.ty), Some(MSG_END_OF_PATH));
    assert_eq!(f.pf_win.len, 0);
}

#[test]
fn update_moving_stuck_counter_clears_path() {
    let mut f = Fix::new();
    f.pf_moving = true;
    f.mover.stuck_counter = 2.0;
    let c = f.ctx();
    let mut h = Fake::new();
    h.path = vec![v3(1.0, 0.0, 0.0)];
    {
        let mut e = Env::new(&c, &mut h);
        update_moving(&mut e);
    }
    assert!(h.path.is_empty());
    let m = f.queue.msgs.last().copied().unwrap_or_default();
    assert_eq!((m.ty, m.custom_i), (MSG_END_OF_PATH, 1));
    assert_eq!(f.mover.stuck_counter, 0.0);
}

#[test]
fn node_pick_closest_and_random() {
    c_srand(5);
    let mut h = Fake::new();
    h.nodes = vec![
        v3(5.0, 0.0, 0.0),
        v3(2.0, 0.0, 0.0),
        v3(30.0, 0.0, 0.0),
        v3(3.0, 0.0, 0.0),
    ];
    let q = NodeQuery::new(0.0, 10.0, true, false, false, 0);
    let (i, p) = node_at_pos(&mut h, v3(0.0, 0.0, 0.0), &q).unwrap_or((-1, v3(0.0, 0.0, 0.0)));
    assert_eq!((i, p.x), (1, 2.0));
    let q = NodeQuery::new(2.5, 10.0, false, false, false, 0);
    let (i, _) = node_at_pos(&mut h, v3(0.0, 0.0, 0.0), &q).unwrap_or((-1, v3(0.0, 0.0, 0.0)));
    assert!(i == 0 || i == 3);
    let q = NodeQuery::new(100.0, 200.0, true, false, false, 0);
    assert!(node_at_pos(&mut h, v3(0.0, 0.0, 0.0), &q).is_none());
}

fn run_grunt(f: &mut Fix, h: &mut Fake, state: i32, ev: i32, msg: Option<&Msg>) -> bool {
    let c = f.ctx();
    let mut e = Env::new(&c, h);
    GruntHandler { e: &mut e }.event(state, ev, msg)
}

#[test]
fn grunt_idle_in_range_goes_to_wait_or_patrol() {
    let mut f = Fix::new();
    let mut h = Fake::new();
    f.cur = 0;
    let m = Msg {
        ty: MSG_PLAYER_IN_RANGE,
        ..Msg::default()
    };
    assert!(run_grunt(&mut f, &mut h, 0, EV_MESSAGE, Some(&m)));
    assert_eq!(f.next, 2);
    h.patrols = 2;
    assert!(run_grunt(&mut f, &mut h, 0, EV_MESSAGE, Some(&m)));
    assert_eq!(f.next, 3);
}

#[test]
fn grunt_global_take_hit_and_unknown_state() {
    let mut f = Fix::new();
    let mut h = Fake::new();
    let m = Msg {
        ty: MSG_TAKE_HIT,
        custom_f: 6.0,
        ..Msg::default()
    };
    f.cur = 2;
    assert!(run_grunt(&mut f, &mut h, -1, EV_MESSAGE, Some(&m)));
    assert_eq!((f.next, f.damage_count), (8, 0.0));
    assert!(!run_grunt(&mut f, &mut h, 7, EV_ENTER, None));
    assert!(
        h.log
            .iter()
            .any(|l| l == &format!("op{OP_ENEMY_STATE_FATAL}"))
    );
}

#[test]
fn grunt_helpers() {
    assert_eq!(grunt::damage_mul(3), 1.0);
    assert_eq!(grunt::damage_mul(8), 0.5);
    assert_eq!(grunt::damage_mul(9), 0.2);
    let mut cur = 2;
    grunt::inc_patrol(&raw mut cur, 3, true);
    assert_eq!(cur, 0);
    cur = 2;
    grunt::inc_patrol(&raw mut cur, 3, false);
    assert_eq!(cur, 2);
}

#[test]
fn senses_in_range_edges_and_regen() {
    let mut f = Fix::new();
    let mut h = Fake::new();
    f.cur = 0;
    let c = f.ctx();
    h.player_pos = v3(5.0, 0.0, 0.0);
    {
        let mut e = Env::new(&c, &mut h);
        e.update_player_in_range();
    }
    assert!(f.in_range);
    assert_eq!(f.queue.msgs.len(), 1);
    f.max_regen_health = 120.0;
    f.regen_health_speed = 60.0;
    let c = f.ctx();
    let mut e = Env::new(&c, &mut h);
    e.update_regen_health(0.5);
    assert_eq!(f.health, 120.0);
}

mod life_tests {
    use super::super::a4_state::{Base, H, Io as A4Io, Table};
    use super::super::life::*;
    use super::super::nav;
    use super::*;
    use std::ffi::c_void;

    unsafe extern "C" fn a4_call(ctx: *mut c_void, op: u32, io: *mut A4Io) -> i32 {
        let (r, io) = unsafe { (&mut *ctx.cast::<(Vec<u32>, usize)>(), &mut *io) };
        r.0.push(op);
        io.p[0] = r.1 as *mut c_void;
        io.p[1] = (r.1 + 1) as *mut c_void;
        0
    }

    fn run(b: &mut Base, nc: usize, nav_bits: u64, op: u32, io: &A4Io) -> (u64, Vec<u32>) {
        let mut rec = (Vec::new(), nc);
        let t = Table {
            ctx: (&raw mut rec).cast(),
            call: a4_call,
        };
        let r = life(b, &H(&t), &mut Fake::new(), nav_bits, op, io);
        (r, rec.0)
    }

    #[test]
    #[rustfmt::skip]
    fn lifecycle_sets_defaults_owns_queue_and_nav_and_hands_back_the_astar() {
        let none: *const A4Io = std::ptr::null();
        let r = unsafe { ohpl_ae_life(std::ptr::null_mut(), none.cast(), none.cast(), LIFE_FREE, none) };
        assert_eq!(r, 0);
        for (nc, ops, astar) in [
            (0x40, [OP_NODE_CONTAINER, OP_ASTAR_NEW], 0x41),
            (0, [OP_NODE_CONTAINER, OP_NO_NODE_CONTAINER], 0),
        ] {
            let mut f = Fix::new();
            (f.fov_mul, f.can_see, f.pose) = (7.0, true, 2);
            let mut c = f.ctx();
            let mut b: Base = unsafe { std::mem::zeroed() };
            (b.sound_state, b.ambient_count, b.glow_alpha) = (3, 4.0, 0.5);
            (b.glow_update_count, b.ground_ray_count) = (2.0, 6.0);
            (b.cur_anim, b.cur_sound) = (8 as *mut _, 9 as *mut _);
            (b.align_ground_ray, b.anim_speed_dependant, b.hallucination) = (true, true, true);
            let mut io = A4Io::new();
            (io.p[0], io.i[0], io.f[0]) = ((&raw mut c).cast(), 2, 9.5);
            run(&mut b, 0, 0, LIFE_NEW, &io);
            assert!(!c.queue.is_null() && b.cur_anim.is_null() && b.cur_sound.is_null());
            assert_eq!([f.next, f.cur, f.prev, f.pose], [0, STATE_LAST, STATE_LAST, 0]);
            assert_eq!([f.fov_mul, f.forward_speed, f.in_darkness_light_level], [1.0, 1.0, 0.35]);
            assert_eq!([f.crouch_visible_range_mul, b.glow_max_dist, b.hallucination_end_dist], [0.5, 9.5, 3.0]);
            assert_eq!([b.ambient_count, b.glow_alpha, b.glow_update_count, b.ground_ray_count], [0.0; 4]);
            assert_eq!((b.kind, b.sound_state), (2, 0));
            assert_eq!([b.use_animations, b.causes_sanity, b.use_move_anim_when_over], [true; 3]);
            assert_eq!([b.align_ground_ray, b.anim_speed_dependant, b.hallucination, f.can_see], [false; 4]);
            let bits = run(&mut b, 0, 0, LIFE_SETUP_AFTER_LOAD, &A4Io::new()).0;
            assert!(!nav::ptr(bits).is_null() && !c.mover.is_null());
            assert_eq!(run(&mut b, nc, bits, LIFE_AFTER_WORLD_LOAD, &A4Io::new()).1, ops);
            run(&mut b, 0, bits, LIFE_MAP_ENTER, &A4Io::new());
            assert_eq!(f.start_position, [0.0, 0.1, 0.0]);
            assert_eq!(run(&mut b, 0, bits, LIFE_FREE, &A4Io::new()).0, astar);
            assert!(nav::ptr(bits).is_null() && c.queue.is_null());
        }
    }
}

mod step_tests {
    use super::super::a4_enemy as e;
    use super::super::a4_state::{Base, H, Io as A4Io, Table};
    use super::super::ffi::{CHost, OhplGa3Host, ohpl_ga3_grunt_event};
    use super::super::life::*;
    use super::super::water::OP_WATER;
    use super::*;
    use std::ffi::c_void;

    type Update = fn(&mut Env);

    const EVENT_REFUSED: i32 = 0;
    const DT: f32 = 1.0 / 60.0;

    struct Enemy {
        fix: Box<Fix>,
        fake: Fake,
        ctx: Ctx,
        grunt: bool,
        a4_log: Vec<(u32, i32, i32, i32)>,
    }

    unsafe extern "C" fn ga3_call(ctx: *mut c_void, op: u32, io: *mut Io) -> i32 {
        unsafe { (&mut *ctx.cast::<Fake>()).call(op, &mut *io) }
    }

    fn ga3_host(fake: *mut Fake) -> OhplGa3Host {
        OhplGa3Host {
            ctx: fake.cast(),
            call: ga3_call,
            nav: 0,
        }
    }

    unsafe extern "C" fn a4_call(ctx: *mut c_void, op: u32, io: *mut A4Io) -> i32 {
        let (x, io) = unsafe { (ctx.cast::<Enemy>(), &mut *io) };
        let msg = io.p[0].cast::<Msg>();
        let msg_type = if op == OP_STATE_EVENT {
            unsafe { msg.as_ref() }.map_or(-1, |m| m.ty)
        } else {
            -1
        };
        let log = unsafe { &mut (*x).a4_log };
        log.push((op, io.i[0], io.i[1], msg_type));
        match op {
            OP_STATE_EVENT if unsafe { (*x).grunt } => {
                let host = ga3_host(unsafe { &raw mut (*x).fake });
                let c = unsafe { &raw const (*x).ctx };
                i32::from(unsafe { ohpl_ga3_grunt_event(c, &host, io.i[0], io.i[1], msg) })
            }
            OP_PLAYER_IS_DETECTED => 1,
            _ => EVENT_REFUSED,
        }
    }

    impl Enemy {
        fn new(grunt: bool) -> Box<Self> {
            let mut fix = Fix::new();
            (fix.activation_distance, fix.fov_mul) = (12.0, 1.0);
            (fix.max_regen_health, fix.regen_health_speed) = (120.0, 60.0);
            (fix.forward_speed, fix.backward_speed) = (2.0, 1.0);
            (fix.forward_acc, fix.forward_deacc) = (3.0, 4.0);
            (fix.mover.stuck_counter, fix.stuck_at_door) = (0.05, true);
            (fix.can_see, fix.los_count) = (true, 3);
            (fix.cfg, fix.mover.turning) = (mover_cfg(), true);
            fix.mover.turn_goal_angle = 1.0;
            let ctx = fix.ctx();
            Box::new(Self {
                fix,
                fake: Fake::new(),
                ctx,
                grunt,
                a4_log: Vec::new(),
            })
        }

        fn step(&mut self, which: i32) {
            self.life(LIFE_STEP, which);
        }

        fn life(&mut self, op: u32, which: i32) {
            let x = std::ptr::from_mut(self);
            let mut b: Base = unsafe { std::mem::zeroed() };
            b.c = unsafe { &raw mut (*x).ctx };
            let table = Table {
                ctx: x.cast(),
                call: a4_call,
            };
            let host = ga3_host(unsafe { &raw mut (*x).fake });
            let mut io = A4Io::new();
            (io.i[0], io.f[0]) = (which, DT);
            let r = life(&mut b, &H(&table), &mut CHost(&host), 0, op, &io);
            assert_eq!(r, 0);
        }

        fn direct(&mut self, run: impl FnOnce(&mut Env)) {
            run(&mut Env::new(&self.ctx, &mut self.fake));
        }

        fn push(&mut self, ty: i32, custom_f: f32) {
            self.fix.queue.msgs.push(Msg {
                ty,
                custom_f,
                state: STATE_LAST,
                ..Msg::default()
            });
        }

        fn seen(&self) -> String {
            let f = &self.fix;
            format!(
                "{:?} {:?} {:?} {:?} {:?}",
                [f.cur, f.next, f.prev, f.los_count, f.stuck_door_id],
                [
                    f.can_see,
                    f.detected,
                    f.in_range,
                    f.stuck_at_door,
                    f.pf_moving
                ],
                [
                    f.health,
                    f.last_pos_count,
                    f.look_count,
                    f.wait_time,
                    f.damage_count
                ],
                (f.last_known, &f.queue.msgs, &f.mover),
                self.fake.log,
            )
        }
    }

    #[test]
    fn each_step_runs_exactly_its_own_update() {
        let updates: [(i32, Update); 8] = [
            (e::STEP_MOVER, |x| {
                unsafe { &mut *x.c.mover }.on_update(&params(), DT, x.h);
            }),
            (e::STEP_CAN_SEE, |x| x.update_can_see_player(DT)),
            (e::STEP_DETECTED, |x| x.update_player_detected(|_| true)),
            (e::STEP_IN_RANGE, |x| x.update_player_in_range()),
            (e::STEP_STUCK_DOOR, |x| x.update_check_stuck_at_door(DT)),
            (e::STEP_LAST_POS, |x| x.update_check_last_player_pos(DT)),
            (e::STEP_CHAR_BODY, |x| x.update_char_body(&params())),
            (e::STEP_REGEN, |x| x.update_regen_health(DT)),
        ];
        let untouched = Enemy::new(false).seen();
        for (which, update) in updates {
            let (mut stepped, mut direct) = (Enemy::new(false), Enemy::new(false));
            stepped.step(which);
            direct.direct(update);
            assert_eq!(stepped.seen(), direct.seen(), "step {which}");
            assert_ne!(stepped.seen(), untouched, "step {which}");
            let host_ops: Vec<u32> = stepped.a4_log.iter().map(|l| l.0).collect();
            let expected: &[u32] = match which {
                e::STEP_DETECTED => &[OP_PLAYER_IS_DETECTED],
                e::STEP_MOVER => &[OP_WATER],
                _ => &[],
            };
            assert_eq!(host_ops, expected, "step {which}");
        }
        for foreign in [-1, 0, 8, 11] {
            let mut stepped = Enemy::new(false);
            stepped.step(foreign);
            assert_eq!(stepped.seen(), untouched, "step {foreign}");
            assert!(stepped.a4_log.is_empty(), "step {foreign}");
        }
    }

    #[test]
    fn move_animation_op_only_updates_the_move_state() {
        let mut enemy = Enemy::new(false);
        let mover = enemy.fix.mover;
        enemy.life(LIFE_MOVE_ANIM, 0);
        let expected = MoverState {
            move_state: MOVE_STOPPED,
            ..mover
        };
        assert_eq!(enemy.fix.mover, expected);
        assert!(enemy.a4_log.is_empty());
    }

    #[test]
    fn dead_player_is_never_asked_for_detection() {
        let mut enemy = Enemy::new(false);
        enemy.fake.dead = true;
        enemy.step(e::STEP_DETECTED);
        assert!(enemy.a4_log.is_empty() && !enemy.fix.detected);
    }

    #[test]
    fn refused_state_events_fall_back_to_the_default_section() {
        let mut enemy = Enemy::new(false);
        enemy.push(MSG_TAKE_HIT, 1.0);
        enemy.step(e::STEP_STATE_MACHINE);
        let expected = [
            (OP_STATE_EVENT, 0, EV_ENTER, -1),
            (OP_STATE_EVENT, -1, EV_ENTER, -1),
            (OP_STATE_EVENT, 0, EV_UPDATE, -1),
            (OP_STATE_EVENT, -1, EV_UPDATE, -1),
            (OP_STATE_EVENT, 0, EV_MESSAGE, MSG_TAKE_HIT),
            (OP_STATE_EVENT, -1, EV_MESSAGE, MSG_TAKE_HIT),
        ];
        assert_eq!(enemy.a4_log, expected);
        assert!(enemy.fix.queue.msgs.is_empty());
    }

    #[test]
    fn grunt_events_through_the_host_match_the_direct_handler() {
        let script = [
            (MSG_PLAYER_IN_RANGE, 0.0),
            (MSG_SOUND_HEARD, 0.5),
            (MSG_PLAYER_DETECTED, 0.0),
            (MSG_TIMEOUT, 0.0),
            (MSG_TAKE_HIT, 6.0),
            (MSG_ANIMATION_OVER, 0.0),
            (MSG_PLAYER_UNDETECTED, 0.0),
            (MSG_RESET, 0.0),
        ];
        let (mut hosted, mut direct) = (Enemy::new(true), Enemy::new(true));
        let mut states = Vec::new();
        for (seed, (ty, amount)) in (1u32..).zip(script) {
            for enemy in [&mut hosted, &mut direct] {
                enemy.fake.patrols = 2;
                enemy.push(ty, amount);
            }
            c_srand(seed);
            hosted.step(e::STEP_STATE_MACHINE);
            c_srand(seed);
            direct.direct(|x| {
                let (st, q) = (x.st(), x.c.queue);
                update_state_machine(&st, q, DT, &mut GruntHandler { e: x });
            });
            assert_eq!(hosted.seen(), direct.seen(), "message {ty}");
            states.push(hosted.fix.cur);
        }
        assert!(direct.a4_log.is_empty());
        states.dedup();
        assert!(states.len() > 3, "{states:?}");
    }
}

mod save_tests;
mod water_tests;
