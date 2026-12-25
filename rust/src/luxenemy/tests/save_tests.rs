use super::super::a4_state::{
    Base, H, Io as A4Io, OP_BODY_EXISTS, OP_GA3, OP_MESH_EXISTS, OP_ON_SET_ACTIVE_SPECIFIC, Table,
};
use super::super::life::*;
use super::super::nav::{self, Nav};
use super::super::save::*;
use super::*;
use crate::luxsave::a8_props::{get, member, put_str, str_of};
use crate::luxsave::{a8_table, layout, layout_gcc};
use crate::system::serialize::{Class, Field, register};
use std::ffi::{CStr, c_void};
use std::sync::Arc;

const ENEMY: &[u8] = b"iLuxEnemy_SaveData";
const UNTOUCHED: u64 = 0xEEEE_EEEE_EEEE_EEEE;

fn size_of_class(name: &[u8]) -> usize {
    layout::size(name)
        .or_else(|| layout_gcc::size(name))
        .expect("known size")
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
        create: None,
    });
}

struct Rig {
    counts: [usize; 4],
    lists: Vec<Vec<u64>>,
    log: Vec<String>,
    present: bool,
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
        }
    }

    fn run(&mut self, b: &mut Base, nav: u64, op: u32, p: [*mut c_void; 2]) -> u64 {
        let table = Table {
            ctx: std::ptr::from_mut(self).cast(),
            call: a4_call,
        };
        let mut io = A4Io::new();
        (io.p[0], io.p[1], io.i[0]) = (p[0], p[1], 1);
        life(b, &H(&table), &mut Fake::new(), nav, op, &io)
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

fn save_in(d: *mut u8, transform: &[f32; 16], scale: &[f32; 3]) -> SaveIn {
    SaveIn {
        data: d,
        file: c"grunt.ent".as_ptr(),
        transform,
        scale,
        disable_triggers: true,
        deaf: false,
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
    let mut x = save_in(d, &transform, &[1.0, 2.0, 0.5]);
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
    let mut x = save_in(d, &[0.0; 16], &[1.0; 3]);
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
    let mut x = save_in(d, &[0.0; 16], &[1.0; 3]);
    let mut r = Rig::new(false);
    let null = std::ptr::null_mut();
    r.run(&mut b, bits, LIFE_SAVE, [(&raw mut x).cast(), null]);

    let ids = r.element(PART_PATH_IDS, 0, 4) as usize;
    let pathfinder = member(d, ENEMY, b"mPathfinder").expect("registered");
    let list = member(
        pathfinder,
        b"cLuxEnemyPathfinder_SaveData",
        b"mvPathNodeIds",
    )
    .expect("registered");
    unsafe {
        list.cast::<[usize; 4]>()
            .write_unaligned([0, ids, ids + 12, ids + 12])
    };

    let loaded = nav::create();
    r.run(&mut b, loaded, LIFE_LOAD_NAV, [d.cast(), null]);
    r.run(&mut b, loaded, LIFE_SETUP_NAV, [d.cast(), null]);
    let (from, to) = unsafe { (&*nav::ptr(bits), &mut *nav::ptr(loaded)) };
    assert_eq!(nav_values(from), nav_values(to));
    assert!(to.path.is_empty());
    to.nc = 0x40;
    r.run(&mut b, loaded, LIFE_SETUP_NAV, [d.cast(), null]);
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
fn saved_particle_system_is_found_by_name() {
    let (_, mut b, bits) = setup();
    let class = b"cEnginePS_SaveData";
    let stride = size_of_class(class);
    let mut systems = vec![0_u64; stride * 2 / 8];
    let first = systems.as_mut_ptr().cast::<u8>();
    let second = first.wrapping_add(stride);
    let mut data = [0_u64; 1072 / 8];
    let d = data.as_mut_ptr().cast::<u8>();
    let list = member(d, ENEMY, b"mvPS").expect("registered");
    unsafe {
        put_str(first, class, b"msName", b"smoke");
        put_str(second, class, b"msName", b"dust");
        let end = second as usize + stride;
        list.cast::<[usize; 4]>()
            .write_unaligned([0, first as usize, end, end]);
    }
    let mut find = |name: &CStr| {
        let p = [d.cast(), name.as_ptr().cast_mut().cast()];
        Rig::new(true).run(&mut b, bits, LIFE_SAVED_PS, p)
    };
    assert_eq!(find(c"dust"), second as u64);
    assert_eq!(find(c"smoke"), first as u64);
    assert_eq!(find(c"fire"), 0);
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
    assert_eq!(r.log, [format!("op {OP_ON_SET_ACTIVE_SPECIFIC} 1")]);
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

fn dist3_of(a: [f32; 3], b: [f32; 3]) -> f32 {
    super::super::dist3(v_of(a), v_of(b))
}
