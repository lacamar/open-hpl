use super::a4_enemy as e;
use super::a4_state::Ga3Via;
use super::a4_state::{
    self as a4, Base, H, Io as A4Io, OP_ANIM_SET_SPEED as HOST_ANIM_SPEED, OP_BODY_RIGHT_UP_FWD,
    OP_BODY_SET_FEET, OP_CALLBACK_DEATH, OP_CAM_POS, OP_FRUSTUM_BODY, OP_MESH_VISIBLE,
    OP_SOUND_EXISTS, OP_SOUND_ID, OP_STEP_SIZE as HOST_STEP_SIZE,
};
use super::ctx::g;
use super::en1::{KIND_LURKER, KIND_PIG, Pod};
use super::grunt::{
    ANIM_BREAK_DOOR, ANIM_DEAD, ANIM_FLINCH, ANIM_IDLE_EXTRA, ANIM_NOTICE, ANIM_SWING_CLAWS,
    ANIM_SWING_LAUNCH,
};
use super::host::*;
use super::machine::MSG_HELP_ME;
use super::manpig::*;
use super::mover::{ANIM_BACKWARD, ANIM_IDLE, ANIM_RUN, ANIM_WALK};
use super::nav::{self, OP_NODE_USED_AS_GOAL, get_ptr, node_pos};
use super::save::{OP_PART_COUNT, OP_PATROL_NODE, PART_LIGHTS, PART_PATROL};
use super::tesla::*;
use super::water::{OP_WATER_SPLASH, SPLASH_PS};
use super::waterlurker::{OP_WL_DEBUG, OP_WL_FOOD_BITE, OP_WL_SPLASH};
use super::{dist3, host::v_of as vec_of};
use crate::engine_api::{body::Body, char::Char, ent::Ent};
use crate::luxfx::ffi12::ohpl_a12b_music_enemy;
use crate::luxmap::a7_ffi::Ctx as MapCtx;
use crate::luxmap::mhelper::check_line_of_sight;
use crate::luxmap::mmap::{Broadcast, M};
use crate::math::bv::{Bv, BvObj};
use crate::math::ffi_bv::{ohpl_bv_intersect, ohpl_bv_point_inside};
use crate::math::{Vector3f, add3, mul3, normalized, sub3, v3};
use crate::string::float_to_string;
use std::ffi::{CStr, CString, c_void};

pub const OP_GAME: u32 = 154;
pub const OP_MESH_SET_VISIBLE: u32 = 170;
pub const OP_MESH_ILLUMINATION: u32 = 171;
pub const OP_LIGHT_COLOR: u32 = 172;
pub const OP_SET_LIGHT_COLOR: u32 = 173;
pub const OP_LIGHTS_VISIBLE: u32 = 174;
pub const OP_FX_RESET: u32 = 175;
pub const OP_FADE_ALPHA: u32 = 176;
pub const OP_GUI_PLAY: u32 = 177;
pub const OP_GUI_VALID: u32 = 178;
pub const OP_GUI_VOLUME: u32 = 179;
pub const OP_GUI_FADE_OUT: u32 = 180;

const FRUSTUM_INSIDE: i32 = 2;
const NEAR_VIEW_DIST: f32 = 2.25;
const SIDE_SAMPLE: f32 = 0.4;
const GUI_FADE_OUT_SPEED: f32 = 2.0;
pub const OP_BODY_BV: u32 = 155;
pub const OP_CHAR_SET_ACTIVE: u32 = 156;
pub const OP_TERROR: u32 = 157;
pub const OP_ATTACH_ENTITY: u32 = 158;
pub const OP_SWING_DOOR: u32 = 159;
pub const OP_MESSAGE: u32 = 160;
pub const OP_SOUND_PLAY: u32 = 161;
pub const OP_ACTIVATE_SOUND_MADE: u32 = 162;
pub const OP_DEACTIVATE: u32 = 163;
pub const OP_FOOD_BODY: u32 = 165;
pub const OP_BODY_IMPULSE: u32 = 166;
pub const OP_FOOD_DAMAGE: u32 = 167;

pub const TERROR_SET: i32 = 0;
pub const TERROR_ADD_ENEMY: i32 = 1;
pub const TERROR_REMOVE_ENEMY: i32 = 2;

pub const MESSAGE_DEBUG: i32 = 0;
pub const MESSAGE_PROGRESS: i32 = 1;
pub const MESSAGE_FATAL: i32 = 2;
pub const MESSAGE_ERROR: i32 = 3;

const BV_OF_BODY: i32 = 0;
const BV_OF_CHARACTER: i32 = 1;

const SPLASH_EAT: i32 = 2;
const FOOD_REACH: f32 = 3.5;
const BITE_STRENGTH: i32 = 10;
const BITE_PULL: f32 = 2.5;
const BREAK_DOOR_ATTACK: i32 = 2;
const BREAK_DOOR_DAMAGE_MUL: f32 = 20.0;

#[repr(C)]
pub struct Game {
    pub map: *mut MapCtx,
    pub body: usize,
    pub player: usize,
    pub attack_size: *mut c_void,
    pub normal_damage: *mut c_void,
    pub door_damage: *mut c_void,
    pub name: *const u8,
    pub name_len: usize,
    pub music: u64,
    pub terror: f32,
    pub light_level: f32,
    pub avg_speed: f32,
    pub player_health: f32,
    pub player_dead: bool,
    pub lantern: bool,
    pub crouching: bool,
    pub triggers_disabled: bool,
    pub activate_sound_allowed: bool,
    pub active: bool,
}

const _: () = assert!(size_of::<Game>() == 96);

impl Game {
    pub fn empty() -> Self {
        Self {
            map: std::ptr::null_mut(),
            body: 0,
            player: 0,
            attack_size: std::ptr::null_mut(),
            normal_damage: std::ptr::null_mut(),
            door_damage: std::ptr::null_mut(),
            name: std::ptr::null(),
            name_len: 0,
            music: 0,
            terror: 0.0,
            light_level: 0.0,
            avg_speed: 0.0,
            player_health: 0.0,
            player_dead: false,
            lantern: false,
            crouching: false,
            triggers_disabled: false,
            activate_sound_allowed: false,
            active: false,
        }
    }

    pub(super) fn fetch(h: &H) -> Option<Self> {
        let mut game = Self::empty();
        (h.qp(OP_GAME, (&raw mut game).cast()) != 0).then_some(game)
    }

    fn enemy_name(&self) -> &[u8] {
        if self.name.is_null() {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(self.name, self.name_len) }
    }

    fn map(&self) -> M {
        unsafe { M::new(self.map) }
    }
}

pub struct Door {
    id: i32,
    body: usize,
    main: usize,
}

fn c_text(text: &[u8]) -> CString {
    let end = text.iter().position(|&b| b == 0).unwrap_or(text.len());
    CString::new(text.get(..end).unwrap_or(text)).unwrap_or_default()
}

pub fn message(h: &H, kind: i32, text: &[u8]) {
    let text = c_text(text);
    h.pi(OP_MESSAGE, text.as_ptr().cast_mut().cast(), kind);
}

fn play_sound(h: &H, name: &[u8]) -> *mut c_void {
    let name = c_text(name);
    let mut io = A4Io::new();
    io.p[0] = name.as_ptr().cast_mut().cast();
    h.call(OP_SOUND_PLAY, &mut io);
    io.p[1]
}

fn base<'a>(h: &H) -> &'a mut Base {
    unsafe { &mut *h.0.base }
}

fn pod<'a>(h: &H) -> &'a mut Pod {
    unsafe { &mut *h.0.en }
}

fn bounds(h: &H, kind: i32, object: usize) -> *mut Bv {
    let mut io = A4Io::new();
    (io.p[0], io.i[0]) = (object as *mut c_void, kind);
    h.call(OP_BODY_BV, &mut io);
    unsafe { &raw mut (*io.p[1].cast::<BvObj>()).bv }
}

pub fn anim_name(kind: i32, n: i32, pig: bool, fleeing: bool, pose: i32) -> String {
    let pose_suffix = match pose {
        0 => "Biped",
        1 => "Quadruped",
        _ => "",
    };
    let suffix = if pig { pose_suffix } else { "" };
    match kind {
        ANIM_BACKWARD => "Backward".into(),
        ANIM_IDLE => format!("Idle{suffix}"),
        ANIM_WALK => format!("Walk{suffix}"),
        ANIM_RUN if pig && fleeing => format!("Flee{suffix}"),
        ANIM_RUN => format!("Run{suffix}"),
        ANIM_IDLE_EXTRA => format!("IdleExtra{n}"),
        ANIM_NOTICE => format!("Notice{n}"),
        ANIM_BREAK_DOOR => "BreakDoor".into(),
        ANIM_SWING_CLAWS => format!("SwingClaws0{n}"),
        ANIM_SWING_LAUNCH => "SwingLaunch".into(),
        ANIM_FLINCH => "Flinch".into(),
        ANIM_DEAD | ANIM_DEAD_PLAIN => "Dead".into(),
        ANIM_IDLE_EXTRA_POSE => format!("Idle{pose_suffix}Extra{n}"),
        ANIM_NOTICE_POSE => format!("Notice{pose_suffix}"),
        ANIM_THREAT_LOOP => format!("ThreatLoop{pose_suffix}"),
        ANIM_ATTACK_POSE => format!("Attack{pose_suffix}{n}"),
        ANIM_BITE => format!("Bite{pose_suffix}"),
        ANIM_CHARGE => format!("Charge{pose_suffix}"),
        ANIM_FLINCH_POSE => format!("Flinch{pose_suffix}"),
        _ => String::new(),
    }
}

fn play_anim(h: &H, io: &Io) -> bool {
    let b = base(h);
    let pose = g(unsafe { (*b.c).pose });
    let name = if io.i[0] == ANIM_PATROL_NODE {
        patrol_animation(h, io.i[1])
    } else {
        let (pig, fleeing) = (b.kind == KIND_PIG, pod(h).move_type != 0);
        c_text(anim_name(io.i[0], io.i[1], pig, fleeing, pose).as_bytes())
    };
    let [_, _, looped, by_speed, sync, _, use_move, _] = io.i.map(|v| v != 0);
    e::play_anim_impl(
        b,
        h,
        name.as_ptr().cast_mut().cast(),
        looped,
        io.f[0],
        by_speed,
        io.f[1],
        sync,
        use_move,
    )
}

fn character(h: &H, body: usize, op: u32, io: &mut Io) {
    let Some(c) = (unsafe { Char::from_body(body) }) else {
        return;
    };
    match op {
        OP_BODY_POS => io.v[0] = a_of(c.position()),
        OP_BODY_LAST_POS => io.v[0] = a_of(c.last_position()),
        OP_BODY_FEET => io.v[0] = a_of(c.feet_position()),
        OP_BODY_SIZE => io.v[0] = a_of(c.size()),
        OP_BODY_FORWARD => io.v[0] = a_of(c.forward()),
        OP_BODY_YAW => io.f[0] = c.yaw(),
        OP_BODY_MOVE_SPEED_FWD => io.f[0] = c.forward_speed(),
        OP_BODY_MOVE_DELAY => io.f[0] = c.move_delay(),
        OP_BODY_VELOCITY => io.v[0] = a_of(c.velocity(io.f[0])),
        OP_BODY_MOVE_FWD => c.move_forward(1.0),
        OP_BODY_ADD_YAW => c.add_yaw(io.f[0]),
        OP_BODY_SET_SPEEDS => {
            let [max, max_back, acc, deacc] = io.f;
            c.set_max_move_speed(0, max, max_back);
            c.set_forward_acc(acc, deacc);
        }
        OP_BODY_BV_RADIUS => {
            io.f[0] = unsafe { (*bounds(h, BV_OF_CHARACTER, body)).radius() };
        }
        _ => {}
    }
}

fn overlapping_doors(h: &H, game: &Game) -> Vec<Door> {
    let own = bounds(h, BV_OF_CHARACTER, game.body);
    let mut doors = Vec::new();
    for entity in game.map().entities() {
        let mut i = 0;
        loop {
            let mut io = A4Io::new();
            (io.p[0], io.i[0]) = (entity as *mut c_void, i);
            if h.call(OP_SWING_DOOR, &mut io) <= i {
                break;
            }
            i += 1;
            let (body, main) = (io.p[1] as usize, io.p[2] as usize);
            if unsafe { Body::from_entity(body) }.mass() == 0.0
                || !unsafe { ohpl_bv_intersect(own, bounds(h, BV_OF_BODY, body)) }
            {
                continue;
            }
            doors.push(Door {
                id: io.i[1],
                body,
                main,
            });
        }
    }
    doors
}

fn attach_position(h: &H, game: &Game, id: i32) -> Vector3f {
    let entity = game.map().entity_by_id(id);
    if entity == 0 {
        return v3(0.0, 0.0, 0.0);
    }
    let mut io = A4Io::new();
    io.p[0] = entity as *mut c_void;
    h.call(OP_ATTACH_ENTITY, &mut io);
    unsafe { Ent::from_entity(io.p[1] as usize) }.world_position()
}

fn point_in_box(point: [f32; 3], size: [f32; 3], pos: [f32; 3]) -> bool {
    let mut bv = Bv::new();
    bv.set_size(v_of(size));
    bv.set_position(v_of(pos));
    unsafe { ohpl_bv_point_inside(&raw mut bv, &v_of(point)) }
}

fn debug_message(h: &H, game: &Game, kind: i32, value: f32) {
    let name = game.enemy_name();
    let volume = float_to_string(value, 20, false);
    match kind {
        1 => message(h, MESSAGE_DEBUG, &[b"Enemy ", name, b" enabled!"].concat()),
        2 => message(
            h,
            MESSAGE_DEBUG,
            &[b"Sound Heard! Vol: ", &volume[..]].concat(),
        ),
        3 => message(h, MESSAGE_DEBUG, b"Could not find node near sound!"),
        100 => message(
            h,
            MESSAGE_PROGRESS,
            &[b"Enemy '", name, b"'  is in range"].concat(),
        ),
        _ => {}
    }
}

fn patrol_node(h: &H, i: i32) -> Option<A4Io> {
    if i < 0 || i >= h.qi(OP_PART_COUNT, PART_PATROL) {
        return None;
    }
    let mut io = A4Io::new();
    io.i[0] = i;
    h.call(OP_PATROL_NODE, &mut io);
    Some(io)
}

fn patrol_animation(h: &H, i: i32) -> CString {
    let text = patrol_node(h, i).map_or(std::ptr::null_mut(), |n| n.p[1]);
    if text.is_null() {
        return CString::default();
    }
    unsafe { CStr::from_ptr(text.cast_const().cast()) }.to_owned()
}

fn patrol_node_info(h: &H, io: &mut Io) -> i32 {
    let i = io.i[0];
    let Some(node) = patrol_node(h, i) else {
        return 0;
    };
    io.f[0] = node.f[0];
    if patrol_animation(h, i).is_empty() {
        1
    } else if node.i[2] != 0 {
        3
    } else {
        2
    }
}

fn inside_player_view(h: &H, game: &Game) -> bool {
    let (Some(body), Some(player)) =
        (unsafe { (Char::from_body(game.body), Char::from_body(game.player)) })
    else {
        return false;
    };
    let pos = body.position();
    let view = h.q(OP_FRUSTUM_BODY);
    if dist3(pos, player.position()) < NEAR_VIEW_DIST {
        return view != 0;
    }
    if view != FRUSTUM_INSIDE {
        return false;
    }
    let mut basis = A4Io::new();
    h.call(OP_BODY_RIGHT_UP_FWD, &mut basis);
    let right = v3(basis.f[0], basis.f[1], basis.f[2]);
    let side = mul3(mul3(right, body.size().x), SIDE_SAMPLE);
    let eye = h.q3(OP_CAM_POS);
    [pos, add3(pos, side), sub3(pos, side)]
        .into_iter()
        .any(|to| check_line_of_sight(eye, to, true))
}

pub(super) fn force_tesla_sighting(h: &H) {
    let p = pod(h);
    if p.is_tesla() {
        p.tesla.force_sighting(&mut Ga3Via(h));
    }
}

fn gui_sound_valid(h: &H, (sound, id): (*mut c_void, i32)) -> bool {
    !sound.is_null() && h.pi(OP_GUI_VALID, sound, id) != 0
}

fn gui_sound_loop(h: &H, volume: f32) {
    let p = pod(h);
    if gui_sound_valid(h, p.gui) {
        h.pf(OP_GUI_VOLUME, p.gui.0, volume);
        return;
    }
    let name = c_text(&p.extra[1]);
    let mut io = A4Io::new();
    io.p[0] = name.as_ptr().cast_mut().cast();
    h.call(OP_GUI_PLAY, &mut io);
    let id = if io.p[1].is_null() { p.gui.1 } else { io.i[1] };
    p.gui = (io.p[1], id);
}

fn gui_sound_fade_out(h: &H) {
    let p = pod(h);
    if gui_sound_valid(h, p.gui) {
        h.pf(OP_GUI_FADE_OUT, p.gui.0, GUI_FADE_OUT_SPEED);
    }
    p.gui.0 = std::ptr::null_mut();
}

fn tesla_effect(h: &H, game: &Game, io: &mut Io) -> i32 {
    let [what, i, ..] = io.i;
    let mut host = A4Io::new();
    host.i[0] = i;
    match what {
        T_ENV => {
            io.f[0] = game.player_health;
            return (game.player_dead || !game.active).into();
        }
        T_MESH_VISIBLE => return h.q(OP_MESH_VISIBLE),
        T_SET_MESH_VISIBLE => {
            h.qi(OP_MESH_SET_VISIBLE, i);
        }
        T_LIGHT_COUNT => return h.qi(OP_PART_COUNT, PART_LIGHTS),
        T_LIGHT_COLOR => {
            h.call(OP_LIGHT_COLOR, &mut host);
            io.f.copy_from_slice(&host.f[..4]);
        }
        T_SET_LIGHT_COLOR => {
            host.f[..4].copy_from_slice(&io.f);
            h.call(OP_SET_LIGHT_COLOR, &mut host);
        }
        T_SET_LIGHTS_VISIBLE => {
            h.qi(OP_LIGHTS_VISIBLE, i);
        }
        T_ILLUMINATION => {
            h.pf(OP_MESH_ILLUMINATION, std::ptr::null_mut(), io.f[0]);
        }
        T_FX_RESET => {
            h.q(OP_FX_RESET);
        }
        T_FADE_ALPHA => {
            h.pf(OP_FADE_ALPHA, std::ptr::null_mut(), io.f[0]);
        }
        T_SND_LOOP => gui_sound_loop(h, io.f[0]),
        T_SND_FADE_OUT => gui_sound_fade_out(h),
        _ => {}
    }
    0
}

fn hunt_sound(h: &H) {
    let p = pod(h);
    let (sound, id) = p.hunt;
    if !sound.is_null() && h.pi(OP_SOUND_EXISTS, sound, id) != 0 {
        return;
    }
    let sound = play_sound(h, &p.extra[0]);
    let id = if sound.is_null() {
        id
    } else {
        h.qp(OP_SOUND_ID, sound)
    };
    p.hunt = (sound, id);
}

fn splash(h: &H, game: &Game, kind: i32) {
    let p = pod(h);
    let Some((ps, sound)) = usize::try_from(kind)
        .ok()
        .and_then(|k| Some((p.ps.get(k)?, p.snd.get(k)?)))
    else {
        return;
    };
    if !ps.is_empty()
        && let Some(body) = unsafe { Char::from_body(game.body) }
    {
        let (feet, file) = (body.feet_position(), c_text(ps));
        let mut io = A4Io::new();
        (io.p[0], io.i[0]) = (file.as_ptr().cast_mut().cast(), SPLASH_PS);
        io.p[1] = c"LurkerSplash".as_ptr().cast_mut().cast();
        io.f[..3].copy_from_slice(&[feet.x + 0.0, feet.y + 0.7, feet.z + 0.0]);
        h.call(OP_WATER_SPLASH, &mut io);
    }
    play_sound(h, sound);
}

fn food_body(h: &H, food: *mut c_void) -> Body {
    let mut io = A4Io::new();
    io.p[0] = food;
    h.call(OP_FOOD_BODY, &mut io);
    unsafe { Body::from_entity(io.p[1] as usize) }
}

fn bite_food(h: &H, game: &Game, io: &mut Io) -> bool {
    let food = e::closest_food(h, FOOD_REACH, io.f[0]);
    let body = unsafe { Char::from_body(game.body) };
    let (false, Some(body)) = (food.is_null(), body) else {
        message(h, MESSAGE_DEBUG, b"No more food!!");
        return false;
    };
    let eaten = food_body(h, food);
    let pull = normalized(sub3(body.feet_position(), eaten.local_position()));
    let mut hit = A4Io::new();
    hit.p[0] = eaten.entity() as *mut c_void;
    hit.f[..3].copy_from_slice(&[pull.x, pull.y, pull.z].map(|v| v * BITE_PULL));
    h.call(OP_BODY_IMPULSE, &mut hit);
    splash(h, game, SPLASH_EAT);
    let mut hit = A4Io::new();
    (hit.p[0], hit.i[0], hit.f[0]) = (food, BITE_STRENGTH, pod(h).eat_damage);
    h.call(OP_FOOD_DAMAGE, &mut hit);
    message(h, MESSAGE_DEBUG, b"took bite!!");
    let health = float_to_string(hit.f[0], 20, false);
    message(h, MESSAGE_DEBUG, &[b"Health: ", health.as_slice()].concat());
    io.v[0] = a_of(food_body(h, food).local_position());
    true
}

fn attack_ex(h: &H, game: &Game, which: i32) -> bool {
    let (damage, mul) = if which == BREAK_DOOR_ATTACK {
        (game.door_damage, BREAK_DOOR_DAMAGE_MUL)
    } else {
        (game.normal_damage, pod(h).pv.damage_mul)
    };
    e::attack(base(h), h, game.attack_size, damage, mul)
}

fn enemy_sound(h: &H, kind: i32) {
    if base(h).kind == KIND_LURKER {
        return;
    }
    let slot = if kind < 2 { kind } else { 2 };
    let name = usize::try_from(slot).ok().and_then(|s| pod(h).grunt.get(s));
    if let Some(name) = name {
        play_sound(h, name);
    }
}

fn terror(h: &H, what: i32, value: f32) {
    let mut io = A4Io::new();
    (io.i[0], io.f[0]) = (what, value);
    h.call(OP_TERROR, &mut io);
}

fn forward(h: &H, op: u32, io: &mut Io) -> i32 {
    h.pi(a4::OP_GA3, std::ptr::from_mut(io).cast(), op as i32)
}

pub fn call(h: &H, op: u32, io: &mut Io) -> i32 {
    let nav = nav::ptr(h.0.nav);
    if !nav.is_null() {
        let mut inner = |op: u32, io: &mut Io| engine_call(h, op, io);
        if let Some(r) = unsafe { nav::intercept(nav, &mut inner, op, io) } {
            return r;
        }
    }
    engine_call(h, op, io)
}

fn engine_call(h: &H, op: u32, io: &mut Io) -> i32 {
    let Some(game) = Game::fetch(h) else {
        return forward(h, op, io);
    };
    let i = io.i[0];
    match op {
        OP_STEP_SIZE => io.f[0] = h.qf(HOST_STEP_SIZE),
        OP_BODY_POS..=OP_BODY_BV_RADIUS => character(h, game.body, op, io),
        OP_BODY_SET_ACTIVE => {
            h.pi(OP_CHAR_SET_ACTIVE, game.body as *mut c_void, i);
        }
        OP_PLAY_ANIM => return play_anim(h, io).into(),
        OP_SEEN_BY_PLAYER => return e::is_seen_by_player(base(h), h).into(),
        OP_IN_FOV_AT_FEET => return e::in_player_fov_at_feet(h, vec_of(io.v[0])).into(),
        OP_VISIBLE_AT_FEET => {
            return e::visible_to_player_at_feet(base(h), h, vec_of(io.v[0])).into();
        }
        OP_TELEPORT_FEET => {
            let mut feet = A4Io::new();
            feet.f[..3].copy_from_slice(&io.v[0]);
            h.call(OP_BODY_SET_FEET, &mut feet);
        }
        OP_BODY_SET_MOVE_DELAY => {
            if let Some(c) = unsafe { Char::from_body(game.body) } {
                c.set_move_delay(io.f[0]);
            }
        }
        OP_INSIDE_PLAYER_VIEW => return inside_player_view(h, &game).into(),
        OP_FORCE_TESLA => force_tesla_sighting(h),
        OP_PLAYER_YAW => character(h, game.player, OP_BODY_YAW, io),
        OP_PATROL_NODE_INFO => return patrol_node_info(h, io),
        OP_TESLA => return tesla_effect(h, &game, io),
        OP_WL_DEBUG => {
            let text: &[u8] = match i {
                0 => b"Found food!",
                1 => b"Found food but no node..",
                2 => b"to eat state!\n",
                _ => return 0,
            };
            message(h, MESSAGE_DEBUG, text);
        }
        OP_ANIM_EXISTS => return (!base(h).cur_anim.is_null()).into(),
        OP_ANIM_SET_SPEED => {
            h.pf(HOST_ANIM_SPEED, base(h).cur_anim, io.f[0]);
        }
        OP_FADE_OUT_ANIM => return e::fade_out_current_anim_impl(base(h), h, io.f[0]).into(),
        OP_PLAYER_DEAD => return game.player_dead.into(),
        OP_PLAYER_FEET => character(h, game.player, OP_BODY_FEET, io),
        OP_PLAYER_POS => character(h, game.player, OP_BODY_POS, io),
        OP_PLAYER_SIZE => character(h, game.player, OP_BODY_SIZE, io),
        OP_PLAYER_BV_RADIUS => character(h, game.player, OP_BODY_BV_RADIUS, io),
        OP_PLAYER_VELOCITY => character(h, game.player, OP_BODY_VELOCITY, io),
        OP_PLAYER_CAM_POS => io.v[0] = a_of(h.q3(OP_CAM_POS)),
        OP_PLAYER_LANTERN => return game.lantern.into(),
        OP_PLAYER_CROUCH => return game.crouching.into(),
        OP_PLAYER_LIGHT_LEVEL => io.f[0] = game.light_level,
        OP_PLAYER_AVG_SPEED => io.f[0] = game.avg_speed,
        OP_PLAYER_TERROR => io.f[0] = game.terror,
        OP_PLAYER_SET_TERROR => terror(h, TERROR_SET, io.f[0]),
        OP_PLAYER_ADD_TERROR_ENEMY => terror(h, TERROR_ADD_ENEMY, 0.0),
        OP_PLAYER_REMOVE_TERROR_ENEMY => terror(h, TERROR_REMOVE_ENEMY, 0.0),
        OP_TRIGGERS_DISABLED => return game.triggers_disabled.into(),
        OP_MUSIC => {
            let remove = i32::from(i == 0);
            ohpl_a12b_music_enemy(game.music, remove, io.i[1], h.0.ctx as usize);
        }
        OP_LOS_RAY => return check_line_of_sight(v_of(io.v[0]), v_of(io.v[1]), false).into(),
        OP_ENTITY_ATTACH_POS => io.v[0] = a_of(attach_position(h, &game, i)),
        OP_DOOR_BROKEN => return game.map().door(i).0.into(),
        OP_DEBUG_MSG => debug_message(h, &game, i, io.f[0]),
        OP_PLAY_SOUND => enemy_sound(h, i),
        OP_CHANGE_SOUND_STATE => e::change_sound_state(base(h), h, i),
        OP_ACTIVATE_SOUND_ALLOWED => return game.activate_sound_allowed.into(),
        OP_SET_ACTIVATE_SOUND_MADE => {
            h.q(OP_ACTIVATE_SOUND_MADE);
        }
        OP_NODE_USED_AS_GOAL => return game.map().ai_node_used_as_goal(get_ptr(io, 0)).into(),
        OP_BV_CONTAINS => {
            let [point, size, pos] = io.v;
            return point_in_box(point, size, pos).into();
        }
        OP_DOOR_COUNT => {
            let doors = overlapping_doors(h, &game);
            let n = doors.len() as i32;
            pod(h).doors = doors;
            return n;
        }
        OP_DOOR_AT => {
            let doors = &pod(h).doors;
            let Some(door) = usize::try_from(i).ok().and_then(|i| doors.get(i)) else {
                return 0;
            };
            let (body, main) =
                unsafe { (Body::from_entity(door.body), Ent::from_entity(door.main)) };
            io.v[0] = a_of(body.local_position());
            io.v[1] = a_of(main.world_position());
            return door.id;
        }
        OP_ENEMY_STATE_FATAL => {
            let text = format!("Tried calling undefined state {i}!\n");
            message(h, MESSAGE_FATAL, text.as_bytes());
        }
        OP_PATROL_COUNT => return h.qi(OP_PART_COUNT, PART_PATROL),
        OP_PATROL_NODE_POS => {
            let Some(node) = patrol_node(h, i) else {
                return 0;
            };
            io.v[0] = a_of(node_pos(node.p[2] as usize));
            return 1;
        }
        OP_PATROL_WAIT => {
            let Some(node) = patrol_node(h, i) else {
                return 0;
            };
            io.f[0] = node.f[0];
            return 1;
        }
        OP_SET_ACTIVE_FALSE => {
            h.q(OP_DEACTIVATE);
        }
        CMD_RUN_CALLBACK => {
            h.qi(OP_CALLBACK_DEATH, 1);
        }
        OP_BROADCAST_HELP => game.map().broadcast_enemy_message(&Broadcast {
            kind: MSG_HELP_ME,
            has_pos: true,
            pos: v_of(io.v[0]),
            radius: io.f[0],
            time: 0.0,
            local: false,
            vx: v_of(io.v[1]),
            fx: 0.0,
            lx: 0,
        }),
        OP_ATTACK => {
            let damage = if i == 0 {
                game.normal_damage
            } else {
                game.door_damage
            };
            e::attack(base(h), h, game.attack_size, damage, 1.0);
        }
        OP_ATTACK_EX => return attack_ex(h, &game, i).into(),
        OP_PLAY_HUNT_SOUND => hunt_sound(h),
        OP_WL_SPLASH => splash(h, &game, i),
        OP_WL_FOOD_BITE => return bite_food(h, &game, io).into(),
        _ => return forward(h, op, io),
    }
    0
}
