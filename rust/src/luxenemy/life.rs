use super::a4_enemy as e;
use super::a4_state::{Base, H, Io, Table};
use super::ctx::{Ctx, Env, s, sv};
use super::ffi::{CHost, OhplGa3Host};
use super::host::Host;
use super::machine::{Handler, Msg, Queue, STATE_LAST, update_state_machine};
use super::mover::MoverParams;
use super::nav;
use crate::math::v3;

pub const LIFE_NEW: u32 = 0;
pub const LIFE_FREE: u32 = 1;
pub const LIFE_SETUP_AFTER_LOAD: u32 = 2;
pub const LIFE_AFTER_WORLD_LOAD: u32 = 3;
pub const LIFE_MAP_ENTER: u32 = 4;
pub const LIFE_STEP: u32 = 5;

pub const OP_NODE_CONTAINER: u32 = 130;
pub const OP_NO_NODE_CONTAINER: u32 = 131;
pub const OP_ASTAR_NEW: u32 = 132;
pub const OP_STATE_EVENT: u32 = 133;
pub const OP_PLAYER_IS_DETECTED: u32 = 134;
pub const OP_MOVER_PARAMS: u32 = 135;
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

fn mover_params(a4: &H) -> MoverParams {
    let mut params = MoverParams::default();
    a4.qp(OP_MOVER_PARAMS, (&raw mut params).cast());
    params
}

fn step(c: &Ctx, mut a4: &H, ga3: &mut dyn Host, which: i32, dt: f32) {
    let mut x = Env::new(c, ga3);
    match which {
        e::STEP_CAN_SEE => x.update_can_see_player(dt),
        e::STEP_DETECTED => x.update_player_detected(|_| a4.q(OP_PLAYER_IS_DETECTED) != 0),
        e::STEP_IN_RANGE => x.update_player_in_range(),
        e::STEP_STUCK_DOOR => x.update_check_stuck_at_door(dt),
        e::STEP_LAST_POS => x.update_check_last_player_pos(dt),
        e::STEP_STATE_MACHINE => update_state_machine(&x.st(), c.queue, dt, &mut a4),
        e::STEP_CHAR_BODY => x.update_char_body(&mover_params(a4)),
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
        _ => {}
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
