use super::a4_enemy as e;
use super::a4_state::{Base, Ga3Via, H, Io, OP_MESH_SET_ACTIVE, Table};
use super::ctx::{Ctx, Env, g, gv, s, sv};
use super::en1::{self, KIND_LURKER, KIND_PIG, Pod};
use super::engine::{Game, MESSAGE_ERROR, force_tesla_sighting, message};
use super::grunt::{self, GruntHandler};
use super::host::Host;
use super::machine::{Handler, Msg, Queue, STATE_LAST, update_state_machine};
use super::manpig::{MSG_CHANGE_POSE, S_ATTACK_SHORT, S_BREAK_DOOR, S_IDLE, S_PATROL};
use super::manpig::{PigHandler, update_check_in_lantern};
use super::mover::{MOVE_NONE, MoverParams, MoverState};
use super::nav::OP_DRAW;
use super::waterlurker::{self, WlHandler};
use super::{nav, pathfinder, save, tesla, water};
use crate::engine_api::{body::Body, char::Char};
use crate::math::{Matrixf, Vector3f, v3};
use crate::resources::vars::Vars;
use crate::system::serialize::lookup;
use std::ffi::c_void;

pub const LIFE_NEW: u32 = 0;
pub const LIFE_FREE: u32 = 1;
pub const LIFE_SETUP_AFTER_LOAD: u32 = 2;
pub const LIFE_AFTER_WORLD_LOAD: u32 = 3;
pub const LIFE_MAP_ENTER: u32 = 4;
pub const LIFE_STEP: u32 = 5;
pub const LIFE_SAVE: u32 = 6;
pub const LIFE_LOAD: u32 = 7;
pub const LIFE_SETUP_SAVE: u32 = 8;
pub const LIFE_MOVE_ANIM: u32 = 9;
pub const LIFE_NAV_STATE: u32 = 10;
pub const LIFE_NODE_CONTAINER: u32 = 11;
pub const LIFE_SET_ACTIVE: u32 = 12;
pub const LIFE_DIST_TO_PLAYER: u32 = 13;
pub const LIFE_PLAYER_TOWARD_AMOUNT: u32 = 14;
pub const LIFE_SEEN_BY_PLAYER: u32 = 15;
pub const LIFE_IN_FOV_AT_FEET: u32 = 16;
pub const LIFE_VISIBLE_AT_FEET: u32 = 17;
pub const LIFE_CLOSEST_FOOD: u32 = 18;
pub const LIFE_DAMAGE_SHAPE_MATRIX: u32 = 19;
pub const LIFE_END: u32 = 20;
pub const LIFE_INSTANCE_VARS: u32 = 21;
pub const LIFE_CHANGE_POSE: u32 = 22;
pub const LIFE_TESLA_OPTION: u32 = 23;
pub const LIFE_FORCE_SIGHTING: u32 = 24;
pub const LIFE_IN_RANGE_OF_FOOD: u32 = 25;
pub const LIFE_DISABLE_TRIGGERS: u32 = 26;
pub const LIFE_RENDER_SOLID: u32 = 27;
pub const LIFE_CREATE_SAVE: u32 = 28;
pub const LIFE_UPDATE: u32 = 29;
pub const LIFE_GIVE_DAMAGE: u32 = 30;
pub const LIFE_SHOW_PLAYER_POSITION: u32 = 31;
pub const LIFE_ALERT_OF_PLAYER_PRESENCE: u32 = 32;
pub const LIFE_CHANGE_STATE: u32 = 33;
pub const LIFE_SEND_MESSAGE: u32 = 34;
pub const LIFE_PLAY_ANIM: u32 = 35;
pub const LIFE_RESET_PROPERTIES: u32 = 36;
pub const LIFE_NAV_STOP: u32 = 37;
pub const LIFE_DEBUG_STATS: u32 = 38;

const POSE_CHANGE_DELAY: f32 = 0.5;
const DRAW_BODY: i32 = 2;
const DRAW_SHAPE: i32 = 3;
const DRAW_LAST_KNOWN: i32 = 4;
const DRAW_SIGHT_RANGE: i32 = 5;
const MOVE_SPEED_WALK: i32 = 0;
const DARKNESS_MAX_PLAYER_SPEED: f32 = 0.05;

pub const OP_NODE_CONTAINER: u32 = 130;
pub const OP_NO_NODE_CONTAINER: u32 = 131;
pub const POSE_BIPED: i32 = 0;

fn fill<T: Copy>(ps: &[*mut T], v: T) {
    ps.iter().for_each(|&p| s(p, v));
}

fn new(b: &mut Base, io: &Io) -> *mut Pod {
    let ([c, in_lantern, disable_triggers], kind) = (io.p, io.i[0]);
    let c = c.cast::<Ctx>();
    let Some(x) = (unsafe { c.as_mut() }) else {
        return std::ptr::null_mut();
    };
    x.queue = Box::into_raw(Box::<Queue>::default());
    s(x.next, 0);
    fill(&[x.cur, x.prev], STATE_LAST);
    fill(&[x.look_count, x.check_door_count], 0.0);
    fill(&[x.damage_count, x.last_pos_count], 0.0);
    fill(&[x.forward_speed, x.backward_speed, x.fov_mul], 1.0);
    fill(&[x.forward_acc, x.forward_deacc], 1.0);
    fill(&[x.los_count, x.cur_patrol, x.attack_hit_counter], 0);
    s(x.pose, POSE_BIPED);
    fill(&[x.can_see, x.detected, x.in_range, x.stuck_at_door], false);
    fill(&[x.is_seen_by_player, x.disabled, x.blind], false);
    s(x.skip_visibility_handicaps, false);
    sv(x.last_known, v3(0.0, 0.0, 0.0));
    s(x.in_darkness_light_level, 0.35);
    s(x.crouch_visible_range_mul, 0.5);
    (b.cur_sound, b.cur_anim) = (std::ptr::null_mut(), std::ptr::null_mut());
    (b.sound_state, b.ambient_count, b.glow_alpha) = (e::SOUND_SILENT, 0.0, 0.0);
    (b.glow_update_count, b.ground_ray_count, b.anim_speed_mul) = (0.0, 0.0, 1.0);
    let lurker = kind == KIND_LURKER;
    (b.align_ground_ray, b.anim_speed_dependant, b.hallucination) = (!lurker, false, false);
    (b.use_animations, b.causes_sanity, b.causes_sanity_default) = (!lurker, !lurker, !lurker);
    (b.use_move_anim_when_over, b.hallucination_end_dist) = (true, 3.0);
    b.glow_max_dist = io.f[0];
    e::init(b, c, kind);
    unsafe {
        en1::new(
            kind,
            c,
            &raw mut b.causes_sanity,
            in_lantern.cast(),
            disable_triggers.cast(),
        )
    }
}

fn free(b: &Base, h: &H) {
    if let Some(c) = unsafe { b.c.as_mut() }
        && !c.queue.is_null()
    {
        drop(unsafe { Box::from_raw(c.queue) });
        c.queue = std::ptr::null_mut();
    }
    nav::destroy(h.0.nav);
    unsafe { en1::free(h.0.en) };
}

fn setup_after_load(b: &Base, h: &H, ga3: &mut dyn Host) -> u64 {
    let bits = nav::create();
    let n = nav::ptr(bits);
    if let Some(c) = unsafe { b.c.as_mut() }
        && !n.is_null()
    {
        unsafe { nav::fill_ctx(n, c) };
    }
    if !b.c.is_null() {
        e::set_move_speed(b, MOVE_SPEED_WALK);
    }
    match b.kind {
        KIND_LURKER => hide_lurker(h),
        KIND_PIG if unsafe { (*h.0.en).is_tesla() } => tesla::hide(ga3),
        _ => {}
    }
    bits
}

fn hide_lurker(h: &H) {
    h.qi(OP_MESH_SET_ACTIVE, 0);
}

fn after_world_load(b: &Base, h: &H, ga3: &mut dyn Host) {
    let mut io = Io::new();
    h.call(OP_NODE_CONTAINER, &mut io);
    let [container, graph, _] = io.p.map(|p| p as usize);
    if container == 0 {
        h.q(OP_NO_NODE_CONTAINER);
    }
    let n = nav::ptr(h.0.nav);
    if !n.is_null() {
        unsafe { ((*n).nc, (*n).graph) = (container, graph) };
    }
    if b.kind == KIND_PIG {
        unsafe { (*h.0.en).store_light_colors(ga3) };
    }
}

struct EnemyHandler<'a, 'b> {
    e: &'a mut Env<'b>,
    kind: i32,
    en: *const Pod,
}

impl Handler for EnemyHandler<'_, '_> {
    fn event(&mut self, state: i32, ev: i32, msg: Option<&Msg>) -> bool {
        let e = &mut *self.e;
        match self.kind {
            KIND_PIG => {
                let p = unsafe { &(*self.en).pig_ctx };
                PigHandler { e, p }.event(state, ev, msg)
            }
            KIND_LURKER => {
                let w = unsafe { &(*self.en).wl };
                WlHandler { e, w }.event(state, ev, msg)
            }
            _ => GruntHandler { e }.event(state, ev, msg),
        }
    }
}

fn player_is_detected(x: &mut Env, kind: i32, en: *const Pod) -> bool {
    if kind == KIND_LURKER {
        waterlurker::player_is_detected(x, unsafe { &(*en).wl })
    } else {
        grunt::player_is_detected(x)
    }
}

fn update_specific(x: &mut Env, kind: i32, en: *mut Pod, dt: f32) {
    if kind == KIND_PIG {
        unsafe {
            en1::update_tesla(en, x, dt);
            update_check_in_lantern(x, &(*en).pig_ctx, dt);
        }
    }
}

fn set_active(b: &mut Base, h: &H, ga3: &mut dyn Host, on: bool) {
    e::on_set_active(b, h, on);
    match b.kind {
        KIND_LURKER => hide_lurker(h),
        KIND_PIG => unsafe { en1::set_tesla_active(h.0.en, ga3, on) },
        _ => {}
    }
}

fn change_pose(b: &Base, h: &H, ga3: &mut dyn Host, pose: i32, send_message: bool) {
    let Some(c) = (unsafe { b.c.as_ref() }) else {
        return;
    };
    if g(c.pose) == pose {
        return;
    }
    let body = Game::fetch(h).and_then(|game| unsafe { Char::from_body(game.body) });
    if let Some(body) = body {
        body.stop_movement();
        body.set_move_delay(POSE_CHANGE_DELAY);
    }
    update_move_animation(c, ga3);
    s(c.pose, pose);
    if let Some(n) = unsafe { nav::ptr(h.0.nav).as_mut() } {
        n.mover.move_state = MOVE_NONE;
    }
    update_move_animation(c, ga3);
    if send_message {
        let zero = v3(0.0, 0.0, 0.0);
        Env::new(c, ga3).send(MSG_CHANGE_POSE, 0.0, false, zero, 0.0, pose);
    }
}

fn update_move_animation(c: &Ctx, ga3: &mut dyn Host) {
    if let Some(m) = unsafe { c.mover.as_mut() } {
        m.update_move_animation(&MoverParams::of(c), ga3);
    }
}

fn in_range_of_food(h: &H, food: usize) -> bool {
    let body = Game::fetch(h).and_then(|game| unsafe { Char::from_body(game.body) });
    let (Some(body), Some(en)) = (body, unsafe { h.0.en.as_ref() }) else {
        return false;
    };
    let food = unsafe { Body::from_entity(food) };
    en.in_range_of_food(food.local_position().y - body.feet_position().y)
}

fn disable_triggers(b: &Base) {
    if let Some(c) = unsafe { b.c.as_ref() }
        && b.kind != KIND_LURKER
        && g(c.cur) != S_IDLE
    {
        e::change_state(b, S_PATROL);
    }
}

fn sight_range(c: &Ctx, ga3: &mut dyn Host) -> f32 {
    let crouching = ga3.player_crouch();
    let in_dark = ga3.player_light_level() < g(c.in_darkness_light_level)
        && ga3.player_avg_speed() < DARKNESS_MAX_PLAYER_SPEED;
    let range = g(if in_dark {
        c.darkness_sight_range
    } else {
        c.sight_range
    });
    if crouching {
        range * g(c.crouch_visible_range_mul)
    } else {
        range
    }
}

fn render_solid(b: &Base, h: &H, ga3: &mut dyn Host) {
    let Some(c) = (unsafe { b.c.as_ref() }) else {
        return;
    };
    let lurker = b.kind == KIND_LURKER;
    let body = ga3.body_pos();
    if let Some(n) = unsafe { nav::ptr(h.0.nav).as_ref() } {
        unsafe { nav::render_debug(n, h, body) };
    }
    let draw = |kind: i32, matrix: *mut Matrixf, pos: Vector3f, radius: f32, rgba: [f32; 4]| {
        let mut io = Io::new();
        (io.i[0], io.p[0]) = (kind, matrix.cast());
        io.f[..3].copy_from_slice(&[pos.x, pos.y, pos.z]);
        io.f[6] = radius;
        io.f[7..11].copy_from_slice(&rgba);
        h.call(OP_DRAW, &mut io);
    };
    let (none, origin) = (std::ptr::null_mut(), v3(0.0, 0.0, 0.0));
    let last_known = gv(c.last_known);
    draw(DRAW_LAST_KNOWN, none, last_known, 0.3, [1.0, 0.0, 0.0, 1.0]);
    let range = sight_range(c, ga3);
    draw(DRAW_SIGHT_RANGE, none, body, range, [0.0, 1.0, 1.0, 1.0]);
    if lurker {
        draw(DRAW_BODY, none, origin, 0.0, [1.0; 4]);
    }
    let state = g(c.cur);
    if state == S_ATTACK_SHORT || (lurker && state == S_BREAK_DOOR) {
        let mut matrix = e::damage_shape_matrix(h, v3(0.0, 0.0, 1.0));
        draw(
            DRAW_SHAPE,
            &raw mut matrix,
            origin,
            0.0,
            [1.0, 0.0, 0.0, 1.0],
        );
    }
}

fn debug_stats(b: &Base, h: &H, ga3: &mut dyn Host) -> [f32; 4] {
    let stuck = unsafe { nav::ptr(h.0.nav).as_ref() }.map_or(0.0, |n| n.mover.stuck_counter);
    let speed_mul = unsafe { b.c.as_ref() }
        .and_then(|c| unsafe { c.mover.as_ref() }.map(|m| (c, m)))
        .map_or(1.0, |(c, m)| {
            m.calculate_speed_mul(&MoverParams::of(c), ga3)
        });
    [
        stuck,
        MoverState::move_speed(ga3),
        MoverState::wanted_speed_amount(ga3),
        speed_mul,
    ]
}

fn send_message(b: &Base, ga3: &mut dyn Host, io: &Io) {
    if let Some(c) = unsafe { b.c.as_ref() } {
        let [ty, local, int, _] = io.i;
        let [time, x, y, z, float, ..] = io.f;
        Env::new(c, ga3).send(ty, time, local != 0, v3(x, y, z), float, int);
    }
}

fn create_save(kind: i32) -> u64 {
    let name: &[u8] = match kind {
        KIND_PIG => b"cLuxEnemy_ManPig_SaveData",
        KIND_LURKER => b"cLuxEnemy_WaterLurker_SaveData",
        _ => b"cLuxEnemy_Grunt_SaveData",
    };
    lookup(name)
        .and_then(|class| class.create)
        .map_or(0, |create| unsafe { create() } as u64)
}

fn load_instance_vars(b: &Base, h: &H, vars: *const Vars) {
    if let (Some(en), Some(vars)) = unsafe { (h.0.en.as_mut(), vars.as_ref()) } {
        for error in en.load_instance(b.kind, vars) {
            message(h, MESSAGE_ERROR, &error);
        }
    }
}

fn update_mover(c: &Ctx, a4: &H, ga3: &mut dyn Host, dt: f32) {
    if let Some(m) = unsafe { c.mover.as_mut() } {
        m.on_update(&MoverParams::of(c), dt, ga3);
        water::splash_on_step(a4, ga3);
    }
}

fn step(c: &Ctx, kind: i32, a4: &H, ga3: &mut dyn Host, which: i32, dt: f32) {
    if which == e::STEP_MOVER {
        return update_mover(c, a4, ga3, dt);
    }
    let (mut x, en) = (Env::new(c, ga3), a4.0.en);
    match which {
        e::STEP_PF => pathfinder::update_moving(&mut x),
        e::STEP_CAN_SEE => x.update_can_see_player(dt),
        e::STEP_DETECTED => x.update_player_detected(|x| player_is_detected(x, kind, en)),
        e::STEP_IN_RANGE => x.update_player_in_range(),
        e::STEP_STUCK_DOOR => x.update_check_stuck_at_door(dt),
        e::STEP_LAST_POS => x.update_check_last_player_pos(dt),
        e::STEP_STATE_MACHINE => {
            let (st, e) = (x.st(), &mut x);
            update_state_machine(&st, c.queue, dt, &mut EnemyHandler { e, kind, en });
        }
        e::STEP_SPECIFIC => update_specific(&mut x, kind, en, dt),
        e::STEP_CHAR_BODY => x.update_char_body(&MoverParams::of(c)),
        e::STEP_REGEN => x.update_regen_health(dt),
        _ => {}
    }
}

pub fn life(b: &mut Base, a4: &H, ga3: &mut dyn Host, op: u32, io: &Io) -> u64 {
    match op {
        LIFE_NEW => return new(b, io) as u64,
        LIFE_END => {
            if let Some(en) = unsafe { a4.0.en.as_mut() } {
                en.reset_tesla(ga3);
            }
        }
        LIFE_FREE => free(b, a4),
        LIFE_SETUP_AFTER_LOAD => return setup_after_load(b, a4, ga3),
        LIFE_AFTER_WORLD_LOAD => after_world_load(b, a4, ga3),
        LIFE_INSTANCE_VARS => load_instance_vars(b, a4, io.p[0].cast()),
        LIFE_MAP_ENTER => {
            if let Some(c) = unsafe { b.c.as_ref() } {
                let feet = ga3.body_feet();
                sv(c.start_position, v3(feet.x, feet.y + 0.1, feet.z));
            }
        }
        LIFE_STEP => {
            if let Some(c) = unsafe { b.c.as_ref() } {
                step(c, b.kind, a4, ga3, io.i[0], io.f[0]);
            }
        }
        LIFE_MOVE_ANIM => {
            if let Some(c) = unsafe { b.c.as_ref() }
                && let Some(m) = unsafe { c.mover.as_mut() }
            {
                m.update_move_animation(&MoverParams::of(c), ga3);
            }
        }
        LIFE_SET_ACTIVE => set_active(b, a4, ga3, io.i[0] != 0),
        LIFE_CHANGE_POSE => change_pose(b, a4, ga3, io.i[0], io.i[1] != 0),
        LIFE_TESLA_OPTION => {
            if let Some(en) = unsafe { a4.0.en.as_mut() } {
                en.set_tesla_option(ga3, io.i[0], io.i[1] != 0);
            }
        }
        LIFE_FORCE_SIGHTING => force_tesla_sighting(a4),
        LIFE_IN_RANGE_OF_FOOD => return in_range_of_food(a4, io.p[0] as usize).into(),
        LIFE_DISABLE_TRIGGERS => disable_triggers(b),
        LIFE_RENDER_SOLID => render_solid(b, a4, ga3),
        LIFE_UPDATE => e::on_update(b, a4, io.f[0]),
        LIFE_GIVE_DAMAGE => e::give_damage(b, a4, io.f[0], io.i[0]),
        LIFE_SHOW_PLAYER_POSITION => e::show_player_position(b, a4),
        LIFE_ALERT_OF_PLAYER_PRESENCE => e::alert_of_player_presence(b, a4),
        LIFE_CHANGE_STATE => e::change_state(b, io.i[0]),
        LIFE_SEND_MESSAGE => send_message(b, ga3, io),
        LIFE_PLAY_ANIM => {
            e::play_anim(
                b,
                a4,
                io.p[0],
                io.i[0] != 0,
                io.f[0],
                false,
                1.0,
                false,
                true,
                true,
            );
        }
        LIFE_RESET_PROPERTIES => e::reset_properties(b, a4),
        LIFE_NAV_STOP => nav::stop(a4.0.nav),
        LIFE_DEBUG_STATS => s(io.p[0].cast(), debug_stats(b, a4, ga3)),
        LIFE_CREATE_SAVE => return create_save(b.kind),
        LIFE_SEEN_BY_PLAYER => return e::is_seen_by_player(b, a4).into(),
        LIFE_IN_FOV_AT_FEET => return e::in_player_fov_at_feet(a4, gv(io.p[0].cast())).into(),
        LIFE_VISIBLE_AT_FEET => {
            return e::visible_to_player_at_feet(b, a4, gv(io.p[0].cast())).into();
        }
        LIFE_CLOSEST_FOOD => return e::closest_food(a4, io.f[0], io.f[1]) as u64,
        LIFE_DAMAGE_SHAPE_MATRIX => s(
            io.p[0].cast::<Matrixf>(),
            e::damage_shape_matrix(a4, gv(io.p[1].cast())),
        ),
        LIFE_DIST_TO_PLAYER | LIFE_PLAYER_TOWARD_AMOUNT => {
            if let Some(c) = unsafe { b.c.as_ref() } {
                let mut x = Env::new(c, ga3);
                let v = if op == LIFE_DIST_TO_PLAYER {
                    x.dist_to_player()
                } else {
                    x.player_movement_toward_enemy_amount()
                };
                s(io.p[0].cast::<f32>(), v);
            }
        }
        _ => return save_op(b, a4, nav::ptr(a4.0.nav), op, &io.p),
    }
    0
}

fn save_op(b: &mut Base, a4: &H, n: *mut nav::Nav, op: u32, p: &[*mut c_void; 3]) -> u64 {
    unsafe {
        match op {
            LIFE_SAVE | LIFE_LOAD => {
                if let (Some(c), Some(x)) = (b.c.as_ref(), p[0].cast::<save::SaveIn>().as_ref()) {
                    if op == LIFE_SAVE {
                        save::save(b, c, a4, n, x);
                    } else {
                        save::load(b, c, a4, n, x);
                    }
                }
            }
            LIFE_SETUP_SAVE => save::setup(a4, n, p[0].cast()),
            LIFE_NAV_STATE => save::nav_state(n, p[0].cast()),
            LIFE_NODE_CONTAINER => return n.as_ref().map_or(0, |n| n.nc as u64),
            _ => {}
        }
    }
    0
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_ae_life(
    b: *mut Base,
    a4: *const Table,
    op: u32,
    io: *const Io,
) -> u64 {
    let (Some(b), Some(a4), Some(io)) = (unsafe { (b.as_mut(), a4.as_ref(), io.as_ref()) }) else {
        return 0;
    };
    let h = H(a4);
    life(b, &h, &mut Ga3Via(&h), op, io)
}
