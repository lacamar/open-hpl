use super::a4_enemy::change_sound_state;
use super::a4_state::{Base, H, Io, OP_ANIM_FIND, OP_BODY_EXISTS, OP_MESH_EXISTS};
use super::ctx::{Ctx, g, s};
use super::en1::{self, KIND_LURKER, KIND_PIG, PigSave, Pod};
use super::machine::Msg;
use super::nav::Nav;
use crate::luxsave::a8_props::{get, items, member, put, put_str, str_of};
use crate::system::serialize::lookup;
use std::ffi::{CStr, CString, c_char, c_void};

pub const OP_PATROL_NODE: u32 = 136;
pub const OP_ANIM_NAME: u32 = 137;
pub const OP_PS_EXISTS: u32 = 138;
pub const OP_PS_LOST: u32 = 139;
pub const OP_NODE_ID: u32 = 140;
pub const OP_NODE_FROM_ID: u32 = 141;
pub const OP_SAVE_RESIZE: u32 = 142;
pub const OP_SAVE_PART: u32 = 143;
pub const OP_LOAD_PART: u32 = 144;
pub const OP_PART_COUNT: u32 = 145;
pub const OP_PS_NAME: u32 = 146;
pub const OP_PS_REMOVE: u32 = 147;
pub const OP_ADD_PATROL_NODE: u32 = 148;
pub const OP_NO_PATROL_NODE: u32 = 153;

pub const PART_PATROL: i32 = 0;
pub const PART_PS: i32 = 1;
pub const PART_LIGHTS: i32 = 2;
pub const PART_BILLBOARDS: i32 = 3;
pub const PART_MESSAGES: i32 = 4;
pub const PART_PATH_IDS: i32 = 5;
pub const PART_MESH: i32 = 6;
pub const PART_BODY: i32 = 7;

const LURKER: &[u8] = b"cLuxEnemy_WaterLurker_SaveData";
const HEIGHT: &[u8] = b"mfPlayerDetectionHeight";
const PIG: &[u8] = b"cLuxEnemy_ManPig_SaveData";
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
    pub transform: *mut [f32; 16],
    pub scale: *mut [f32; 3],
    pub disable_triggers: *mut bool,
    pub deaf: *mut bool,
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
    assert!(size_of::<SaveIn>() == 48);
    assert!(size_of::<NavState>() == 56);
};

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Save,
    Load,
}

unsafe fn exchange<T: Copy + Default>(d: Obj, way: Way, fields: &[(&[u8], *mut T)]) {
    for &(name, p) in fields {
        match way {
            Way::Save => unsafe { put(d, ENEMY, name, g(p)) },
            Way::Load => s(p, unsafe { get(d, ENEMY, name) }),
        }
    }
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

fn save_part(h: &H, d: Obj, part: i32, i: usize) {
    let mut io = Io::new();
    io.p[0] = d.cast();
    (io.i[0], io.i[1]) = (part, i as i32);
    h.call(OP_SAVE_PART, &mut io);
}

unsafe fn exchange_properties(b: &mut Base, c: &Ctx, x: &SaveIn, way: Way) {
    let d = x.data;
    unsafe {
        exchange(d, way, &[(b"m_mtxOnLoadTransform", x.transform)]);
        let vectors: [(&[u8], *mut [f32; 3]); 4] = [
            (b"mvOnLoadScale", x.scale),
            (b"mvStartPosition", c.start_position.cast()),
            (b"mvLastKnownPlayerPos", c.last_known.cast()),
            (b"mvTempPos", c.temp_pos.cast()),
        ];
        exchange(d, way, &vectors);
        let flags: [(&[u8], *mut bool); 12] = [
            (b"mbDisabled", c.disabled),
            (b"mbDisableTriggers", x.disable_triggers),
            (b"mbBlind", c.blind),
            (b"mbDeaf", x.deaf),
            (b"mbCausesSanityDecrease", &raw mut b.causes_sanity),
            (b"mbHallucination", &raw mut b.hallucination),
            (b"mbCanSeePlayer", c.can_see),
            (b"mbPlayerDetected", c.detected),
            (b"mbPlayerInRange", c.in_range),
            (b"mbStuckAtDoor", c.stuck_at_door),
            (
                b"mbAnimationIsSpeedDependant",
                &raw mut b.anim_speed_dependant,
            ),
            (
                b"mbUseMoveAnimWhenCurrentIsOver",
                &raw mut b.use_move_anim_when_over,
            ),
        ];
        exchange(d, way, &flags);
        let ints: [(&[u8], *mut i32); 7] = [
            (b"mlCurrentState", c.cur),
            (b"mlNextState", c.next),
            (b"mlPreviousState", c.prev),
            (b"mlPlayerInLOSCount", c.los_count),
            (b"mlStuckDoorID", c.stuck_door_id),
            (b"mlAttackHitCounter", c.attack_hit_counter),
            (b"mlCurrentPatrolNode", c.cur_patrol),
        ];
        exchange(d, way, &ints);
        let floats: [(&[u8], *mut f32); 15] = [
            (b"mfHealth", c.health),
            (b"mfLookForPlayerCount", c.look_count),
            (b"mfCheckAtDoorCount", c.check_door_count),
            (b"mfForwardSpeed", c.forward_speed),
            (b"mfBackwardSpeed", c.backward_speed),
            (b"mfForwardAcc", c.forward_acc),
            (b"mfForwardDeacc", c.forward_deacc),
            (b"mfDarknessGlowAlpha", &raw mut b.glow_alpha),
            (b"mfDarknessGlowAlphaGoal", &raw mut b.glow_goal),
            (b"mfFOVMul", c.fov_mul),
            (b"mfAnimationSpeedMul", &raw mut b.anim_speed_mul),
            (b"mfLastPlayerPosCount", c.last_pos_count),
            (b"mfTempVal", c.temp_val),
            (b"mlTempVal", c.temp_val_l),
            (b"mfDamageCount", c.damage_count),
        ];
        exchange(d, way, &floats);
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
        save_part(h, d, PART_MESH, 0);
    }
    for i in 0..resize(h, d, PART_PS, 0).len() {
        if h.qi(OP_PS_EXISTS, i as i32) == 0 {
            h.qi(OP_PS_LOST, i as i32);
        }
        save_part(h, d, PART_PS, i);
    }
    for list in [PART_LIGHTS, PART_BILLBOARDS] {
        for i in 0..resize(h, d, list, 0).len() {
            save_part(h, d, list, i);
        }
    }
    if h.q(OP_BODY_EXISTS) != 0 {
        save_part(h, d, PART_BODY, 0);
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

pub unsafe fn save(b: &mut Base, c: &Ctx, h: &H, nav: *const Nav, x: &SaveIn) {
    let d = x.data;
    unsafe {
        put_str(d, ENEMY, b"msFileName", bytes(x.file));
        put(d, ENEMY, b"mlSoundState", b.sound_state);
        exchange_properties(b, c, x, Way::Save);
        save_patrol(h, d);
        save_anim_name(b, h, d);
        save_engine_parts(h, d);
        save_messages(c, h, d);
        save_nav(h, nav, d);
        if b.kind == KIND_LURKER {
            put(d, LURKER, HEIGHT, (*h.0.en).height);
        }
        if b.kind == KIND_PIG {
            save_pig(c, &*h.0.en, d);
        }
    }
}

unsafe fn save_pig(c: &Ctx, p: &Pod, d: Obj) {
    let v = p.pig_save();
    unsafe {
        put(d, PIG, b"mbThreatenOnAlert", v.threaten_on_alert);
        put(d, PIG, b"mbFleeFromPlayer", v.flee_from_player);
        put(d, PIG, b"mbAutoDisableAfterFlee", v.auto_disable_after_flee);
        put(d, PIG, b"mbAllowZeroWaitTime", v.allow_zero_wait);
        put(d, PIG, b"mbTeslaTerror", v.tesla_terror);
        put(d, PIG, b"mbTeslaFadeDisabled", v.tesla_fade_disabled);
        put(d, PIG, b"mbTeslaSoundDisabled", v.tesla_sound_disabled);
        put(
            d,
            PIG,
            b"mbTeslaEasyEscapeDisabled",
            v.tesla_easy_escape_disabled,
        );
        put(d, PIG, b"mfLanternSensitivity", v.lantern_sensitivity);
        put(d, PIG, b"mIdleBehavior", v.idle_behavior);
        put(d, PIG, b"mPatrolMoveSpeed", v.patrol_move_speed);
        put(d, PIG, b"mfRunSpeedMul", v.run_speed_mul);
        put(d, PIG, b"mfDamageMul", v.damage_mul);
        put(d, PIG, b"mfHuntPauseTimeMul", v.hunt_pause_time_mul);
        put(d, PIG, b"mlCurrentMoveType", v.current_move_type);
        put(
            d,
            PIG,
            b"mfInLanternLightCount",
            g(p.pig_ctx.in_lantern_count),
        );
        put(d, PIG, b"mlCurrentPose", g(c.pose));
        put(
            d,
            PIG,
            b"mbSkipVisibilityRangeHandicaps",
            g(c.skip_visibility_handicaps),
        );
    }
}

unsafe fn load_pig(c: &Ctx, p: &mut Pod, d: Obj) {
    unsafe {
        p.pig_load(&PigSave {
            threaten_on_alert: get(d, PIG, b"mbThreatenOnAlert"),
            flee_from_player: get(d, PIG, b"mbFleeFromPlayer"),
            auto_disable_after_flee: get(d, PIG, b"mbAutoDisableAfterFlee"),
            allow_zero_wait: get(d, PIG, b"mbAllowZeroWaitTime"),
            tesla_terror: get(d, PIG, b"mbTeslaTerror"),
            tesla_fade_disabled: get(d, PIG, b"mbTeslaFadeDisabled"),
            tesla_sound_disabled: get(d, PIG, b"mbTeslaSoundDisabled"),
            tesla_easy_escape_disabled: get(d, PIG, b"mbTeslaEasyEscapeDisabled"),
            lantern_sensitivity: get(d, PIG, b"mfLanternSensitivity"),
            idle_behavior: get(d, PIG, b"mIdleBehavior"),
            patrol_move_speed: get(d, PIG, b"mPatrolMoveSpeed"),
            run_speed_mul: get(d, PIG, b"mfRunSpeedMul"),
            damage_mul: get(d, PIG, b"mfDamageMul"),
            hunt_pause_time_mul: get(d, PIG, b"mfHuntPauseTimeMul"),
            current_move_type: get(d, PIG, b"mlCurrentMoveType"),
        });
        s(
            p.pig_ctx.in_lantern_count,
            get(d, PIG, b"mfInLanternLightCount"),
        );
        s(c.pose, get(d, PIG, b"mlCurrentPose"));
        s(
            c.skip_visibility_handicaps,
            get(d, PIG, b"mbSkipVisibilityRangeHandicaps"),
        );
    }
}

unsafe fn elements(d: Obj, class: &[u8], name: &[u8], element: &[u8]) -> Vec<Obj> {
    let stride = lookup(element).map_or(0, |c| c.size);
    unsafe { items(d, class, name, stride) }
}

fn load_part(h: &H, d: Obj, part: i32, i: i32, saved: Obj) {
    let mut io = Io::new();
    (io.p[0], io.p[1]) = (d.cast(), saved.cast());
    (io.i[0], io.i[1]) = (part, i);
    h.call(OP_LOAD_PART, &mut io);
}

unsafe fn load_anim(h: &H, d: Obj) -> *mut c_void {
    let name = unsafe { str_of(d, ENEMY, b"msCurrentAnimName") };
    if name.is_empty() {
        return std::ptr::null_mut();
    }
    let name = CString::new(name).unwrap_or_default();
    let mut io = Io::new();
    io.p[0] = name.as_ptr().cast_mut().cast();
    h.call(OP_ANIM_FIND, &mut io);
    io.p[1]
}

unsafe fn load_particle_systems(h: &H, d: Obj) {
    let saved = unsafe { elements(d, ENEMY, b"mvPS", PS) };
    let count = h.qi(OP_PART_COUNT, PART_PS) as usize;
    let mut kept = 0;
    for i in 0..count {
        let mut io = Io::new();
        io.i[0] = kept;
        h.call(OP_PS_NAME, &mut io);
        let name = unsafe { bytes(io.p[1].cast()) };
        let text = |ps: Obj, field| unsafe { str_of(ps, PS, field) };
        let found = saved.iter().find(|&&ps| text(ps, b"msName") == name);
        let live = count - i + kept as usize;
        if let Some(&ps) = found {
            load_part(h, d, PART_PS, kept, ps);
        } else if saved.len() != live
            || saved
                .get(i)
                .is_none_or(|&ps| !text(ps, b"msType").is_empty())
        {
            h.qi(OP_PS_REMOVE, kept);
            continue;
        }
        kept += 1;
    }
}

unsafe fn load_engine_parts(h: &H, d: Obj) {
    let null = std::ptr::null_mut();
    if h.q(OP_MESH_EXISTS) != 0 {
        load_part(h, d, PART_MESH, 0, null);
    }
    for i in 0..h.qi(OP_PART_COUNT, PART_LIGHTS) {
        load_part(h, d, PART_LIGHTS, i, null);
    }
    unsafe { load_particle_systems(h, d) };
    for i in 0..h.qi(OP_PART_COUNT, PART_BILLBOARDS) {
        load_part(h, d, PART_BILLBOARDS, i, null);
    }
    if h.q(OP_BODY_EXISTS) != 0 {
        load_part(h, d, PART_BODY, 0, null);
    }
}

unsafe fn load_messages(c: &Ctx, d: Obj) {
    let saved = unsafe { elements(d, ENEMY, b"mvMessages", MESSAGE) };
    let Some(queue) = (unsafe { c.queue.as_mut() }) else {
        return;
    };
    queue.msgs.extend(saved.into_iter().map(|m| unsafe {
        Msg {
            ty: get(m, MESSAGE, b"mlType"),
            time: get(m, MESSAGE, b"mfTime"),
            count: get(m, MESSAGE, b"mfCount"),
            custom_v: get(m, MESSAGE, b"mvCustomValue"),
            custom_f: 0.0,
            custom_i: 0,
            state: get(m, MESSAGE, b"mlState"),
        }
    }));
}

pub unsafe fn load(b: &mut Base, c: &Ctx, h: &H, nav: *mut Nav, x: &SaveIn) {
    let d = x.data;
    unsafe {
        exchange_properties(b, c, x, Way::Load);
        change_sound_state(b, h, get(d, ENEMY, b"mlSoundState"));
        b.cur_anim = load_anim(h, d);
        load_engine_parts(h, d);
        load_messages(c, d);
        load_nav(nav, d);
        if b.kind == KIND_LURKER {
            (*h.0.en).height = get(d, LURKER, HEIGHT);
        }
        if b.kind == KIND_PIG {
            load_pig(c, &mut *h.0.en, d);
        } else {
            en1::fix_states(c.cur, c.next, c.prev);
        }
    }
}

unsafe fn load_nav(nav: *mut Nav, d: Obj) {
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

fn node_from_id(h: &H, nc: usize, id: i32) -> *mut c_void {
    let mut io = Io::new();
    (io.p[0], io.i[0]) = (nc as *mut c_void, id);
    h.call(OP_NODE_FROM_ID, &mut io);
    io.p[1]
}

unsafe fn setup_patrol(h: &H, nc: usize, d: Obj) {
    for saved in unsafe { elements(d, ENEMY, b"mvPatrolNodes", PATROL) } {
        let id = unsafe { get(saved, PATROL, b"mlNodeId") };
        let node = node_from_id(h, nc, id);
        if node.is_null() {
            h.qi(OP_NO_PATROL_NODE, id);
            continue;
        }
        let anim = unsafe { str_of(saved, PATROL, b"msAnimation") };
        let anim = CString::new(anim).unwrap_or_default();
        let mut io = Io::new();
        (io.p[0], io.p[1]) = (node, anim.as_ptr().cast_mut().cast());
        io.f[0] = unsafe { get(saved, PATROL, b"mfWaitTime") };
        io.i[0] = unsafe { get::<bool>(saved, PATROL, b"mbLoopAnimation") }.into();
        h.call(OP_ADD_PATROL_NODE, &mut io);
    }
}

pub unsafe fn setup(h: &H, nav: *mut Nav, d: Obj) {
    let Some(n) = (unsafe { nav.as_mut() }) else {
        return;
    };
    if n.nc == 0 {
        return;
    }
    unsafe { setup_patrol(h, n.nc, d) };
    let Some(pathfinder) = member(d, ENEMY, b"mPathfinder") else {
        return;
    };
    let ids = unsafe { items(pathfinder, PATHFINDER, b"mvPathNodeIds", size_of::<i32>()) };
    n.path.extend(ids.into_iter().filter_map(|id| {
        let node = node_from_id(h, n.nc, unsafe { id.cast::<i32>().read_unaligned() });
        (!node.is_null()).then_some(node as usize)
    }));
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
