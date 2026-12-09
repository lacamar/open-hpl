use super::a4_enemy as e;
use super::a4_state::{Base, H, Io, Table};
use super::ctx::{Ctx, s, sv};
use super::ffi::{CHost, OhplGa3Host};
use super::host::Host;
use super::machine::{Queue, STATE_LAST};
use super::nav;
use crate::math::v3;

pub const LIFE_NEW: u32 = 0;
pub const LIFE_FREE: u32 = 1;
pub const LIFE_SETUP_AFTER_LOAD: u32 = 2;
pub const LIFE_AFTER_WORLD_LOAD: u32 = 3;
pub const LIFE_MAP_ENTER: u32 = 4;

pub const OP_NODE_CONTAINER: u32 = 130;
pub const OP_NO_NODE_CONTAINER: u32 = 131;
pub const OP_ASTAR_NEW: u32 = 132;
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
    s(x.cur, STATE_LAST);
    s(x.prev, STATE_LAST);
    fill(&[x.look_count, x.check_door_count], 0.0);
    fill(&[x.damage_count, x.last_pos_count], 0.0);
    fill(&[x.forward_speed, x.backward_speed, x.fov_mul], 1.0);
    fill(&[x.forward_acc, x.forward_deacc], 1.0);
    fill(&[x.los_count, x.cur_patrol], 0);
    fill(&[x.attack_hit_counter], 0);
    s(x.pose, POSE_BIPED);
    fill(&[x.can_see, x.detected, x.in_range, x.stuck_at_door], false);
    fill(&[x.is_seen_by_player, x.disabled, x.blind], false);
    s(x.skip_visibility_handicaps, false);
    sv(x.last_known, v3(0.0, 0.0, 0.0));
    s(x.in_darkness_light_level, 0.35);
    s(x.crouch_visible_range_mul, 0.5);
    b.sound_state = e::SOUND_SILENT;
    b.cur_sound = std::ptr::null_mut();
    b.cur_anim = std::ptr::null_mut();
    b.ambient_count = 0.0;
    b.glow_alpha = 0.0;
    b.glow_update_count = 0.0;
    b.ground_ray_count = 0.0;
    b.align_ground_ray = false;
    b.anim_speed_dependant = false;
    b.hallucination = false;
    b.use_animations = true;
    b.causes_sanity = true;
    b.causes_sanity_default = true;
    b.use_move_anim_when_over = true;
    b.anim_speed_mul = 1.0;
    b.hallucination_end_dist = 3.0;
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
