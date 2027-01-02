use super::super::a4_state::{self as a4, Base, Ga3Via, H, Io as A4Io, Table};
use super::super::en1::{self, KIND_LURKER, KIND_PIG, Pod};
use super::super::engine::*;
use super::super::life::*;
use super::super::manpig::*;
use super::super::mover::MOVE_NONE;
use super::super::nav::{self, OP_NODE_USED_AS_GOAL};
use super::super::save::{OP_PART_COUNT, OP_PATROL_NODE, PART_PATROL};
use super::super::tesla::*;
use super::super::water::{OP_WATER_SPLASH, SPLASH_PS};
use super::super::waterlurker::OP_WL_DEBUG;
use super::super::waterlurker::{OP_WL_FOOD_BITE, OP_WL_SPLASH};
use super::*;
use crate::ai::Graph;
use crate::engine_api::body::Body;
use crate::engine_api::tests::fake_body;
use crate::luxfx::ffi12::{ohpl_a12b_music_enemy, ohpl_a12b_music_free, ohpl_a12b_music_new};
use crate::luxmap::a7_ffi::Ctx as MapCtx;
use crate::luxmap::a7_map::Entity;
use crate::luxmap::mhost::{self, A, op as map_op};
use crate::math::bv::{Bv, BvObj};
use crate::physics::char_conn::CharExt;
use crate::physics::character::CharState;
use std::ffi::{CStr, c_void};
use std::sync::Mutex;

const SOUND: usize = 0x90;
const SOUND_ID: i32 = 31;
const SIZE: usize = 0x51;
const NORMAL: usize = 0x52;
const DOOR: usize = 0x53;
const FOOD: usize = 0x54;
const PATROL_NODES: i32 = 2;

struct Character {
    state: Box<CharState>,
    _ext: Box<CharExt>,
    object: Box<[usize; 3]>,
}

impl Character {
    fn new(pos: Vector3f) -> Self {
        let mut state: Box<CharState> = Box::new(unsafe { std::mem::zeroed() });
        let mut ext: Box<CharExt> = Box::new(unsafe { std::mem::zeroed() });
        (state.position, state.size) = (pos, v3(0.8, 1.8, 0.8));
        let object = [0, &raw mut *state as usize, &raw mut *ext as usize];
        Self {
            state,
            _ext: ext,
            object: Box::new(object),
        }
    }

    fn address(&self) -> usize {
        self.object.as_ptr() as usize
    }
}

struct World {
    log: Vec<String>,
    game: Game,
    enemy: Character,
    player: Character,
    map: Box<MapCtx>,
    fix: Box<Fix>,
    _ctx: Box<Ctx>,
    base: Box<Base>,
    en: *mut Pod,
    sound_exists: bool,
    food: usize,
    node: usize,
    entity: usize,
    bounds: Box<BvObj>,
    view: i32,
    nav: u64,
    anim: &'static CStr,
    looped: bool,
}

fn text(p: *mut c_void) -> String {
    let s = unsafe { CStr::from_ptr(p.cast_const().cast()) };
    s.to_str().expect("ascii").to_owned()
}

unsafe extern "C" fn host(ctx: *mut c_void, op: u32, io: *mut A4Io) -> i32 {
    let (w, io) = unsafe { (&mut *ctx.cast::<World>(), &mut *io) };
    let i = io.i[0];
    match op {
        OP_GAME => {
            unsafe { std::ptr::copy(&raw const w.game, io.p[0].cast(), 1) };
            return 1;
        }
        a4::OP_SOUND_EXISTS => return w.sound_exists.into(),
        a4::OP_SOUND_ID => return SOUND_ID,
        a4::OP_ANIM_FIND => w.log.push(format!("find {}", text(io.p[0]))),
        a4::OP_WARN_NO_ANIM => {}
        a4::OP_FOOD_BEGIN => return i32::from(w.food != 0),
        a4::OP_FOOD_IS_OBJECT => return 1,
        a4::OP_FOOD_IS_FOOD => {
            io.p[1] = FOOD as *mut c_void;
            return 1;
        }
        a4::OP_FOOD_LOWEST_Y => {}
        a4::OP_FOOD_POS => io.f[..3].copy_from_slice(&[1.0; 3]),
        a4::OP_ATTACK_SHAPE => {
            let [size, damage, _] = io.p.map(|p| p as usize);
            w.log
                .push(format!("attack {size:#x} {damage:#x} {}", io.f[0]));
        }
        a4::OP_FRUSTUM_BODY => return w.view,
        a4::OP_BODY_RIGHT_UP_FWD => io.f[..3].copy_from_slice(&[1.0, 0.0, 0.0]),
        OP_GUI_PLAY => {
            w.log.push(format!("gui {}", text(io.p[0])));
            (io.p[1], io.i[1]) = (SOUND as *mut c_void, SOUND_ID);
        }
        OP_GUI_VALID => return (w.sound_exists && i == SOUND_ID).into(),
        OP_LIGHT_COLOR => io.f[..4].copy_from_slice(&[0.5, 0.25, i as f32, 1.0]),
        OP_SET_LIGHT_COLOR => w.log.push(format!("light {i} {:?}", &io.f[..4])),
        nav::OP_DRAW => w.log.push(format!(
            "draw {i} {:?} {} {:?}",
            &io.f[7..11],
            io.f[6],
            &io.f[..3]
        )),
        OP_BODY_BV => io.p[1] = (&raw mut *w.bounds).cast(),
        OP_PART_COUNT => {
            assert_eq!(i, PART_PATROL);
            return PATROL_NODES;
        }
        OP_PATROL_NODE => {
            io.f[0] = 1.5 + i as f32;
            io.p[1] = w.anim.as_ptr().cast_mut().cast();
            io.p[2] = w.node as *mut c_void;
            io.i[2] = w.looped.into();
        }
        OP_SOUND_PLAY => {
            w.log.push(format!("sound {}", text(io.p[0])));
            io.p[1] = SOUND as *mut c_void;
        }
        OP_MESSAGE => w.log.push(format!("message {i} {}", text(io.p[0]))),
        OP_WATER_SPLASH => {
            let [file, name, _] = io.p;
            let at = &io.f[..3];
            w.log
                .push(format!("splash {i} {} {} {at:?}", text(file), text(name)));
        }
        OP_FOOD_BODY => io.p[1] = w.food as *mut c_void,
        OP_BODY_IMPULSE => w.log.push(format!("impulse {:?}", &io.f[..3])),
        OP_FOOD_DAMAGE => {
            w.log.push(format!("damage {} {i}", io.f[0]));
            io.f[0] = 5.0;
        }
        OP_ATTACH_ENTITY => {
            w.log.push(format!("attach {:#x}", io.p[0] as usize));
            io.p[1] = w.entity as *mut c_void;
        }
        _ => w.log.push(format!("op {op} {i} {}", io.f[0])),
    }
    0
}

impl World {
    fn new(kind: i32) -> Box<Self> {
        let mut fix = Fix::new();
        let mut ctx = Box::new(fix.ctx());
        let (sanity, lantern, triggers) = Box::leak(Box::new((true, 0.0, false)));
        let en = unsafe { en1::new(kind, &raw mut *ctx, sanity, lantern, triggers) };
        let mut base: Box<Base> = Box::new(unsafe { std::mem::zeroed() });
        (base.c, base.kind, base.use_animations) = (&raw mut *ctx, kind, true);
        let bv = Bv::new();
        let mut w = Box::new(Self {
            log: Vec::new(),
            game: Game::empty(),
            enemy: Character::new(v3(1.0, 2.0, 3.0)),
            player: Character::new(v3(10.0, 2.0, 3.0)),
            map: Box::default(),
            fix,
            _ctx: ctx,
            base,
            en,
            sound_exists: false,
            food: 0,
            node: 0,
            entity: 0,
            bounds: Box::new(BvObj { vptr: 0, bv }),
            view: 0,
            nav: 0,
            anim: c"",
            looped: false,
        });
        let name = b"brute";
        w.game = Game {
            map: &raw mut *w.map,
            body: w.enemy.address(),
            player: w.player.address(),
            attack_size: SIZE as *mut c_void,
            normal_damage: NORMAL as *mut c_void,
            door_damage: DOOR as *mut c_void,
            name: name.as_ptr(),
            name_len: name.len(),
            ..Game::empty()
        };
        w
    }

    fn call(&mut self, op: u32, io: &mut Io) -> i32 {
        let mut table = Table::to_host(std::ptr::from_mut(self).cast(), host);
        (table.base, table.en) = (&raw mut *self.base, self.en);
        super::super::engine::call(&H(&table), op, io)
    }

    fn life_io(&mut self, op: u32, io: &A4Io) -> u64 {
        let mut table = Table::to_host(std::ptr::from_mut(self).cast(), host);
        (table.base, table.en, table.nav) = (&raw mut *self.base, self.en, self.nav);
        let h = H(&table);
        life(&mut self.base, &h, &mut Ga3Via(&h), op, io)
    }

    fn life_args(&mut self, op: u32, i: [i32; 3], f: [f32; 5]) {
        let mut io = A4Io::new();
        io.i[..3].copy_from_slice(&i);
        io.f[..5].copy_from_slice(&f);
        self.life_io(op, &io);
    }

    fn life(&mut self, op: u32, i: [i32; 2], p: usize) -> u64 {
        let mut io = A4Io::new();
        (io.i[0], io.i[1], io.p[0]) = (i[0], i[1], p as *mut c_void);
        self.life_io(op, &io)
    }

    fn run(&mut self, op: u32, i: i32, f: f32) -> (i32, Io) {
        let mut io = Io::default();
        (io.i[0], io.f[0]) = (i, f);
        let r = self.call(op, &mut io);
        (r, io)
    }

    fn logged(&mut self, op: u32, i: i32, f: f32) -> Vec<String> {
        self.run(op, i, f);
        std::mem::take(&mut self.log)
    }

    fn pod(&mut self) -> &mut Pod {
        unsafe { &mut *self.en }
    }
}

impl Drop for World {
    fn drop(&mut self) {
        unsafe { en1::free(self.en) };
    }
}

#[test]
fn body_ops_read_and_steer_the_enemy_character() {
    let mut w = World::new(0);
    let s = &mut w.enemy.state;
    (s.last_position, s.forward) = (v3(0.5, 2.0, 3.0), v3(0.0, 0.0, -1.0));
    (s.yaw, s.move_speed, s.move_delay_count) = (0.75, [2.5, 9.0], 0.25);
    let vector = |w: &mut World, op, f| w.run(op, 0, f).1.v[0];
    assert_eq!(vector(&mut w, OP_BODY_POS, 0.0), [1.0, 2.0, 3.0]);
    assert_eq!(vector(&mut w, OP_BODY_LAST_POS, 0.0), [0.5, 2.0, 3.0]);
    assert_eq!(vector(&mut w, OP_BODY_FEET, 0.0), [1.0, 2.0 - 0.9, 3.0]);
    assert_eq!(vector(&mut w, OP_BODY_SIZE, 0.0), [0.8, 1.8, 0.8]);
    assert_eq!(vector(&mut w, OP_BODY_FORWARD, 0.0), [0.0, 0.0, -1.0]);
    assert_eq!(vector(&mut w, OP_BODY_VELOCITY, 0.5), [1.0, 0.0, 0.0]);
    let number = |w: &mut World, op| w.run(op, 0, 0.0).1.f[0];
    assert_eq!(number(&mut w, OP_BODY_YAW), 0.75);
    assert_eq!(number(&mut w, OP_BODY_MOVE_SPEED_FWD), 2.5);
    assert_eq!(number(&mut w, OP_BODY_MOVE_DELAY), 0.25);

    w.run(OP_BODY_MOVE_FWD, 0, 0.0);
    assert_eq!(w.enemy.state.moving, [false, false]);
    w.enemy.state.move_delay_count = 0.0;
    w.run(OP_BODY_MOVE_FWD, 0, 0.0);
    assert_eq!(w.enemy.state.moving, [true, false]);
    assert_eq!(w.enemy.state.current_move_acc, [1.0, 0.0]);
    w.run(OP_BODY_ADD_YAW, 0, 0.5);
    assert_eq!(w.enemy.state.yaw, 1.25);
    let mut io = Io {
        f: [4.0, 3.0, 2.0, 1.0],
        ..Io::default()
    };
    w.call(OP_BODY_SET_SPEEDS, &mut io);
    let s = &w.enemy.state;
    let speeds = [
        s.max_pos_move_speed,
        s.max_neg_move_speed,
        s.move_acc,
        s.move_deacc,
    ];
    assert_eq!(speeds, [[4.0, 0.0], [3.0, 0.0], [2.0, 0.0], [1.0, 0.0]]);
}

#[test]
fn player_ops_read_the_player_and_not_the_enemy() {
    let mut w = World::new(0);
    w.player.state.last_position = v3(8.0, 2.0, 3.0);
    let vector = |w: &mut World, op, f| w.run(op, 0, f).1.v[0];
    assert_eq!(vector(&mut w, OP_PLAYER_POS, 0.0), [10.0, 2.0, 3.0]);
    assert_eq!(vector(&mut w, OP_PLAYER_FEET, 0.0), [10.0, 2.0 - 0.9, 3.0]);
    assert_eq!(vector(&mut w, OP_PLAYER_VELOCITY, 0.5), [4.0, 0.0, 0.0]);
    (w.game.terror, w.game.light_level, w.game.avg_speed) = (0.1, 0.2, 0.3);
    let numbers = [OP_PLAYER_TERROR, OP_PLAYER_LIGHT_LEVEL, OP_PLAYER_AVG_SPEED]
        .map(|op| w.run(op, 0, 0.0).1.f[0]);
    assert_eq!(numbers, [0.1, 0.2, 0.3]);

    let flags = [
        OP_PLAYER_DEAD,
        OP_PLAYER_LANTERN,
        OP_PLAYER_CROUCH,
        OP_TRIGGERS_DISABLED,
        OP_ACTIVATE_SOUND_ALLOWED,
    ];
    for (which, op) in flags.into_iter().enumerate() {
        let on = |n: usize| n == which;
        w.game.player_dead = on(0);
        w.game.lantern = on(1);
        w.game.crouching = on(2);
        w.game.triggers_disabled = on(3);
        w.game.activate_sound_allowed = on(4);
        let answers = flags.map(|op| w.run(op, 0, 0.0).0);
        let expected: [i32; 5] = std::array::from_fn(|n| on(n).into());
        assert_eq!(answers, expected, "op {op}");
    }
}

#[test]
fn animation_names_depend_on_kind_pose_and_flight() {
    let name = |kind, pig, fleeing, pose| anim_name(kind, 4, pig, fleeing, pose);
    let moves = |pig, fleeing, pose| [0, 1, 2, 3].map(|k| name(k, pig, fleeing, pose));
    assert_eq!(moves(false, true, 1), ["Backward", "Idle", "Walk", "Run"]);
    assert_eq!(
        moves(true, false, 0),
        ["Backward", "IdleBiped", "WalkBiped", "RunBiped"]
    );
    assert_eq!(
        moves(true, true, 1),
        [
            "Backward",
            "IdleQuadruped",
            "WalkQuadruped",
            "FleeQuadruped"
        ]
    );
    assert_eq!(
        [10, 11, 12, 13, 14, 15, 16].map(|k| name(k, false, false, 0)),
        [
            "IdleExtra4",
            "Notice4",
            "BreakDoor",
            "SwingClaws04",
            "SwingLaunch",
            "Flinch",
            "Dead"
        ]
    );
}

#[test]
fn play_anim_names_follow_the_live_pose() {
    let mut w = World::new(KIND_PIG);
    w.fix.pose = 1;
    w.pod().move_type = 1;
    assert_eq!(w.logged(OP_PLAY_ANIM, 3, 0.0), ["find FleeQuadruped"]);
    w.pod().move_type = 0;
    assert_eq!(w.logged(OP_PLAY_ANIM, 3, 0.0), ["find RunQuadruped"]);
    assert_eq!(
        w.logged(OP_PLAY_ANIM, ANIM_NOTICE_POSE, 0.0),
        ["find NoticeQuadruped"]
    );
    w.anim = c"Sniff";
    assert_eq!(
        w.logged(OP_PLAY_ANIM, ANIM_PATROL_NODE, 0.0),
        ["find Sniff"]
    );
}

#[test]
fn notice_sounds_come_from_the_loaded_slots_and_lurkers_have_none() {
    let mut w = World::new(0);
    w.pod().grunt = ["a", "b", "c"].map(|s| s.as_bytes().to_vec());
    let played: Vec<_> = (0..4)
        .flat_map(|k| w.logged(OP_PLAY_SOUND, k, 0.0))
        .collect();
    assert_eq!(played, ["sound a", "sound b", "sound c", "sound c"]);
    let mut lurker = World::new(KIND_LURKER);
    assert!(lurker.logged(OP_PLAY_SOUND, 0, 0.0).is_empty());
}

#[test]
fn messages_name_the_enemy_and_pick_their_log() {
    let mut w = World::new(0);
    let volume = format!("message 0 Sound Heard! Vol: 0.5{}", "0".repeat(19));
    for (kind, expected) in [
        (1, "message 0 Enemy brute enabled!"),
        (2, &volume),
        (3, "message 0 Could not find node near sound!"),
        (100, "message 1 Enemy 'brute'  is in range"),
    ] {
        assert_eq!(w.logged(OP_DEBUG_MSG, kind, 0.5), [expected]);
    }
    assert!(w.logged(OP_DEBUG_MSG, 9, 0.5).is_empty());
    assert_eq!(
        w.logged(OP_ENEMY_STATE_FATAL, 42, 0.0),
        ["message 2 Tried calling undefined state 42!\n"]
    );
}

#[test]
fn commands_reach_their_host_op() {
    let mut w = World::new(0);
    for (op, i, f, expected) in [
        (
            OP_PLAYER_SET_TERROR,
            0,
            0.5,
            format!("op {OP_TERROR} 0 0.5"),
        ),
        (
            OP_PLAYER_ADD_TERROR_ENEMY,
            0,
            0.0,
            format!("op {OP_TERROR} 1 0"),
        ),
        (
            OP_PLAYER_REMOVE_TERROR_ENEMY,
            0,
            0.0,
            format!("op {OP_TERROR} 2 0"),
        ),
        (
            OP_BODY_SET_ACTIVE,
            1,
            0.0,
            format!("op {OP_CHAR_SET_ACTIVE} 1 0"),
        ),
        (
            OP_SET_ACTIVE_FALSE,
            0,
            0.0,
            format!("op {OP_DEACTIVATE} 0 0"),
        ),
        (
            CMD_RUN_CALLBACK,
            0,
            0.0,
            format!("op {} 1 0", a4::OP_CALLBACK_DEATH),
        ),
    ] {
        assert_eq!(w.logged(op, i, f), [expected]);
    }
}

#[test]
fn enemy_music_is_added_and_removed_for_this_enemy_only() {
    let mut w = World::new(0);
    w.game.music = ohpl_a12b_music_new();
    let (music, enemy) = (w.game.music, &raw const *w as usize);
    let playing = |kind| ohpl_a12b_music_enemy(music, 2, kind, enemy);
    let mut io = Io::default();
    (io.i[0], io.i[1]) = (1, 1);
    w.call(OP_MUSIC, &mut io);
    assert_eq!([playing(0), playing(1)], [0, 1]);
    io.i[0] = 0;
    w.call(OP_MUSIC, &mut io);
    assert_eq!(playing(1), 0);
    ohpl_a12b_music_free(music);
}

unsafe extern "C" fn clear(_: *mut c_void, _: u32, _: *const Vector3f, _: *const Vector3f) -> bool {
    false
}

#[test]
fn patrol_nodes_outside_the_list_are_refused() {
    let mut graph = Graph::new(clear, std::ptr::null_mut(), v3(1.0, 1.0, 1.0));
    let mut w = World::new(0);
    w.node = graph.add_named(v3(7.0, 8.0, 9.0), b"n", 1) as usize;
    assert_eq!(w.run(OP_PATROL_COUNT, 0, 0.0).0, PATROL_NODES);
    let (r, io) = w.run(OP_PATROL_NODE_POS, 1, 0.0);
    assert_eq!((r, io.v[0]), (1, [7.0, 8.0, 9.0]));
    let (r, io) = w.run(OP_PATROL_WAIT, 1, 0.0);
    assert_eq!((r, io.f[0]), (1, 2.5));
    for op in [OP_PATROL_NODE_POS, OP_PATROL_WAIT] {
        assert_eq!([-1, PATROL_NODES].map(|i| w.run(op, i, 0.0).0), [0, 0]);
    }
}

#[test]
fn box_test_uses_the_given_centre_and_size() {
    let mut w = World::new(0);
    let mut inside = |x: f32| {
        let mut io = Io {
            v: [[x, 2.0, 3.0], [2.0, 2.0, 2.0], [1.0, 2.0, 3.0]],
            ..Io::default()
        };
        w.call(OP_BV_CONTAINS, &mut io)
    };
    assert_eq!([1.9, 2.1, 0.1, -0.1].map(&mut inside), [1, 0, 1, 0]);
}

#[test]
fn attacks_choose_the_damage_and_the_multiplier() {
    let mut w = World::new(KIND_PIG);
    w.pod().pv.damage_mul = 1.75;
    for (op, which, expected) in [
        (OP_ATTACK, 0, "attack 0x51 0x52 1"),
        (OP_ATTACK, 1, "attack 0x51 0x53 1"),
        (OP_ATTACK_EX, 0, "attack 0x51 0x52 1.75"),
        (OP_ATTACK_EX, 2, "attack 0x51 0x53 20"),
    ] {
        assert_eq!(w.logged(op, which, 0.0), [expected]);
    }
}

#[test]
fn hunt_sound_starts_again_only_after_the_last_one_ended() {
    let mut w = World::new(KIND_PIG);
    w.pod().extra[0] = b"chase.snt".to_vec();
    assert_eq!(w.logged(OP_PLAY_HUNT_SOUND, 0, 0.0), ["sound chase.snt"]);
    assert_eq!(w.pod().hunt, (SOUND as *mut c_void, SOUND_ID));
    w.sound_exists = true;
    assert!(w.logged(OP_PLAY_HUNT_SOUND, 0, 0.0).is_empty());
    w.sound_exists = false;
    assert_eq!(w.logged(OP_PLAY_HUNT_SOUND, 0, 0.0), ["sound chase.snt"]);
}

#[test]
fn tesla_loop_starts_once_then_follows_the_volume_until_faded_out() {
    let mut w = World::new(KIND_PIG);
    w.pod().extra[1] = b"loop.snt".to_vec();
    assert_eq!(w.logged(OP_TESLA, T_SND_LOOP, 0.5), ["gui loop.snt"]);
    w.sound_exists = true;
    assert_eq!(
        w.logged(OP_TESLA, T_SND_LOOP, 0.5),
        [format!("op {OP_GUI_VOLUME} 0 0.5")]
    );
    assert_eq!(
        w.logged(OP_TESLA, T_SND_FADE_OUT, 0.0),
        [format!("op {OP_GUI_FADE_OUT} 0 2")]
    );
    assert_eq!(w.logged(OP_TESLA, T_SND_LOOP, 0.5), ["gui loop.snt"]);
}

#[test]
fn tesla_env_reports_health_and_stops_when_inactive_or_player_dead() {
    let mut w = World::new(KIND_PIG);
    w.game.player_health = 62.0;
    for (dead, active, stop) in [(false, true, 0), (true, true, 1), (false, false, 1)] {
        (w.game.player_dead, w.game.active) = (dead, active);
        let (r, io) = w.run(OP_TESLA, T_ENV, 0.0);
        assert_eq!((r, io.f[0]), (stop, 62.0));
    }
}

#[test]
fn tesla_light_colors_go_to_and_from_the_indexed_light() {
    let mut w = World::new(KIND_PIG);
    let (_, io) = w.run(OP_TESLA, T_LIGHT_COLOR, 0.0);
    assert_eq!(io.f, [0.5, 0.25, 0.0, 1.0]);
    let mut io = Io::default();
    (io.i, io.f) = (
        [T_SET_LIGHT_COLOR, 1, 0, 0, 0, 0, 0, 0],
        [0.1, 0.2, 0.3, 0.4],
    );
    w.call(OP_TESLA, &mut io);
    assert_eq!(w.log, ["light 1 [0.1, 0.2, 0.3, 0.4]"]);
}

#[test]
fn player_view_needs_the_whole_body_unless_the_player_is_close() {
    let mut w = World::new(0);
    w.player.state.position = v3(10.0, 2.0, 3.0);
    let seen = |w: &mut World, view| {
        w.view = view;
        w.run(OP_INSIDE_PLAYER_VIEW, 0, 0.0).0
    };
    assert_eq!([0, 1, 2].map(|v| seen(&mut w, v)), [0, 0, 0]);
    w.player.state.position = v3(2.0, 2.0, 3.0);
    assert_eq!([0, 1, 2].map(|v| seen(&mut w, v)), [0, 1, 1]);
}

#[test]
fn patrol_node_info_tells_missing_empty_single_and_looped_apart() {
    let mut w = World::new(KIND_PIG);
    let info = |w: &mut World, i| w.run(OP_PATROL_NODE_INFO, i, 0.0).0;
    assert_eq!(info(&mut w, PATROL_NODES), 0);
    assert_eq!(info(&mut w, 0), 1);
    w.anim = c"Sniff";
    assert_eq!(info(&mut w, 0), 2);
    w.looped = true;
    assert_eq!(info(&mut w, 0), 3);
}

#[test]
fn lurker_debug_texts_are_picked_by_kind() {
    let mut w = World::new(KIND_LURKER);
    assert_eq!(
        w.logged(OP_WL_DEBUG, 1, 0.0),
        [format!("message {MESSAGE_DEBUG} Found food but no node..")]
    );
    assert!(w.logged(OP_WL_DEBUG, 3, 0.0).is_empty());
}

#[test]
fn player_yaw_and_move_delay_use_the_characters() {
    let mut w = World::new(KIND_PIG);
    w.player.state.yaw = 1.25;
    assert_eq!(w.run(OP_PLAYER_YAW, 0, 0.0).1.f[0], 1.25);
    w.run(OP_BODY_SET_MOVE_DELAY, 0, 0.75);
    assert_eq!(w.enemy.state.move_delay_count, 0.75);
}

#[test]
fn changing_pose_stops_the_body_and_ignores_the_current_pose() {
    let mut w = World::new(KIND_PIG);
    w.enemy.state.moving = [true, true];
    w.life(LIFE_CHANGE_POSE, [0, 0], 0);
    assert_eq!(w.enemy.state.moving, [true, true]);
    w.life(LIFE_CHANGE_POSE, [1, 0], 0);
    assert_eq!(w.fix.pose, 1);
    assert_eq!(w.enemy.state.moving, [false, false]);
    assert_eq!(w.enemy.state.move_delay_count, 0.5);
}

#[test]
fn disabled_triggers_send_a_busy_pig_back_to_patrol() {
    for (kind, from, to) in [(KIND_PIG, 9, 3), (KIND_PIG, 0, -1), (KIND_LURKER, 9, -1)] {
        let mut w = World::new(kind);
        (w.fix.cur, w.fix.next) = (from, -1);
        w.life(LIFE_DISABLE_TRIGGERS, [0, 0], 0);
        assert_eq!(w.fix.next, to);
    }
}

#[test]
fn food_is_in_range_within_the_detection_height_of_the_feet() {
    let mut w = World::new(KIND_LURKER);
    w.pod().height = 0.5;
    for (y, near) in [(1.3, 1), (2.0, 0)] {
        let food = fake_body("food");
        unsafe { Body::from_entity(food) }.set_position(v3(0.0, y, 0.0));
        assert_eq!(w.life(LIFE_IN_RANGE_OF_FOOD, [0, 0], food), near);
    }
}

#[test]
fn render_solid_draws_the_lurker_body_and_the_attack_shape() {
    for (kind, state, shapes) in [
        (KIND_PIG, 3, vec![4, 5]),
        (KIND_PIG, 12, vec![4, 5, 3]),
        (KIND_PIG, 15, vec![4, 5]),
        (KIND_LURKER, 15, vec![4, 5, 2, 3]),
    ] {
        let mut w = World::new(kind);
        w.fix.cur = state;
        w.life(LIFE_RENDER_SOLID, [0, 0], 0);
        let drawn: Vec<i32> = w
            .log
            .iter()
            .filter_map(|l| l.strip_prefix("draw ")?.split(' ').next()?.parse().ok())
            .collect();
        assert_eq!(drawn, shapes);
    }
}

#[test]
fn render_solid_marks_the_last_known_position_and_the_current_sight_range() {
    for (light, speed, crouching, range) in [
        (1.0, 0.0, false, 20),
        (0.1, 0.0, false, 8),
        (0.1, 1.0, false, 20),
        (1.0, 0.0, true, 10),
        (0.1, 0.0, true, 4),
    ] {
        let mut w = World::new(KIND_PIG);
        w.fix.sight_range = 20.0;
        w.fix.darkness_sight_range = 8.0;
        w.fix.in_darkness_light_level = 0.5;
        w.fix.crouch_visible_range_mul = 0.5;
        w.fix.last_known = [4.0, 5.0, 6.0];
        (w.game.light_level, w.game.avg_speed, w.game.crouching) = (light, speed, crouching);
        w.life(LIFE_RENDER_SOLID, [0, 0], 0);
        assert_eq!(
            w.log,
            [
                "draw 4 [1.0, 0.0, 0.0, 1.0] 0.3 [4.0, 5.0, 6.0]".to_owned(),
                format!("draw 5 [0.0, 1.0, 1.0, 1.0] {range} [1.0, 2.0, 3.0]"),
            ]
        );
    }
}

#[test]
fn state_and_position_ops_change_the_enemy_words() {
    let mut w = World::new(KIND_PIG);
    w.life_args(LIFE_SHOW_PLAYER_POSITION, [0; 3], [0.0; 5]);
    assert_eq!(w.fix.last_known, [10.0, 1.1, 3.0]);

    w.life_args(LIFE_CHANGE_STATE, [S_BREAK_DOOR, 0, 0], [0.0; 5]);
    assert_eq!(w.fix.next, S_BREAK_DOOR);

    (w.fix.cur, w.fix.next) = (S_IDLE, S_IDLE);
    w.fix.last_known = [0.0; 3];
    w.life_args(LIFE_ALERT_OF_PLAYER_PRESENCE, [0; 3], [0.0; 5]);
    assert_eq!(w.fix.next, S_SEARCH);
    assert_eq!(w.fix.last_known, [10.0, 1.1, 3.0]);
}

#[test]
fn send_message_queues_every_argument() {
    let mut w = World::new(KIND_PIG);
    w.fix.cur = S_PATROL;
    w.life_args(LIFE_SEND_MESSAGE, [4, 1, 9], [2.0, 1.0, 2.0, 3.0, 5.0]);
    let queue = unsafe { &*w._ctx.queue };
    let m = &queue.msgs[0];
    assert_eq!((m.ty, m.time, m.custom_v), (4, 2.0, [1.0, 2.0, 3.0]));
    assert_eq!((m.custom_f, m.custom_i, m.state), (5.0, 9, S_PATROL));
}

#[test]
fn give_damage_takes_health_by_strength() {
    for (strength, health) in [(2, 90.0), (1, 95.0), (0, 100.0)] {
        let mut w = World::new(KIND_PIG);
        (w.base.toughness, w.fix.cur) = (2, S_IDLE);
        w.fix.health = 100.0;
        w.life_args(
            LIFE_GIVE_DAMAGE,
            [strength, 0, 0],
            [10.0, 0.0, 0.0, 0.0, 0.0],
        );
        assert_eq!(w.fix.health, health);
    }
}

#[test]
fn update_runs_the_steps_unless_the_enemy_is_disabled() {
    for (disabled, steps) in [(true, 0), (false, 1)] {
        let mut w = World::new(KIND_PIG);
        w.fix.disabled = disabled;
        w.life_args(LIFE_UPDATE, [0; 3], [0.25, 0.0, 0.0, 0.0, 0.0]);
        let first = format!("op {} 0 0.25", a4::OP_UPDATE_STEP);
        assert_eq!(w.log.iter().filter(|l| **l == first).count(), steps);
    }
}

#[test]
fn splash_places_particles_above_the_feet_and_plays_its_sound() {
    let mut w = World::new(KIND_LURKER);
    w.pod().ps[1] = b"run.ps".to_vec();
    w.pod().snd = [b"walk.snt", b"runs.snt", b"eats.snt", b"hits.snt"].map(|s| s.to_vec());
    let at = [1.0, 2.0 - 0.9 + 0.7, 3.0_f32];
    assert_eq!(
        w.logged(OP_WL_SPLASH, 1, 0.0),
        [
            format!("splash {SPLASH_PS} run.ps LurkerSplash {at:?}"),
            "sound runs.snt".to_owned()
        ]
    );
    assert_eq!(w.logged(OP_WL_SPLASH, 3, 0.0), ["sound hits.snt"]);
}

#[test]
fn bite_pulls_splashes_damages_and_reports_the_food() {
    let mut w = World::new(KIND_LURKER);
    w.pod().snd[2] = b"eat.snt".to_vec();
    w.pod().eat_damage = 12.5;
    assert_eq!(
        w.logged(OP_WL_FOOD_BITE, 0, 5.0),
        ["message 0 No more food!!"]
    );
    w.food = fake_body("meat");
    unsafe { Body::from_entity(w.food) }.set_position(v3(1.0, 1.1, 1.0));
    w.enemy.state.position = v3(1.0, 1.1 + 0.9, 3.0);
    let (r, io) = w.run(OP_WL_FOOD_BITE, 0, 5.0);
    assert_eq!((r, io.v[0]), (1, [1.0, 1.1, 1.0]));
    let health = format!("message 0 Health: 5.{}", "0".repeat(20));
    assert_eq!(
        w.log,
        [
            "impulse [0.0, 0.0, 2.5]",
            "sound eat.snt",
            "damage 12.5 10",
            "message 0 took bite!!",
            &health,
        ]
    );
}

static MAP_LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());

unsafe extern "C" fn map_host(op: i32, a: *mut A) {
    let a = unsafe { &mut *a };
    if op != map_op::ENEMY {
        return;
    }
    match a.i[0] {
        0 => {
            (a.i[0], a.i[1]) = (1, 0);
            a.f[0] = if a.p[0] == 0x200 { 50.0 } else { 0.0 };
            a.f[3] = 1.0;
        }
        1 => MAP_LOG
            .lock()
            .unwrap()
            .push(format!("send {:#x} {} {:?}", a.p[0], a.i[1], &a.f[..5])),
        _ => a.r = 0x77,
    }
}

#[test]
fn map_queries_go_to_the_map_of_the_enemy() {
    let _lock = mhost::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    mhost::set_host(Some(map_host));
    let mut w = World::new(0);
    for (id, p) in [(4, 0x100), (5, 0x200)] {
        let entity = Entity { p, typed: p };
        w.map.map.add_entity(entity, b"e", id, true, false, false);
    }
    w.entity = fake_body("door");
    unsafe { Body::from_entity(w.entity) }.set_position(v3(4.0, 5.0, 6.0));
    let (_, io) = w.run(OP_ENTITY_ATTACH_POS, 5, 0.0);
    assert_eq!(
        (io.v[0], &w.log[..]),
        ([4.0, 5.0, 6.0], &["attach 0x200".to_owned()][..])
    );
    assert_eq!(w.run(OP_ENTITY_ATTACH_POS, 6, 0.0).1.v[0], [0.0; 3]);

    let mut used = |node: i32| w.run(OP_NODE_USED_AS_GOAL, node, 0.0).0;
    assert_eq!([used(0x77), used(0x78)], [1, 0]);

    let mut io = Io {
        v: [[1.0, 0.0, 0.0], [7.0, 8.0, 9.0], [0.0; 3]],
        ..Io::default()
    };
    io.f[0] = 5.0;
    w.call(OP_BROADCAST_HELP, &mut io);
    let sent = std::mem::take(&mut *MAP_LOG.lock().unwrap());
    assert_eq!(
        sent,
        [format!(
            "send 0x100 {MSG_HELP_ME} [0.0, 7.0, 8.0, 9.0, 0.0]"
        )]
    );
    mhost::set_host(None);
}

#[test]
fn a_pose_change_message_resets_the_mover_and_reports_the_pose_only_on_request() {
    for (send, poses) in [(0, vec![]), (1, vec![1])] {
        let mut w = World::new(KIND_PIG);
        w.nav = nav::create();
        let n = unsafe { &mut *nav::ptr(w.nav) };
        n.mover.move_state = MOVE_NONE + 3;
        w.life(LIFE_CHANGE_POSE, [1, send], 0);
        assert_eq!(n.mover.move_state, MOVE_NONE);
        let sent: Vec<i32> = w
            .fix
            .queue
            .msgs
            .iter()
            .filter(|m| m.ty == MSG_CHANGE_POSE)
            .map(|m| m.custom_i)
            .collect();
        assert_eq!(sent, poses);
        nav::destroy(w.nav);
    }
}

#[test]
fn each_tesla_option_switches_its_own_effect() {
    for which in 0..3 {
        let mut w = World::new(KIND_PIG);
        w.sound_exists = true;
        w.pod().gui = (SOUND as *mut c_void, SOUND_ID);
        w.life(LIFE_TESLA_OPTION, [which, 1], 0);
        let t = &w.pod().tesla;
        assert_eq!(
            [t.fade_disabled, t.sound_disabled, t.easy_escape_disabled],
            [which == 0, which == 1, which == 2]
        );
        let faded = w
            .log
            .iter()
            .any(|l| l.starts_with(&format!("op {OP_GUI_FADE_OUT} ")));
        assert_eq!(faded, which == 1);
        w.life(LIFE_TESLA_OPTION, [which, 0], 0);
        let t = &w.pod().tesla;
        assert_eq!(
            [t.fade_disabled, t.sound_disabled, t.easy_escape_disabled],
            [false; 3]
        );
    }
}

#[test]
fn only_a_tesla_pig_is_forced_into_sight() {
    for is_tesla in [false, true] {
        let mut by_life = World::new(KIND_PIG);
        let mut by_op = World::new(KIND_PIG);
        for w in [&mut by_life, &mut by_op] {
            unsafe { *w.pod().pig_ctx.is_tesla = is_tesla };
        }
        by_life.life(LIFE_FORCE_SIGHTING, [0, 0], 0);
        by_op.run(OP_FORCE_TESLA, 0, 0.0);
        assert_eq!(by_life.pod().tesla.sighting_forced(), is_tesla);
        assert_eq!(by_op.pod().tesla.sighting_forced(), is_tesla);
    }
}
