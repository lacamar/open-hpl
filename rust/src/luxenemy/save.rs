use super::a4_state::{Base, H, Io, OP_BODY_EXISTS, OP_MESH_EXISTS};
use super::ctx::{Ctx, g, gv};
use super::nav::Nav;
use crate::luxsave::a8_props::{get, items, member, put, put_str, str_of};
use crate::math::Vector3f;
use crate::system::serialize::lookup;
use std::ffi::{CStr, c_char, c_void};

pub const OP_PATROL_NODE: u32 = 136;
pub const OP_ANIM_NAME: u32 = 137;
pub const OP_PS_EXISTS: u32 = 138;
pub const OP_PS_LOST: u32 = 139;
pub const OP_NODE_ID: u32 = 140;
pub const OP_NODE_FROM_ID: u32 = 141;
pub const OP_SAVE_RESIZE: u32 = 142;
pub const OP_SAVE_PART: u32 = 143;

pub const PART_PATROL: i32 = 0;
pub const PART_PS: i32 = 1;
pub const PART_LIGHTS: i32 = 2;
pub const PART_BILLBOARDS: i32 = 3;
pub const PART_MESSAGES: i32 = 4;
pub const PART_PATH_IDS: i32 = 5;
pub const PART_MESH: i32 = 6;
pub const PART_BODY: i32 = 7;

const ENEMY: &[u8] = b"iLuxEnemy_SaveData";
const PATROL: &[u8] = b"cLuxEnemyPatrolNode_SaveData";
const MESSAGE: &[u8] = b"cLuxStateMessage_SaveData";
const MOVER: &[u8] = b"cLuxEnemyMover_SaveData";
const PATHFINDER: &[u8] = b"cLuxEnemyPathfinder_SaveData";
const PS: &[u8] = b"cEnginePS_SaveData";

type Obj = *mut u8;

#[repr(C)]
pub struct SaveIn {
    pub data: Obj,
    pub file: *const c_char,
    pub transform: *const [f32; 16],
    pub scale: *const [f32; 3],
    pub disable_triggers: bool,
    pub deaf: bool,
}

#[repr(C)]
pub struct NavState {
    pub turning: bool,
    pub override_move: bool,
    pub moving: bool,
    pub turn_goal_angle: f32,
    pub turn_speed: f32,
    pub turn_break_acc: f32,
    pub stuck_counter: f32,
    pub move_state: i32,
    pub goal: [f32; 3],
    pub path: *const usize,
    pub path_len: usize,
}

const _: () = {
    use std::mem::size_of;
    assert!(size_of::<SaveIn>() == 40);
    assert!(size_of::<NavState>() == 56);
};

unsafe fn put_all<T: Copy>(d: Obj, class: &[u8], fields: &[(&[u8], T)]) {
    fields
        .iter()
        .for_each(|&(name, v)| unsafe { put(d, class, name, v) });
}

fn xyz(v: Vector3f) -> [f32; 3] {
    [v.x, v.y, v.z]
}

unsafe fn bytes<'a>(p: *const c_char) -> &'a [u8] {
    if p.is_null() {
        return &[];
    }
    unsafe { CStr::from_ptr(p) }.to_bytes()
}

fn resize(h: &H, d: Obj, part: i32, n: usize) -> Vec<Obj> {
    let mut io = Io::new();
    io.p[0] = d.cast();
    (io.i[0], io.i[1]) = (part, n as i32);
    let count = h.call(OP_SAVE_RESIZE, &mut io) as usize;
    let (first, stride) = (io.p[1].cast::<u8>(), io.i[2] as usize);
    (0..count).map(|i| first.wrapping_add(i * stride)).collect()
}

fn part(h: &H, d: Obj, part: i32, i: usize) {
    let mut io = Io::new();
    io.p[0] = d.cast();
    (io.i[0], io.i[1]) = (part, i as i32);
    h.call(OP_SAVE_PART, &mut io);
}

unsafe fn save_properties(b: &Base, c: &Ctx, x: &SaveIn) {
    let d = x.data;
    unsafe {
        put_str(d, ENEMY, b"msFileName", bytes(x.file));
        put(d, ENEMY, b"m_mtxOnLoadTransform", *x.transform);
        let vectors: [(&[u8], [f32; 3]); 4] = [
            (b"mvOnLoadScale", *x.scale),
            (b"mvStartPosition", xyz(gv(c.start_position))),
            (b"mvLastKnownPlayerPos", xyz(gv(c.last_known))),
            (b"mvTempPos", xyz(gv(c.temp_pos))),
        ];
        put_all(d, ENEMY, &vectors);
        let flags: [(&[u8], bool); 12] = [
            (b"mbDisabled", g(c.disabled)),
            (b"mbDisableTriggers", x.disable_triggers),
            (b"mbBlind", g(c.blind)),
            (b"mbDeaf", x.deaf),
            (b"mbCausesSanityDecrease", b.causes_sanity),
            (b"mbHallucination", b.hallucination),
            (b"mbCanSeePlayer", g(c.can_see)),
            (b"mbPlayerDetected", g(c.detected)),
            (b"mbPlayerInRange", g(c.in_range)),
            (b"mbStuckAtDoor", g(c.stuck_at_door)),
            (b"mbAnimationIsSpeedDependant", b.anim_speed_dependant),
            (b"mbUseMoveAnimWhenCurrentIsOver", b.use_move_anim_when_over),
        ];
        put_all(d, ENEMY, &flags);
        let ints: [(&[u8], i32); 8] = [
            (b"mlCurrentState", g(c.cur)),
            (b"mlNextState", g(c.next)),
            (b"mlPreviousState", g(c.prev)),
            (b"mlSoundState", b.sound_state),
            (b"mlPlayerInLOSCount", g(c.los_count)),
            (b"mlStuckDoorID", g(c.stuck_door_id)),
            (b"mlAttackHitCounter", g(c.attack_hit_counter)),
            (b"mlCurrentPatrolNode", g(c.cur_patrol)),
        ];
        put_all(d, ENEMY, &ints);
        let floats: [(&[u8], f32); 15] = [
            (b"mfHealth", g(c.health)),
            (b"mfLookForPlayerCount", g(c.look_count)),
            (b"mfCheckAtDoorCount", g(c.check_door_count)),
            (b"mfForwardSpeed", g(c.forward_speed)),
            (b"mfBackwardSpeed", g(c.backward_speed)),
            (b"mfForwardAcc", g(c.forward_acc)),
            (b"mfForwardDeacc", g(c.forward_deacc)),
            (b"mfDarknessGlowAlpha", b.glow_alpha),
            (b"mfDarknessGlowAlphaGoal", b.glow_goal),
            (b"mfFOVMul", g(c.fov_mul)),
            (b"mfAnimationSpeedMul", b.anim_speed_mul),
            (b"mfLastPlayerPosCount", g(c.last_pos_count)),
            (b"mfTempVal", g(c.temp_val)),
            (b"mlTempVal", g(c.temp_val_l)),
            (b"mfDamageCount", g(c.damage_count)),
        ];
        put_all(d, ENEMY, &floats);
    }
}

unsafe fn save_patrol(h: &H, d: Obj) {
    for (i, node) in (0..).zip(resize(h, d, PART_PATROL, 0)) {
        let mut io = Io::new();
        io.i[0] = i;
        h.call(OP_PATROL_NODE, &mut io);
        unsafe {
            put(node, PATROL, b"mlNodeId", io.i[1]);
            put(node, PATROL, b"mfWaitTime", io.f[0]);
            put_str(node, PATROL, b"msAnimation", bytes(io.p[1].cast()));
            put(node, PATROL, b"mbLoopAnimation", io.i[2] != 0);
        }
    }
}

unsafe fn save_anim_name(b: &Base, h: &H, d: Obj) {
    let mut io = Io::new();
    io.p[0] = b.cur_anim;
    if !b.cur_anim.is_null() {
        h.call(OP_ANIM_NAME, &mut io);
    }
    unsafe { put_str(d, ENEMY, b"msCurrentAnimName", bytes(io.p[1].cast())) };
}

fn save_engine_parts(h: &H, d: Obj) {
    if h.q(OP_MESH_EXISTS) != 0 {
        part(h, d, PART_MESH, 0);
    }
    for i in 0..resize(h, d, PART_PS, 0).len() {
        if h.qi(OP_PS_EXISTS, i as i32) == 0 {
            h.qi(OP_PS_LOST, i as i32);
        }
        part(h, d, PART_PS, i);
    }
    for list in [PART_LIGHTS, PART_BILLBOARDS] {
        for i in 0..resize(h, d, list, 0).len() {
            part(h, d, list, i);
        }
    }
    if h.q(OP_BODY_EXISTS) != 0 {
        part(h, d, PART_BODY, 0);
    }
}

unsafe fn save_messages(c: &Ctx, h: &H, d: Obj) {
    let Some(queue) = (unsafe { c.queue.as_ref() }) else {
        return;
    };
    let slots = resize(h, d, PART_MESSAGES, queue.msgs.len());
    for (saved, m) in slots.into_iter().zip(&queue.msgs) {
        unsafe {
            put(saved, MESSAGE, b"mlType", m.ty);
            put(saved, MESSAGE, b"mfTime", m.time);
            put(saved, MESSAGE, b"mfCount", m.count);
            put(saved, MESSAGE, b"mvCustomValue", m.custom_v);
            put(saved, MESSAGE, b"mfCustomValue", 0.0_f32);
            put(saved, MESSAGE, b"mlCustomValue", 0_i32);
            put(saved, MESSAGE, b"mlState", m.state);
        }
    }
}

unsafe fn save_nav(h: &H, nav: *const Nav, d: Obj) {
    let (Some(n), Some(mover), Some(pathfinder)) = (
        unsafe { nav.as_ref() },
        member(d, ENEMY, b"mMover"),
        member(d, ENEMY, b"mPathfinder"),
    ) else {
        return;
    };
    let m = &n.mover;
    unsafe {
        put(mover, MOVER, b"mbTurning", m.turning);
        put(mover, MOVER, b"mfTurnGoalAngle", m.turn_goal_angle);
        put(mover, MOVER, b"mfTurnSpeed", m.turn_speed);
        put(mover, MOVER, b"mfTurnBreakAcc", m.turn_break_acc);
        put(mover, MOVER, b"mfStuckCounter", m.stuck_counter);
        put(mover, MOVER, b"mlMoveState", m.move_state);
        put(mover, MOVER, b"mbOverideMoveState", m.override_move);
        put(pathfinder, PATHFINDER, b"mbMoving", n.moving);
        put(pathfinder, PATHFINDER, b"mvMoveGoalPos", n.goal);
    }
    let ids = resize(h, d, PART_PATH_IDS, n.path.len());
    for (id, &node) in ids.into_iter().zip(&n.path) {
        let v = h.qp(OP_NODE_ID, node as *mut c_void);
        unsafe { id.cast::<i32>().write_unaligned(v) };
    }
}

pub unsafe fn save(b: &Base, c: &Ctx, h: &H, nav: *const Nav, x: &SaveIn) {
    let d = x.data;
    unsafe {
        save_properties(b, c, x);
        save_patrol(h, d);
        save_anim_name(b, h, d);
        save_engine_parts(h, d);
        save_messages(c, h, d);
        save_nav(h, nav, d);
    }
}

pub unsafe fn load_nav(nav: *mut Nav, d: Obj) {
    let (Some(n), Some(mover), Some(pathfinder)) = (
        unsafe { nav.as_mut() },
        member(d, ENEMY, b"mMover"),
        member(d, ENEMY, b"mPathfinder"),
    ) else {
        return;
    };
    let m = &mut n.mover;
    unsafe {
        m.turning = get(mover, MOVER, b"mbTurning");
        m.turn_goal_angle = get(mover, MOVER, b"mfTurnGoalAngle");
        m.turn_speed = get(mover, MOVER, b"mfTurnSpeed");
        m.turn_break_acc = get(mover, MOVER, b"mfTurnBreakAcc");
        m.stuck_counter = get(mover, MOVER, b"mfStuckCounter");
        m.move_state = get(mover, MOVER, b"mlMoveState");
        m.override_move = get(mover, MOVER, b"mbOverideMoveState");
        n.moving = get(pathfinder, PATHFINDER, b"mbMoving");
        n.goal = get(pathfinder, PATHFINDER, b"mvMoveGoalPos");
    }
}

pub unsafe fn setup_nav(h: &H, nav: *mut Nav, d: Obj) {
    let (Some(n), Some(pathfinder)) = (unsafe { nav.as_mut() }, member(d, ENEMY, b"mPathfinder"))
    else {
        return;
    };
    if n.nc == 0 {
        return;
    }
    let ids = unsafe { items(pathfinder, PATHFINDER, b"mvPathNodeIds", size_of::<i32>()) };
    n.path.extend(ids.into_iter().filter_map(|id| {
        let mut io = Io::new();
        io.p[0] = n.nc as *mut c_void;
        io.i[0] = unsafe { id.cast::<i32>().read_unaligned() };
        h.call(OP_NODE_FROM_ID, &mut io);
        (!io.p[1].is_null()).then_some(io.p[1] as usize)
    }));
}

pub unsafe fn saved_ps(d: Obj, name: *const c_char) -> u64 {
    let (name, stride) = (unsafe { bytes(name) }, lookup(PS).map_or(0, |c| c.size));
    unsafe { items(d, ENEMY, b"mvPS", stride) }
        .into_iter()
        .find(|&ps| unsafe { str_of(ps, PS, b"msName") } == name)
        .map_or(0, |ps| ps as u64)
}

pub unsafe fn nav_state(nav: *const Nav, out: *mut NavState) {
    if let Some(n) = unsafe { nav.as_ref() } {
        let m = &n.mover;
        unsafe {
            out.write(NavState {
                turning: m.turning,
                override_move: m.override_move,
                moving: n.moving,
                turn_goal_angle: m.turn_goal_angle,
                turn_speed: m.turn_speed,
                turn_break_acc: m.turn_break_acc,
                stuck_counter: m.stuck_counter,
                move_state: m.move_state,
                goal: n.goal,
                path: n.path.as_ptr(),
                path_len: n.path.len(),
            });
        }
    }
}
