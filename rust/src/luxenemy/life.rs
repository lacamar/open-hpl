use super::a4_enemy as e;
use super::a4_state::{Base, H, Io, Table};
use super::ctx::{Ctx, Env, gv, s, sv};
use super::ffi::{CHost, OhplGa3Host};
use super::host::Host;
use super::machine::{Handler, Msg, Queue, STATE_LAST, update_state_machine};
use super::mover::MoverParams;
use super::{nav, save, water};
use crate::math::{Matrixf, v3};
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

pub const OP_NODE_CONTAINER: u32 = 130;
pub const OP_NO_NODE_CONTAINER: u32 = 131;
pub const OP_ASTAR_NEW: u32 = 132;
pub const OP_STATE_EVENT: u32 = 133;
pub const OP_PLAYER_IS_DETECTED: u32 = 134;
pub const POSE_BIPED: i32 = 0;

fn fill<T: Copy>(ps: &[*mut T], v: T) {
    ps.iter().for_each(|&p| s(p, v));
}

fn new(b: &mut Base, c: *mut Ctx, kind: i32, glow_max_dist: f32) {
    let Some(x) = (unsafe { c.as_mut() }) else {
        return;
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
    (b.align_ground_ray, b.anim_speed_dependant, b.hallucination) = (false, false, false);
    (b.use_animations, b.causes_sanity, b.causes_sanity_default) = (true, true, true);
    (b.use_move_anim_when_over, b.hallucination_end_dist) = (true, 3.0);
    b.glow_max_dist = glow_max_dist;
    e::init(b, c, kind);
}

fn free(b: &Base, nav_bits: u64) -> u64 {
    if let Some(c) = unsafe { b.c.as_mut() }
        && !c.queue.is_null()
    {
        drop(unsafe { Box::from_raw(c.queue) });
        c.queue = std::ptr::null_mut();
    }
    nav::destroy(nav_bits) as u64
}

fn setup_after_load(b: &Base) -> u64 {
    let bits = nav::create();
    let n = nav::ptr(bits);
    if let Some(c) = unsafe { b.c.as_mut() }
        && !n.is_null()
    {
        unsafe { nav::fill_ctx(n, c) };
    }
    bits
}

fn after_world_load(h: &H, nav_bits: u64) {
    let mut io = Io::new();
    h.call(OP_NODE_CONTAINER, &mut io);
    let nc = io.p[0];
    let astar = if nc.is_null() {
        h.q(OP_NO_NODE_CONTAINER);
        0
    } else {
        h.call(OP_ASTAR_NEW, &mut io);
        io.p[1] as usize
    };
    let n = nav::ptr(nav_bits);
    if !n.is_null() {
        unsafe {
            (*n).nc = nc as usize;
            (*n).astar = astar;
        }
    }
}

impl Handler for &H<'_> {
    fn event(&mut self, state: i32, ev: i32, msg: Option<&Msg>) -> bool {
        let mut io = Io::new();
        io.p[0] = msg.map_or(std::ptr::null_mut(), |m| {
            std::ptr::from_ref(m).cast_mut().cast()
        });
        (io.i[0], io.i[1]) = (state, ev);
        self.call(OP_STATE_EVENT, &mut io) != 0
    }
}

fn update_mover(c: &Ctx, a4: &H, ga3: &mut dyn Host, dt: f32) {
    if let Some(m) = unsafe { c.mover.as_mut() } {
        m.on_update(&MoverParams::of(c), dt, ga3);
        water::splash_on_step(a4, ga3);
    }
}

fn step(c: &Ctx, mut a4: &H, ga3: &mut dyn Host, which: i32, dt: f32) {
    if which == e::STEP_MOVER {
        return update_mover(c, a4, ga3, dt);
    }
    let mut x = Env::new(c, ga3);
    match which {
        e::STEP_CAN_SEE => x.update_can_see_player(dt),
        e::STEP_DETECTED => x.update_player_detected(|_| a4.q(OP_PLAYER_IS_DETECTED) != 0),
        e::STEP_IN_RANGE => x.update_player_in_range(),
        e::STEP_STUCK_DOOR => x.update_check_stuck_at_door(dt),
        e::STEP_LAST_POS => x.update_check_last_player_pos(dt),
        e::STEP_STATE_MACHINE => update_state_machine(&x.st(), c.queue, dt, &mut a4),
        e::STEP_CHAR_BODY => x.update_char_body(&MoverParams::of(c)),
        e::STEP_REGEN => x.update_regen_health(dt),
        _ => {}
    }
}

pub fn life(b: &mut Base, a4: &H, ga3: &mut dyn Host, nav_bits: u64, op: u32, io: &Io) -> u64 {
    match op {
        LIFE_NEW => new(b, io.p[0].cast(), io.i[0], io.f[0]),
        LIFE_FREE => return free(b, nav_bits),
        LIFE_SETUP_AFTER_LOAD => return setup_after_load(b),
        LIFE_AFTER_WORLD_LOAD => after_world_load(a4, nav_bits),
        LIFE_MAP_ENTER => {
            if let Some(c) = unsafe { b.c.as_ref() } {
                let feet = ga3.body_feet();
                sv(c.start_position, v3(feet.x, feet.y + 0.1, feet.z));
            }
        }
        LIFE_STEP => {
            if let Some(c) = unsafe { b.c.as_ref() } {
                step(c, a4, ga3, io.i[0], io.f[0]);
            }
        }
        LIFE_MOVE_ANIM => {
            if let Some(c) = unsafe { b.c.as_ref() }
                && let Some(m) = unsafe { c.mover.as_mut() }
            {
                m.update_move_animation(&MoverParams::of(c), ga3);
            }
        }
        LIFE_SET_ACTIVE => e::on_set_active(b, a4, io.i[0] != 0),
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
        _ => return save_op(b, a4, nav::ptr(nav_bits), op, &io.p),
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
    ga3: *const OhplGa3Host,
    op: u32,
    io: *const Io,
) -> u64 {
    let (Some(b), Some(a4), Some(ga3), Some(io)) =
        (unsafe { (b.as_mut(), a4.as_ref(), ga3.as_ref(), io.as_ref()) })
    else {
        return 0;
    };
    life(b, &H(a4), &mut CHost(ga3), ga3.nav, op, io)
}
