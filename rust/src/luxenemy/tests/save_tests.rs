use super::super::a4_state::{
    Base, H, Io as A4Io, OP_ANIM_FIND, OP_BODY_EXISTS, OP_GA3, OP_MESH_EXISTS, OP_MESH_SET_ACTIVE,
    OP_RAND_RECT, Table,
};
use super::super::en1::{self, KIND_LURKER, KIND_PIG, PigSave, Pod};
use super::super::engine::OP_GAME;
use super::super::life::*;
use super::super::nav::{self, Nav};
use super::super::save::*;
use super::*;
use crate::luxsave::a8_props::{get, member, put, put_str, str_of};
use crate::luxsave::{a8_table, layout, layout_gcc};
use crate::system::serialize::{Class, CreateFn, Field, register};
use std::ffi::{CStr, c_void};
use std::sync::Arc;

const ENEMY: &[u8] = b"iLuxEnemy_SaveData";
const UNTOUCHED: u64 = 0xEEEE_EEEE_EEEE_EEEE;

fn size_of_class(name: &[u8]) -> usize {
    layout::size(name)
        .or_else(|| layout_gcc::size(name))
        .expect("known size")
}

const PIG_SAVE: usize = 0x71;
const LURKER_SAVE: usize = 0x72;
const GRUNT_SAVE: usize = 0x73;

unsafe extern "C" fn made<const A: usize>() -> *mut u8 {
    A as *mut u8
}

fn creator(name: &[u8]) -> Option<CreateFn> {
    match name {
        b"cLuxEnemy_ManPig_SaveData" => Some(made::<PIG_SAVE>),
        b"cLuxEnemy_WaterLurker_SaveData" => Some(made::<LURKER_SAVE>),
        b"cLuxEnemy_Grunt_SaveData" => Some(made::<GRUNT_SAVE>),
        _ => None,
    }
}

fn reg(name: &[u8]) {
    let table = a8_table::layout_table(name).expect("known class");
    let fields = table.iter().take_while(|f| !f.name.is_null()).map(|f| {
        Arc::new(Field {
            name: unsafe { CStr::from_ptr(f.name) }.to_bytes().to_vec(),
            class_name: unsafe { CStr::from_ptr(f.class_name) }.to_bytes().to_vec(),
            offset: f.offset,
            size: f.size,
            ty: f.ty,
            main: f.main,
            array_size: f.array_size,
        })
    });
    register(Class {
        name: name.to_vec(),
        parent: Vec::new(),
        fields: fields.collect(),
        size: size_of_class(name),
        create: creator(name),
    });
}

struct Rig {
    counts: [usize; 4],
    lists: Vec<Vec<u64>>,
    log: Vec<String>,
    present: bool,
    systems: Vec<&'static CStr>,
    saved_systems: (usize, usize),
    en: *mut Pod,
}

const FOUND_ANIM: usize = 0x90;

fn text(p: *mut c_void) -> &'static str {
    unsafe { CStr::from_ptr(p.cast_const().cast()) }
        .to_str()
        .expect("ascii")
}

unsafe extern "C" fn a4_call(ctx: *mut c_void, op: u32, io: *mut A4Io) -> i32 {
    let (r, io) = unsafe { (&mut *ctx.cast::<Rig>(), &mut *io) };
    let i = io.i;
    match op {
        OP_MESH_EXISTS | OP_BODY_EXISTS => return r.present.into(),
        OP_PATROL_NODE => {
            (io.i[1], io.i[2], io.f[0]) = (70 + i[0], i[0], 1.5);
            io.p[1] = c"Sit".as_ptr().cast_mut().cast();
        }
        OP_GAME => return 0,
        OP_ANIM_NAME => io.p[1] = c"Walk".as_ptr().cast_mut().cast(),
        OP_PS_EXISTS => return i32::from(i[0] != 1),
        OP_NODE_ID => return io.p[0] as usize as i32 + 1000,
        OP_NODE_FROM_ID if i[0] != 1002 => {
            assert_eq!(io.p[0] as usize, 0x40);
            io.p[1] = (i[0] - 1000) as usize as *mut c_void;
        }
        OP_SAVE_RESIZE => {
            let stride = match i[0] {
                PART_PATROL => 56,
                PART_MESSAGES => 48,
                PART_PATH_IDS => 4,
                _ => 8,
            };
            let n = r.counts.get(i[0] as usize).map_or(i[1] as usize, |&n| n);
            let list = &mut r.lists[i[0] as usize];
            *list = vec![0; (n * stride).div_ceil(8)];
            io.p[1] = list.as_mut_ptr().cast();
            io.i[2] = stride as i32;
            return n as i32;
        }
        OP_SAVE_PART => r.log.push(format!("part {} {}", i[0], i[1])),
        OP_ANIM_FIND => {
            r.log.push(format!("find {}", text(io.p[0])));
            io.p[1] = FOUND_ANIM as *mut c_void;
        }
        OP_PART_COUNT if i[0] == PART_PS => return r.systems.len() as i32,
        OP_PART_COUNT => return r.counts[i[0] as usize] as i32,
        OP_PS_NAME => {
            io.p[1] = r.systems[i[0] as usize].as_ptr().cast_mut().cast();
        }
        OP_PS_REMOVE => {
            r.systems.remove(i[0] as usize);
            r.log.push(format!("remove {}", i[0]));
        }
        OP_LOAD_PART if i[0] == PART_PS => {
            let (first, stride) = r.saved_systems;
            let from = (io.p[1] as usize - first) / stride;
            r.log.push(format!("load ps {} from {from}", i[1]));
        }
        OP_LOAD_PART => r.log.push(format!("load {} {}", i[0], i[1])),
        OP_ADD_PATROL_NODE => r.log.push(format!(
            "patrol {} {} {} {}",
            io.p[0] as usize,
            text(io.p[1]),
            io.f[0],
            i[0]
        )),
        _ => r.log.push(format!("op {op} {}", i[0])),
    }
    0
}

impl Rig {
    fn new(present: bool) -> Self {
        Self {
            counts: [2, 2, 1, 1],
            lists: vec![Vec::new(); 6],
            log: Vec::new(),
            present,
            systems: Vec::new(),
            saved_systems: (0, 1),
            en: std::ptr::null_mut(),
        }
    }

    fn run(&mut self, b: &mut Base, nav: u64, op: u32, p: [*mut c_void; 2]) -> u64 {
        let mut table = Table::to_host(std::ptr::from_mut(self).cast(), a4_call);
        (table.nav, table.en) = (nav, self.en);
        let mut io = A4Io::new();
        (io.p[0], io.p[1], io.i[0]) = (p[0], p[1], 1);
        life(b, &H(&table), &mut Fake::new(), op, &io)
    }

    fn element(&mut self, part: i32, i: usize, stride: usize) -> *mut u8 {
        let list = self.lists[part as usize].as_mut_ptr().cast::<u8>();
        list.wrapping_add(i * stride)
    }
}

fn setup() -> (Box<Fix>, Base, u64) {
    for c in [
        ENEMY,
        b"cLuxEnemyMover_SaveData",
        b"cLuxEnemyPathfinder_SaveData",
        b"cLuxEnemyPatrolNode_SaveData",
        b"cLuxStateMessage_SaveData",
        b"cEnginePS_SaveData",
    ] {
        reg(c);
    }
    let mut f = Fix::new();
    (f.cur, f.next, f.prev) = (3, 9, 5);
    (f.look_count, f.los_count, f.check_door_count) = (0.25, 7, 0.75);
    (f.can_see, f.stuck_at_door, f.stuck_door_id) = (true, true, 44);
    (f.forward_speed, f.backward_speed) = (2.0, 1.25);
    (f.forward_acc, f.forward_deacc) = (3.0, 4.0);
    (f.temp_val, f.temp_val_l, f.damage_count) = (8.5, 9.5, 10.5);
    (f.last_known, f.last_pos_count) = ([1.0, 2.0, 3.0], 11.5);
    (f.start_position, f.temp_pos) = ([4.0, 5.0, 6.0], [7.0, 8.0, 9.0]);
    (f.cur_patrol, f.attack_hit_counter, f.health) = (12, 13, 55.0);
    let mut b: Base = unsafe { std::mem::zeroed() };
    (b.sound_state, b.glow_alpha, b.glow_goal) = (2, 0.5, 0.625);
    (b.anim_speed_mul, b.causes_sanity, b.hallucination) = (1.75, true, true);
    let bits = nav::create();
    let n = unsafe { &mut *nav::ptr(bits) };
    (n.moving, n.goal, n.path) = (true, [0.5, 1.5, 2.5], vec![1, 2, 3]);
    (n.mover.turning, n.mover.turn_goal_angle, n.mover.turn_speed) = (true, 0.1, 0.2);
    (n.mover.turn_break_acc, n.mover.stuck_counter) = (0.3, 0.4);
    (n.mover.move_state, n.mover.override_move) = (3, true);
    (f, b, bits)
}

#[derive(Clone, Debug, PartialEq)]
struct Shell {
    transform: [f32; 16],
    scale: [f32; 3],
    disable_triggers: bool,
    deaf: bool,
}

impl Shell {
    fn new(transform: [f32; 16], scale: [f32; 3]) -> Self {
        Self {
            transform,
            scale,
            disable_triggers: true,
            deaf: false,
        }
    }

    fn view(&mut self, d: *mut u8) -> SaveIn {
        SaveIn {
            data: d,
            file: c"grunt.ent".as_ptr(),
            transform: &raw mut self.transform,
            scale: &raw mut self.scale,
            disable_triggers: &raw mut self.disable_triggers,
            deaf: &raw mut self.deaf,
        }
    }
}

unsafe fn point_list(d: *mut u8, class: &[u8], name: &[u8], first: usize, bytes: usize) {
    let end = first + bytes;
    let list = member(d, class, name).expect("registered");
    unsafe {
        list.cast::<[usize; 4]>()
            .write_unaligned([0, first, end, end]);
    }
}

#[test]
fn save_writes_every_serialized_member_and_hands_engine_parts_to_the_host() {
    let (mut f, mut b, bits) = setup();
    for (ty, custom_f) in [(9, 1.0), (13, 2.0)] {
        f.queue.msgs.push(Msg {
            ty,
            time: 0.5,
            count: 0.25,
            custom_v: [1.0, 2.0, 3.0],
            custom_f,
            custom_i: 6,
            state: 4,
        });
    }
    let mut c = f.ctx();
    b.c = &raw mut c;
    b.cur_anim = 8 as *mut c_void;
    let mut data = [UNTOUCHED; 1072 / 8];
    let d = data.as_mut_ptr().cast::<u8>();
    let transform = std::array::from_fn(|i| i as f32);
    let mut shell = Shell::new(transform, [1.0, 2.0, 0.5]);
    let mut x = shell.view(d);
    let mut r = Rig::new(true);
    r.run(
        &mut b,
        bits,
        LIFE_SAVE,
        [(&raw mut x).cast(), std::ptr::null_mut()],
    );

    let bytes = unsafe { std::slice::from_raw_parts(d, 1072) };
    let untouched: Vec<_> = a8_table::find(ENEMY)
        .expect("known class")
        .fields
        .iter()
        .filter(|f| {
            let (at, n) = layout_gcc::field(ENEMY, f.name.to_bytes()).expect("known field");
            bytes[at..at + n].iter().all(|&v| v == 0xEE)
        })
        .map(|f| f.name.to_str().expect("ascii"))
        .collect();
    assert_eq!(
        untouched,
        [
            "mvPatrolNodes",
            "mMeshEntity",
            "mvPS",
            "mvBeams",
            "mvLights",
            "mvBillboards",
            "mvMessages",
            "mCharBody"
        ]
    );
    let text = |n: &[u8]| unsafe { str_of(d, ENEMY, n) };
    let int = |n: &[u8]| unsafe { get::<i32>(d, ENEMY, n) };
    let real = |n: &[u8]| unsafe { get::<f32>(d, ENEMY, n) };
    let vec3 = |n: &[u8]| unsafe { get::<[f32; 3]>(d, ENEMY, n) };
    let flag = |n: &[u8]| unsafe { get::<u8>(d, ENEMY, n) } == 1;
    assert_eq!(text(b"msFileName"), b"grunt.ent");
    assert_eq!(text(b"msCurrentAnimName"), b"Walk");
    assert_eq!(
        unsafe { get::<[f32; 16]>(d, ENEMY, b"m_mtxOnLoadTransform") },
        transform
    );
    assert_eq!(
        [
            &b"mvOnLoadScale"[..],
            b"mvStartPosition",
            b"mvLastKnownPlayerPos",
            b"mvTempPos"
        ]
        .map(vec3),
        [
            [1.0, 2.0, 0.5],
            [4.0, 5.0, 6.0],
            [1.0, 2.0, 3.0],
            [7.0, 8.0, 9.0]
        ]
    );
    assert_eq!(
        [
            &b"mlCurrentState"[..],
            b"mlNextState",
            b"mlPreviousState",
            b"mlSoundState"
        ]
        .map(int),
        [3, 9, 5, 2]
    );
    assert_eq!(
        [
            &b"mlPlayerInLOSCount"[..],
            b"mlStuckDoorID",
            b"mlAttackHitCounter",
            b"mlCurrentPatrolNode"
        ]
        .map(int),
        [7, 44, 13, 12]
    );
    assert_eq!(
        [
            &b"mfHealth"[..],
            b"mfLookForPlayerCount",
            b"mfCheckAtDoorCount",
            b"mfForwardSpeed",
            b"mfBackwardSpeed",
            b"mfForwardAcc",
            b"mfForwardDeacc",
            b"mfDarknessGlowAlpha",
            b"mfDarknessGlowAlphaGoal",
            b"mfFOVMul",
            b"mfAnimationSpeedMul",
            b"mfLastPlayerPosCount",
            b"mfTempVal",
            b"mlTempVal",
            b"mfDamageCount",
        ]
        .map(real),
        [
            55.0, 0.25, 0.75, 2.0, 1.25, 3.0, 4.0, 0.5, 0.625, 1.0, 1.75, 11.5, 8.5, 9.5, 10.5
        ]
    );
    assert_eq!(
        [
            &b"mbDisabled"[..],
            b"mbDisableTriggers",
            b"mbBlind",
            b"mbDeaf",
            b"mbCausesSanityDecrease",
            b"mbHallucination",
            b"mbCanSeePlayer",
            b"mbPlayerDetected",
            b"mbPlayerInRange",
            b"mbStuckAtDoor",
            b"mbAnimationIsSpeedDependant",
            b"mbUseMoveAnimWhenCurrentIsOver",
        ]
        .map(flag),
        [
            false, true, false, false, true, true, true, false, false, true, false, false
        ]
    );

    let node = r.element(PART_PATROL, 1, 56);
    let class = b"cLuxEnemyPatrolNode_SaveData";
    unsafe {
        assert_eq!(get::<i32>(node, class, b"mlNodeId"), 71);
        assert_eq!(get::<f32>(node, class, b"mfWaitTime"), 1.5);
        assert_eq!(str_of(node, class, b"msAnimation"), b"Sit");
        assert_eq!(get::<u8>(node, class, b"mbLoopAnimation"), 1);
    }
    let msg = r.element(PART_MESSAGES, 1, 48);
    let class = b"cLuxStateMessage_SaveData";
    unsafe {
        assert_eq!(
            [&b"mlType"[..], b"mlState", b"mlCustomValue"].map(|n| get::<i32>(msg, class, n)),
            [13, 4, 0]
        );
        assert_eq!(
            [&b"mfTime"[..], b"mfCount", b"mfCustomValue"].map(|n| get::<f32>(msg, class, n)),
            [0.5, 0.25, 0.0]
        );
        assert_eq!(
            get::<[f32; 3]>(msg, class, b"mvCustomValue"),
            [1.0, 2.0, 3.0]
        );
    }
    let ids = r.element(PART_PATH_IDS, 0, 4).cast::<i32>();
    assert_eq!(
        unsafe { std::slice::from_raw_parts(ids, 3) },
        [1001, 1002, 1003]
    );
    assert_eq!(
        r.log,
        [
            "part 6 0",
            "part 1 0",
            &format!("op {OP_PS_LOST} 1"),
            "part 1 1",
            "part 2 0",
            "part 3 0",
            "part 7 0"
        ]
    );
    nav::destroy(bits);
}

#[test]
fn save_without_mesh_body_or_animation_skips_their_parts() {
    let (mut f, mut b, bits) = setup();
    let mut c = f.ctx();
    b.c = &raw mut c;
    let mut data = [UNTOUCHED; 1072 / 8];
    let d = data.as_mut_ptr().cast::<u8>();
    let mut shell = Shell::new([0.0; 16], [1.0; 3]);
    let mut x = shell.view(d);
    let mut r = Rig::new(false);
    r.counts = [0; 4];
    r.run(
        &mut b,
        bits,
        LIFE_SAVE,
        [(&raw mut x).cast(), std::ptr::null_mut()],
    );
    assert_eq!(unsafe { str_of(d, ENEMY, b"msCurrentAnimName") }, b"");
    assert!(r.log.is_empty(), "{:?}", r.log);
    nav::destroy(bits);
}

fn nav_values(n: &Nav) -> (bool, [f32; 4], i32, bool, bool, [f32; 3]) {
    let m = &n.mover;
    let reals = [
        m.turn_goal_angle,
        m.turn_speed,
        m.turn_break_acc,
        m.stuck_counter,
    ];
    (
        m.turning,
        reals,
        m.move_state,
        m.override_move,
        n.moving,
        n.goal,
    )
}

#[test]
fn nav_survives_a_save_and_load_and_drops_unknown_path_nodes() {
    let (mut f, mut b, bits) = setup();
    let mut c = f.ctx();
    b.c = &raw mut c;
    let mut data = [UNTOUCHED; 1072 / 8];
    let d = data.as_mut_ptr().cast::<u8>();
    let mut shell = Shell::new([0.0; 16], [1.0; 3]);
    let mut x = shell.view(d);
    let mut r = Rig::new(false);
    let null = std::ptr::null_mut();
    r.run(&mut b, bits, LIFE_SAVE, [(&raw mut x).cast(), null]);

    let ids = r.element(PART_PATH_IDS, 0, 4) as usize;
    let pathfinder = member(d, ENEMY, b"mPathfinder").expect("registered");
    let class = b"cLuxEnemyPathfinder_SaveData";
    unsafe {
        point_list(pathfinder, class, b"mvPathNodeIds", ids, 12);
        point_list(d, ENEMY, b"mvPatrolNodes", 0, 0);
        point_list(d, ENEMY, b"mvPS", 0, 0);
        point_list(d, ENEMY, b"mvMessages", 0, 0);
    }

    let loaded = nav::create();
    r.run(&mut b, loaded, LIFE_LOAD, [(&raw mut x).cast(), null]);
    r.run(&mut b, loaded, LIFE_SETUP_SAVE, [d.cast(), null]);
    let (from, to) = unsafe { (&*nav::ptr(bits), &mut *nav::ptr(loaded)) };
    assert_eq!(nav_values(from), nav_values(to));
    assert!(to.path.is_empty());
    to.nc = 0x40;
    r.run(&mut b, loaded, LIFE_SETUP_SAVE, [d.cast(), null]);
    assert_eq!(unsafe { &(*nav::ptr(loaded)).path }, &[1, 3]);
    assert_eq!(r.run(&mut b, loaded, LIFE_NODE_CONTAINER, [null; 2]), 0x40);

    let mut state: NavState = unsafe { std::mem::zeroed() };
    r.run(
        &mut b,
        loaded,
        LIFE_NAV_STATE,
        [(&raw mut state).cast(), null],
    );
    assert_eq!(
        (state.turning, state.override_move, state.moving),
        (true, true, true)
    );
    assert_eq!(
        [
            state.turn_goal_angle,
            state.turn_speed,
            state.turn_break_acc,
            state.stuck_counter
        ],
        [0.1, 0.2, 0.3, 0.4]
    );
    assert_eq!(
        (state.move_state, state.goal, state.path_len),
        (3, [0.5, 1.5, 2.5], 2)
    );
    assert_eq!(unsafe { *state.path.add(1) }, 3);
    nav::destroy(bits);
    nav::destroy(loaded);
}

#[test]
fn load_restores_what_save_wrote() {
    let (mut f, mut b, bits) = setup();
    let msg = Msg {
        ty: 13,
        time: 0.5,
        count: 0.25,
        custom_v: [1.0, 2.0, 3.0],
        custom_f: 7.0,
        custom_i: 6,
        state: 4,
    };
    f.queue.msgs.push(msg);
    let mut c = f.ctx();
    b.c = &raw mut c;
    b.cur_anim = 8 as *mut c_void;
    let mut data = [UNTOUCHED; 1072 / 8];
    let d = data.as_mut_ptr().cast::<u8>();
    let mut shell = Shell::new(std::array::from_fn(|i| i as f32), [1.0, 2.0, 0.5]);
    let mut x = shell.view(d);
    let mut r = Rig::new(true);
    let null = std::ptr::null_mut();
    r.run(&mut b, bits, LIFE_SAVE, [(&raw mut x).cast(), null]);
    let first = r.element(PART_MESSAGES, 0, 48) as usize;
    unsafe {
        point_list(d, ENEMY, b"mvMessages", first, 48);
        point_list(d, ENEMY, b"mvPS", 0, 0);
    }

    let mut g = Fix::new();
    g.blind = true;
    let mut gc = g.ctx();
    let mut loaded: Base = unsafe { std::mem::zeroed() };
    loaded.c = &raw mut gc;
    let mut empty = Shell::new([0.0; 16], [0.0; 3]);
    (empty.disable_triggers, empty.deaf) = (false, true);
    let mut x = empty.view(d);
    let mut r = Rig::new(true);
    r.counts = [0, 0, 2, 1];
    let nav = nav::create();
    r.run(&mut loaded, nav, LIFE_LOAD, [(&raw mut x).cast(), null]);

    assert_eq!(empty, shell);
    let state = |f: &Fix| {
        (
            [f.cur, f.next, f.prev, f.los_count, f.stuck_door_id],
            [f.cur_patrol, f.attack_hit_counter],
            [f.disabled, f.blind, f.can_see, f.detected, f.in_range],
            f.stuck_at_door,
            [f.health, f.look_count, f.check_door_count, f.fov_mul],
            [f.forward_speed, f.backward_speed],
            [f.forward_acc, f.forward_deacc, f.last_pos_count],
            [f.temp_val, f.temp_val_l, f.damage_count],
            [f.start_position, f.last_known, f.temp_pos],
        )
    };
    assert_eq!(state(&g), state(&f));
    let base = |b: &Base| {
        (
            [b.glow_alpha, b.glow_goal, b.anim_speed_mul],
            [b.causes_sanity, b.hallucination, b.anim_speed_dependant],
            (b.use_move_anim_when_over, b.sound_state),
        )
    };
    assert_eq!(base(&loaded), base(&b));
    assert_eq!(loaded.cur_anim as usize, FOUND_ANIM);
    let restored = Msg {
        custom_f: 0.0,
        custom_i: 0,
        ..msg
    };
    assert_eq!(g.queue.msgs, [restored]);
    let (from, to) = unsafe { (&*nav::ptr(bits), &*nav::ptr(nav)) };
    assert_eq!(nav_values(from), nav_values(to));
    let expected = [
        &format!("op {OP_RAND_RECT} 0"),
        "find Walk",
        "load 6 0",
        "load 2 0",
        "load 2 1",
        "load 3 0",
        "load 7 0",
    ];
    assert_eq!(r.log, expected);

    unsafe { put_str(d, ENEMY, b"msCurrentAnimName", b"") };
    let mut r = Rig::new(false);
    r.counts = [0; 4];
    r.run(&mut loaded, nav, LIFE_LOAD, [(&raw mut x).cast(), null]);
    assert!(loaded.cur_anim.is_null());
    assert!(r.log.is_empty(), "{:?}", r.log);
    nav::destroy(bits);
    nav::destroy(nav);
}

fn particle_log(saved: &[(&[u8], &[u8])], live: &[&'static CStr]) -> Vec<String> {
    let (mut f, mut b, bits) = setup();
    let mut c = f.ctx();
    (b.c, b.sound_state) = (&raw mut c, 0);
    let class = b"cEnginePS_SaveData";
    let stride = size_of_class(class);
    let mut systems = vec![0_u64; stride * saved.len() / 8];
    let first = systems.as_mut_ptr().cast::<u8>();
    let mut data = [0_u64; 1072 / 8];
    let d = data.as_mut_ptr().cast::<u8>();
    unsafe {
        for (i, (name, kind)) in saved.iter().enumerate() {
            let ps = first.wrapping_add(i * stride);
            put_str(ps, class, b"msName", name);
            put_str(ps, class, b"msType", kind);
        }
        point_list(d, ENEMY, b"mvPS", first as usize, stride * saved.len());
        put_str(d, ENEMY, b"msCurrentAnimName", b"");
    }
    let mut shell = Shell::new([0.0; 16], [1.0; 3]);
    let mut x = shell.view(d);
    let mut r = Rig::new(false);
    r.counts = [0; 4];
    r.systems = live.to_vec();
    r.saved_systems = (first as usize, stride);
    let p = [(&raw mut x).cast(), std::ptr::null_mut()];
    r.run(&mut b, bits, LIFE_LOAD, p);
    nav::destroy(bits);
    r.log
}

#[test]
fn load_matches_particle_systems_by_name_and_removes_the_missing() {
    let (smoke, dust): (&[u8], &[u8]) = (b"smoke", b"dust");
    let log = particle_log(
        &[(smoke, b"a.ps"), (dust, b"b.ps")],
        &[c"dust", c"fire", c"smoke"],
    );
    assert_eq!(log, ["load ps 0 from 1", "remove 1", "load ps 1 from 0"]);
}

#[test]
fn load_keeps_a_particle_system_that_was_saved_as_lost() {
    let log = particle_log(&[(b"", b""), (b"dust", b"b.ps")], &[c"fire", c"dust"]);
    assert_eq!(log, ["load ps 1 from 1"]);
    let log = particle_log(&[(b"dust", b"b.ps")], &[c"fire", c"smoke"]);
    assert_eq!(log, ["remove 0", "remove 0"]);
}

#[test]
fn setup_adds_known_patrol_nodes_and_reports_the_rest() {
    let (_, mut b, bits) = setup();
    let class = b"cLuxEnemyPatrolNode_SaveData";
    let stride = size_of_class(class);
    let mut nodes = vec![0_u64; stride * 2 / 8];
    let first = nodes.as_mut_ptr().cast::<u8>();
    let mut data = [0_u64; 1072 / 8];
    let d = data.as_mut_ptr().cast::<u8>();
    unsafe {
        for (i, id) in [1002, 1003].into_iter().enumerate() {
            let node = first.wrapping_add(i * stride);
            put(node, class, b"mlNodeId", id);
            put(node, class, b"mfWaitTime", 2.5_f32);
            put(node, class, b"mbLoopAnimation", true);
            put_str(node, class, b"msAnimation", b"Sit");
        }
        point_list(d, ENEMY, b"mvPatrolNodes", first as usize, stride * 2);
    }
    let p = [d.cast(), std::ptr::null_mut()];
    let mut r = Rig::new(false);
    r.run(&mut b, bits, LIFE_SETUP_SAVE, p);
    assert!(r.log.is_empty(), "{:?}", r.log);
    unsafe { (*nav::ptr(bits)).nc = 0x40 };
    r.run(&mut b, bits, LIFE_SETUP_SAVE, p);
    assert_eq!(
        r.log,
        [
            &format!("op {OP_NODE_FROM_ID} 1002"),
            &format!("op {OP_NO_PATROL_NODE} 1002"),
            "patrol 3 Sit 2.5 1"
        ]
    );
    nav::destroy(bits);
}

#[test]
fn queries_write_through_the_caller_pointer() {
    let (mut f, mut b, bits) = setup();
    let mut c = f.ctx();
    b.c = &raw mut c;
    let mut r = Rig::new(false);
    let null = std::ptr::null_mut();
    let mut v = 0.0_f32;
    r.run(
        &mut b,
        bits,
        LIFE_DIST_TO_PLAYER,
        [(&raw mut v).cast(), null],
    );
    assert_eq!(v, dist3_of([0.0, 0.0, 0.0], [10.0, 1.0, 0.0]));
    r.run(
        &mut b,
        bits,
        LIFE_PLAYER_TOWARD_AMOUNT,
        [(&raw mut v).cast(), null],
    );
    assert_eq!(v, -1.0);
    assert_eq!(r.run(&mut b, bits, LIFE_CLOSEST_FOOD, [null; 2]), 0);
    assert_eq!(r.run(&mut b, bits, LIFE_SEEN_BY_PLAYER, [null; 2]), 0);
    r.log.clear();
    r.run(&mut b, bits, LIFE_SET_ACTIVE, [null; 2]);
    assert!(r.log.is_empty(), "{:?}", r.log);
    b.kind = KIND_LURKER;
    r.run(&mut b, bits, LIFE_SET_ACTIVE, [null; 2]);
    assert_eq!(r.log, [format!("op {OP_MESH_SET_ACTIVE} 0")]);
    b.kind = 0;
    let mut m = crate::math::IDENTITY;
    let mut offset = [0.0_f32; 3];
    r.log.clear();
    r.run(
        &mut b,
        bits,
        LIFE_DAMAGE_SHAPE_MATRIX,
        [(&raw mut m).cast(), (&raw mut offset).cast()],
    );
    assert!(
        r.log
            .iter()
            .any(|l| l.starts_with(&format!("op {OP_GA3} ")))
    );
    nav::destroy(bits);
}

#[test]
fn lurker_detection_height_survives_a_save_and_load() {
    const LURKER: &[u8] = b"cLuxEnemy_WaterLurker_SaveData";
    let (mut f, mut b, bits) = setup();
    reg(LURKER);
    let mut c = f.ctx();
    (b.c, b.kind) = (&raw mut c, KIND_LURKER);
    let mut data = [0_u64; 1080 / 8];
    let d = data.as_mut_ptr().cast::<u8>();
    let mut shell = Shell::new([0.0; 16], [1.0; 3]);
    let mut x = shell.view(d);
    let args = [(&raw mut x).cast(), std::ptr::null_mut()];
    let null = std::ptr::null_mut();
    let mut r = Rig::new(false);
    r.counts = [0; 4];
    r.en = unsafe { en1::new(KIND_LURKER, &raw mut c, null, null.cast(), null) };
    let en = r.en;
    unsafe { (*en).height = 1.25 };
    r.run(&mut b, bits, LIFE_SAVE, args);
    assert_eq!(
        unsafe { get::<f32>(d, LURKER, b"mfPlayerDetectionHeight") },
        1.25
    );
    unsafe {
        point_list(d, ENEMY, b"mvPS", 0, 0);
        point_list(d, ENEMY, b"mvMessages", 0, 0);
        (*en).height = 0.0;
    }
    r.run(&mut b, bits, LIFE_LOAD, args);
    assert_eq!(unsafe { (*en).height }, 1.25);
    unsafe { en1::free(en) };
    nav::destroy(bits);
}

#[test]
fn pig_state_survives_a_save_and_load() {
    const PIG: &[u8] = b"cLuxEnemy_ManPig_SaveData";
    let (mut f, mut b, bits) = setup();
    reg(PIG);
    let mut c = f.ctx();
    (b.c, b.kind) = (&raw mut c, KIND_PIG);
    let mut data = [0_u64; 4096 / 8];
    let d = data.as_mut_ptr().cast::<u8>();
    let mut shell = Shell::new([0.0; 16], [1.0; 3]);
    let mut x = shell.view(d);
    let args = [(&raw mut x).cast(), std::ptr::null_mut()];
    let null = std::ptr::null_mut::<c_void>();
    let mut lantern = 2.5_f32;
    let mut r = Rig::new(false);
    r.counts = [0; 4];
    r.en = unsafe {
        en1::new(
            KIND_PIG,
            &raw mut c,
            null.cast(),
            &raw mut lantern,
            null.cast(),
        )
    };
    let en = unsafe { &mut *r.en };
    let saved = PigSave {
        threaten_on_alert: true,
        flee_from_player: false,
        auto_disable_after_flee: true,
        allow_zero_wait: false,
        tesla_terror: true,
        tesla_fade_disabled: false,
        tesla_sound_disabled: true,
        tesla_easy_escape_disabled: false,
        lantern_sensitivity: 0.25,
        idle_behavior: 2,
        patrol_move_speed: 1,
        run_speed_mul: 1.5,
        damage_mul: 1.75,
        hunt_pause_time_mul: 0.5,
        current_move_type: 1,
    };
    en.pig_load(&saved);
    unsafe { (*c.pose, *c.skip_visibility_handicaps, *c.cur) = (1, true, 19) };
    r.run(&mut b, bits, LIFE_SAVE, args);
    unsafe {
        point_list(d, ENEMY, b"mvPS", 0, 0);
        point_list(d, ENEMY, b"mvMessages", 0, 0);
    }
    en.pig_load(&PigSave {
        threaten_on_alert: false,
        auto_disable_after_flee: false,
        tesla_terror: false,
        tesla_sound_disabled: false,
        lantern_sensitivity: 0.0,
        idle_behavior: 0,
        patrol_move_speed: 0,
        run_speed_mul: 0.0,
        damage_mul: 0.0,
        hunt_pause_time_mul: 0.0,
        current_move_type: 0,
        ..saved
    });
    lantern = 0.0;
    unsafe { (*c.pose, *c.skip_visibility_handicaps) = (0, false) };
    r.run(&mut b, bits, LIFE_LOAD, args);
    assert_eq!(en.pig_save(), saved);
    assert_eq!(lantern, 2.5);
    unsafe {
        assert_eq!(
            (*c.pose, *c.skip_visibility_handicaps, *c.cur),
            (1, true, 19)
        );
        en1::free(r.en);
    }
    nav::destroy(bits);
}

#[test]
fn loading_a_lurker_drops_pig_range_states() {
    let (mut f, mut b, bits) = setup();
    reg(b"cLuxEnemy_WaterLurker_SaveData");
    let mut c = f.ctx();
    (b.c, b.kind) = (&raw mut c, KIND_LURKER);
    let mut data = [0_u64; 1080 / 8];
    let d = data.as_mut_ptr().cast::<u8>();
    let mut shell = Shell::new([0.0; 16], [1.0; 3]);
    let mut x = shell.view(d);
    let args = [(&raw mut x).cast(), std::ptr::null_mut()];
    let null = std::ptr::null_mut();
    let mut r = Rig::new(false);
    r.counts = [0; 4];
    r.en = unsafe { en1::new(KIND_LURKER, &raw mut c, null, null.cast(), null) };
    r.run(&mut b, bits, LIFE_SAVE, args);
    unsafe {
        point_list(d, ENEMY, b"mvPS", 0, 0);
        point_list(d, ENEMY, b"mvMessages", 0, 0);
        put(d, ENEMY, b"mlCurrentState", 19_i32);
    }
    r.run(&mut b, bits, LIFE_LOAD, args);
    unsafe {
        assert_eq!(*c.cur, 21);
        en1::free(r.en);
    }
    nav::destroy(bits);
}

fn dist3_of(a: [f32; 3], b: [f32; 3]) -> f32 {
    super::super::dist3(v_of(a), v_of(b))
}

#[test]
fn each_enemy_kind_creates_its_own_save_data_class() {
    for c in [
        b"cLuxEnemy_ManPig_SaveData".as_slice(),
        b"cLuxEnemy_WaterLurker_SaveData",
        b"cLuxEnemy_Grunt_SaveData",
    ] {
        reg(c);
    }
    let (_, mut b, bits) = setup();
    let mut r = Rig::new(false);
    for (kind, class) in [
        (KIND_PIG, PIG_SAVE),
        (KIND_LURKER, LURKER_SAVE),
        (0, GRUNT_SAVE),
    ] {
        b.kind = kind;
        let made = r.run(&mut b, bits, LIFE_CREATE_SAVE, [std::ptr::null_mut(); 2]);
        assert_eq!(made, class as u64);
    }
    nav::destroy(bits);
}
