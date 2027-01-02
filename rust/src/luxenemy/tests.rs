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
    use super::super::a4_state::{Base, H, Io as A4Io, OP_MESH_SET_ACTIVE, Table};
    use super::super::en1::{KIND_LURKER, KIND_PIG, Pod};
    use super::super::life::*;
    use super::super::nav;
    use super::*;
    use std::ffi::c_void;

    unsafe extern "C" fn a4_call(ctx: *mut c_void, op: u32, io: *mut A4Io) -> i32 {
        let (r, io) = unsafe { (&mut *ctx.cast::<(Vec<u32>, usize)>(), &mut *io) };
        r.0.push(op);
        io.p[0] = r.1 as *mut c_void;
        io.p[1] = if r.1 == 0 { 0 } else { r.1 + 1 } as *mut c_void;
        0
    }

    fn run(
        b: &mut Base,
        nc: usize,
        (nav_bits, en): (u64, *mut Pod),
        op: u32,
        io: &A4Io,
    ) -> (u64, Vec<u32>) {
        let mut rec = (Vec::new(), nc);
        let mut t = Table::to_host((&raw mut rec).cast(), a4_call);
        (t.nav, t.en) = (nav_bits, en);
        let r = life(b, &H(&t), &mut Fake::new(), op, io);
        (r, rec.0)
    }

    #[test]
    #[rustfmt::skip]
    fn lifecycle_sets_defaults_and_owns_queue_nav_and_pod() {
        let none: *const A4Io = std::ptr::null();
        assert_eq!(unsafe { ohpl_ae_life(std::ptr::null_mut(), none.cast(), LIFE_FREE, none) }, 0);
        for (nc, graph, ops) in [
            (0x40, 0x41, &[OP_NODE_CONTAINER][..]),
            (0, 0, &[OP_NODE_CONTAINER, OP_NO_NODE_CONTAINER]),
        ] {
            let mut f = Fix::new();
            (f.fov_mul, f.can_see, f.pose) = (7.0, true, 2);
            let mut c = f.ctx();
            let mut b: Base = unsafe { std::mem::zeroed() };
            (b.sound_state, b.ambient_count, b.glow_alpha) = (3, 4.0, 0.5);
            (b.glow_update_count, b.ground_ray_count) = (2.0, 6.0);
            (b.cur_anim, b.cur_sound) = (8 as *mut _, 9 as *mut _);
            (b.anim_speed_dependant, b.hallucination) = (true, true);
            let mut io = A4Io::new();
            (io.p[0], io.i[0], io.f[0]) = ((&raw mut c).cast(), KIND_PIG, 9.5);
            let en = run(&mut b, 0, (0, std::ptr::null_mut()), LIFE_NEW, &io).0 as *mut Pod;
            assert!(!c.queue.is_null() && b.cur_anim.is_null() && b.cur_sound.is_null());
            assert_eq!([f.next, f.cur, f.prev, f.pose], [0, STATE_LAST, STATE_LAST, 0]);
            assert_eq!([f.fov_mul, f.forward_speed, f.in_darkness_light_level], [1.0, 1.0, 0.35]);
            assert_eq!([f.crouch_visible_range_mul, b.glow_max_dist, b.hallucination_end_dist], [0.5, 9.5, 3.0]);
            assert_eq!([b.ambient_count, b.glow_alpha, b.glow_update_count, b.ground_ray_count], [0.0; 4]);
            assert_eq!((b.kind, b.sound_state), (2, 0));
            assert_eq!([b.use_animations, b.causes_sanity, b.use_move_anim_when_over, b.align_ground_ray], [true; 4]);
            assert_eq!([b.anim_speed_dependant, b.hallucination, f.can_see], [false; 3]);
            let bits = run(&mut b, 0, (0, en), LIFE_SETUP_AFTER_LOAD, &A4Io::new()).0;
            let own = (bits, en);
            assert!(!nav::ptr(bits).is_null() && !c.mover.is_null());
            assert_eq!(run(&mut b, nc, own, LIFE_AFTER_WORLD_LOAD, &A4Io::new()).1, ops);
            let n = unsafe { &*nav::ptr(bits) };
            assert_eq!((n.nc, n.graph), (nc, graph));
            run(&mut b, 0, own, LIFE_MAP_ENTER, &A4Io::new());
            assert_eq!(f.start_position, [0.0, 0.1, 0.0]);
            run(&mut b, 0, own, LIFE_FREE, &A4Io::new());
            assert!(nav::ptr(bits).is_null() && c.queue.is_null());
        }
    }

    #[test]
    fn lurker_is_invisible_and_causes_no_sanity_loss() {
        let mut f = Fix::new();
        let mut c = f.ctx();
        let mut b: Base = unsafe { std::mem::zeroed() };
        let mut io = A4Io::new();
        (io.p[0], io.i[0]) = ((&raw mut c).cast(), KIND_LURKER);
        let en = run(&mut b, 0, (0, std::ptr::null_mut()), LIFE_NEW, &io).0 as *mut Pod;
        let flags = [
            b.use_animations,
            b.causes_sanity,
            b.causes_sanity_default,
            b.align_ground_ray,
        ];
        assert_eq!(flags, [false; 4]);
        let (bits, ops) = run(&mut b, 0, (0, en), LIFE_SETUP_AFTER_LOAD, &A4Io::new());
        assert_eq!(ops, [OP_MESH_SET_ACTIVE]);
        run(&mut b, 0, (bits, en), LIFE_FREE, &A4Io::new());
    }
}

mod life_op_tests {
    use super::super::a4_state::{
        Base, H, Io as A4Io, OP_ANIM_FADE_OUT, OP_ANIM_SET_LOOP, OP_BODY_SET_FEET,
        OP_ON_RESET_PROPERTIES, Table,
    };
    use super::super::life::*;
    use super::super::nav;
    use super::*;
    use std::ffi::c_void;

    const OLD_ANIM: usize = 0x100;
    const NEW_ANIM: usize = 0x200;

    type Calls = Vec<(u32, i32, f32)>;

    unsafe extern "C" fn record(ctx: *mut c_void, op: u32, io: *mut A4Io) -> i32 {
        let (calls, io) = unsafe { (&mut *ctx.cast::<Calls>(), &mut *io) };
        calls.push((op, io.i[0], io.f[0]));
        io.p[1] = NEW_ANIM as *mut c_void;
        0
    }

    fn run(b: &mut Base, nav_bits: u64, ga3: &mut Fake, op: u32, io: &A4Io) -> Calls {
        let mut calls = Calls::new();
        let mut t = Table::to_host((&raw mut calls).cast(), record);
        t.nav = nav_bits;
        life(b, &H(&t), ga3, op, io);
        calls
    }

    fn base(c: &mut Ctx) -> Base {
        let mut b: Base = unsafe { std::mem::zeroed() };
        b.c = c;
        b
    }

    #[test]
    fn setup_after_load_starts_at_walk_speed() {
        let mut f = Fix::new();
        f.def_forward_speed = [[2.0, 7.0], [9.0, 9.0]];
        let mut c = f.ctx();
        let mut b = base(&mut c);
        let mut calls = Calls::new();
        let t = Table::to_host((&raw mut calls).cast(), record);
        let bits = life(
            &mut b,
            &H(&t),
            &mut Fake::new(),
            LIFE_SETUP_AFTER_LOAD,
            &A4Io::new(),
        );
        assert_eq!(f.forward_speed, 2.0);
        nav::destroy(bits);
    }

    #[test]
    fn play_anim_fades_over_and_sets_loop() {
        let mut f = Fix::new();
        let mut c = f.ctx();
        let mut b = base(&mut c);
        b.use_animations = true;
        b.cur_anim = OLD_ANIM as *mut c_void;
        let mut io = A4Io::new();
        (io.p[0], io.i[0], io.f[0]) = (c"Idle".as_ptr().cast_mut().cast(), 1, 0.7);
        let calls = run(&mut b, 0, &mut Fake::new(), LIFE_PLAY_ANIM, &io);
        assert_eq!(b.cur_anim as usize, NEW_ANIM);
        assert!(calls.contains(&(OP_ANIM_FADE_OUT, 0, 0.7)));
        assert!(
            calls
                .iter()
                .any(|&(op, on, _)| op == OP_ANIM_SET_LOOP && on == 1)
        );
        assert!(b.use_move_anim_when_over && f.mover.override_move);
        assert_eq!((b.anim_speed_mul, b.anim_speed_dependant), (1.0, false));
    }

    #[test]
    fn reset_properties_clears_senses_and_returns_to_start() {
        let mut f = Fix::new();
        (f.detected, f.can_see, f.los_count) = (true, true, 3);
        let mut c = f.ctx();
        let mut b = base(&mut c);
        let calls = run(
            &mut b,
            0,
            &mut Fake::new(),
            LIFE_RESET_PROPERTIES,
            &A4Io::new(),
        );
        assert_eq!((f.detected, f.can_see, f.los_count), (false, false, 0));
        let ops: Vec<u32> = calls.iter().map(|c| c.0).collect();
        assert!(ops.contains(&OP_BODY_SET_FEET) && ops.contains(&OP_ON_RESET_PROPERTIES));
    }

    #[test]
    fn nav_stop_drops_the_path() {
        let mut f = Fix::new();
        let mut c = f.ctx();
        let mut b = base(&mut c);
        let bits = nav::create();
        let n = unsafe { &mut *nav::ptr(bits) };
        (n.moving, n.win.len) = (true, 2);
        n.path.push(1);
        run(&mut b, bits, &mut Fake::new(), LIFE_NAV_STOP, &A4Io::new());
        assert!(!n.moving && n.path.is_empty() && n.win.len == 0);
        nav::destroy(bits);
    }

    #[test]
    fn debug_stats_report_mover_state() {
        let mut f = Fix::new();
        (f.mover.turning, f.mover.turn_goal_angle) = (true, 1.0);
        (f.cfg.turn_min_break_angle, f.cfg.turn_break_mul) = (0.5, 0.25);
        let mut c = f.ctx();
        let mut b = base(&mut c);
        let bits = nav::create();
        unsafe { (*nav::ptr(bits)).mover.stuck_counter = 2.5 };
        let mut ga3 = Fake::new();
        (ga3.vel, ga3.move_speed) = (v3(3.0, 9.0, 4.0), 10.0);
        let mut stats = [0.0f32; 4];
        let mut io = A4Io::new();
        io.p[0] = stats.as_mut_ptr().cast();
        run(&mut b, bits, &mut ga3, LIFE_DEBUG_STATS, &io);
        assert_eq!(stats, [2.5, 5.0, 0.5, 0.75]);
        nav::destroy(bits);
    }
}

mod step_tests {
    use super::super::a4_enemy as e;
    use super::super::a4_state::{Base, H, Io as A4Io, Table};
    use super::super::en1::{self, KIND_LURKER, KIND_PIG, Pod};
    use super::super::life::*;
    use super::super::water::OP_WATER;
    use super::*;
    use std::ffi::c_void;

    type Update = fn(&mut Env);

    const DT: f32 = 1.0 / 60.0;

    struct Enemy {
        fix: Box<Fix>,
        fake: Fake,
        ctx: Ctx,
        kind: i32,
        en: *mut Pod,
        a4_log: Vec<u32>,
    }

    unsafe extern "C" fn a4_call(ctx: *mut c_void, op: u32, _: *mut A4Io) -> i32 {
        unsafe { (*ctx.cast::<Vec<u32>>()).push(op) };
        0
    }

    impl Enemy {
        fn new(kind: i32) -> Box<Self> {
            let mut fix = Fix::new();
            (fix.activation_distance, fix.fov_mul) = (12.0, 1.0);
            (fix.max_regen_health, fix.regen_health_speed) = (120.0, 60.0);
            (fix.forward_speed, fix.backward_speed) = (2.0, 1.0);
            (fix.forward_acc, fix.forward_deacc) = (3.0, 4.0);
            (fix.mover.stuck_counter, fix.stuck_at_door) = (0.05, true);
            (fix.can_see, fix.los_count) = (true, 3);
            (fix.cfg, fix.mover.turning) = (mover_cfg(), true);
            fix.mover.turn_goal_angle = 1.0;
            let mut ctx = fix.ctx();
            let (sanity, lantern, triggers) = Box::leak(Box::new((true, 0.0, false)));
            let en = unsafe { en1::new(kind, &raw mut ctx, sanity, lantern, triggers) };
            ctx = fix.ctx();
            Box::new(Self {
                fix,
                fake: Fake::new(),
                ctx,
                kind,
                en,
                a4_log: Vec::new(),
            })
        }

        fn step(&mut self, which: i32) {
            self.life(LIFE_STEP, which);
        }

        fn life(&mut self, op: u32, which: i32) {
            let mut b: Base = unsafe { std::mem::zeroed() };
            (b.c, b.kind) = (&raw mut self.ctx, self.kind);
            let mut table = Table::to_host((&raw mut self.a4_log).cast(), a4_call);
            table.en = self.en;
            let mut io = A4Io::new();
            (io.i[0], io.f[0]) = (which, DT);
            let r = life(&mut b, &H(&table), &mut self.fake, op, &io);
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
            (e::STEP_DETECTED, |x| {
                x.update_player_detected(grunt::player_is_detected);
            }),
            (e::STEP_IN_RANGE, |x| x.update_player_in_range()),
            (e::STEP_STUCK_DOOR, |x| x.update_check_stuck_at_door(DT)),
            (e::STEP_LAST_POS, |x| x.update_check_last_player_pos(DT)),
            (e::STEP_CHAR_BODY, |x| x.update_char_body(&params())),
            (e::STEP_REGEN, |x| x.update_regen_health(DT)),
        ];
        let untouched = Enemy::new(0).seen();
        for (which, update) in updates {
            let (mut stepped, mut direct) = (Enemy::new(0), Enemy::new(0));
            stepped.step(which);
            direct.direct(update);
            assert_eq!(stepped.seen(), direct.seen(), "step {which}");
            assert_ne!(stepped.seen(), untouched, "step {which}");
            let expected: &[u32] = match which {
                e::STEP_MOVER => &[OP_WATER],
                _ => &[],
            };
            assert_eq!(stepped.a4_log, expected, "step {which}");
        }
        for foreign in [-1, e::STEP_SPECIFIC, 11] {
            let mut stepped = Enemy::new(0);
            stepped.step(foreign);
            assert_eq!(stepped.seen(), untouched, "step {foreign}");
            assert!(stepped.a4_log.is_empty(), "step {foreign}");
        }
    }

    #[test]
    fn move_animation_op_only_updates_the_move_state() {
        let mut enemy = Enemy::new(0);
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
    fn moving_step_follows_the_path() {
        let mut enemy = Enemy::new(0);
        enemy.fake.path = vec![v3(5.0, 0.0, 0.0), v3(0.1, 0.0, 0.0)];
        (enemy.fix.pf_moving, enemy.fake.bv_hit) = (true, true);
        enemy.step(e::STEP_PF);
        assert_eq!(enemy.fake.path, [v3(5.0, 0.0, 0.0)]);
    }

    #[test]
    fn lurker_detects_by_height_and_others_by_sight() {
        for (kind, height, can_see, expected) in [
            (KIND_LURKER, 2.0, false, true),
            (KIND_LURKER, 0.5, true, false),
            (KIND_PIG, 2.0, false, false),
            (0, 2.0, false, false),
        ] {
            let mut enemy = Enemy::new(kind);
            unsafe { (*enemy.en).height = height };
            (enemy.fix.can_see, enemy.fix.detected) = (can_see, false);
            enemy.step(e::STEP_DETECTED);
            let case = format!("kind {kind} height {height}");
            assert_eq!(enemy.fix.detected, expected, "{case}");
        }
    }

    #[test]
    fn dead_player_is_never_detected() {
        let mut enemy = Enemy::new(KIND_LURKER);
        unsafe { (*enemy.en).height = f32::MAX };
        enemy.fake.dead = true;
        enemy.step(e::STEP_DETECTED);
        assert!(!enemy.fix.detected);
    }

    #[test]
    fn state_events_reach_the_handler_of_the_enemy_kind() {
        let after_detection = |kind| {
            let mut enemy = Enemy::new(kind);
            (enemy.fix.cur, enemy.fix.next, enemy.fix.prev) = (2, 2, 2);
            enemy.push(MSG_PLAYER_DETECTED, 0.0);
            enemy.step(e::STEP_STATE_MACHINE);
            (enemy.fix.cur, enemy.fix.next, enemy.fake.log.clone())
        };
        let [grunt, lurker, pig] = [0, KIND_LURKER, KIND_PIG].map(after_detection);
        assert_ne!(grunt, lurker);
        assert_ne!(lurker, pig);
        assert_ne!(grunt, pig);
    }

    #[test]
    fn stepped_grunt_events_match_the_direct_handler() {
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
        let (mut hosted, mut direct) = (Enemy::new(0), Enemy::new(0));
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

mod engine_tests;
mod save_tests;
mod water_tests;
