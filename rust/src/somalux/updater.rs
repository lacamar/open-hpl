use super::pause;
use super::roster::Roster;
use super::s5_input_ffi::Io;
use super::s5c_game::{Ops, with_ops};
use super::s9_map::{self, Change};
use super::transfer::{self, AfterLoad, Body, Restore};
use crate::math::geom::aabb_intersection;
use crate::math::{Vector3f, matrix_mul, matrix_mul_vec};
use crate::somaent::ent_core::Core;
#[cfg(not(test))]
use crate::somascript::s2_as;
use crate::types::Matrixf;
use std::collections::HashSet;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

pub const OP: u32 = 118;

pub mod sub {
    pub const STATE: i32 = 0;
    pub const AUTOSAVE: i32 = 1;
    pub const NEW_GAME: i32 = 2;
    pub const PLAYER: i32 = 3;
    pub const ENT_MATRIX: i32 = 4;
    pub const BODIES: i32 = 5;
    pub const BODY_MATRIX: i32 = 6;
    pub const BODY_SET: i32 = 7;
    pub const LOAD: i32 = 8;
    pub const VOICE_FADE: i32 = 9;
    pub const ARRIVE: i32 = 10;
    pub const IS_STATIC: i32 = 11;
    pub const MAKE_DYNAMIC: i32 = 12;
    pub const LOG: i32 = 13;
    pub const GAME_UPDATE: i32 = 14;
    pub const MAP_UPDATE: i32 = 15;
    pub const UPDATE_LOGIC: i32 = 16;
    pub const POST: i32 = 17;
    pub const OWNED: i32 = 18;
    pub const WORLD_OBJECTS: i32 = 19;
    pub const HIDE: i32 = 20;
}

pub mod state {
    pub const HELD: i32 = 1;
    pub const HAS_MAP: i32 = 2;
    pub const MAP_ACTIVE: i32 = 4;
    pub const REAL_PLAYER: i32 = 8;
    pub const PAUSED: i32 = 16;
    pub const HAS_GAME: i32 = 32;
}

const TYPE_PROP: i32 = 0;
const LOG_ERROR: i32 = 0;
const LOG_WARNING: i32 = 1;
const LOG_INFO: i32 = 2;
const LOG_S9: i32 = 3;

static UPDATED: AtomicBool = AtomicBool::new(false);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorldObject {
    pub object: usize,
    pub min: Vector3f,
    pub max: Vector3f,
}

struct State {
    flags: i32,
    frame: u32,
    roster: *const Roster,
    map: usize,
}

impl State {
    fn has(&self, bit: i32) -> bool {
        self.flags & bit != 0
    }

    fn roster(&self) -> Option<&Roster> {
        unsafe { self.roster.as_ref() }
    }
}

fn go(o: &dyn Ops, sub: i32, f: impl FnOnce(&mut Io)) -> (i32, Io) {
    let mut io = Io::new();
    io.i[0] = sub;
    f(&mut io);
    o.go(OP, io)
}

fn on(o: &dyn Ops, sub: i32, object: usize) -> (i32, Io) {
    go(o, sub, |io| io.p[1] = object as *mut c_void)
}

fn state_of(o: &dyn Ops) -> State {
    let (flags, io) = go(o, sub::STATE, |_| ());
    State {
        flags,
        frame: io.i[1] as u32,
        roster: io.p[0].cast_const().cast(),
        map: io.p[1] as usize,
    }
}

fn log(o: &dyn Ops, level: i32, line: &[u8]) {
    go(o, sub::LOG, |io| {
        io.i[1] = level;
        io.s = line.as_ptr();
        io.n = line.len();
    });
}

fn read_array<T: Copy>(io: &Io) -> Vec<T> {
    if io.n == 0 {
        return Vec::new();
    }
    unsafe { std::slice::from_raw_parts(io.s.cast::<T>(), io.n) }.to_vec()
}

fn bodies(o: &dyn Ops, ent: usize) -> Vec<usize> {
    read_array(&on(o, sub::BODIES, ent).1)
}

fn matrix(o: &dyn Ops, sub: i32, object: usize) -> Matrixf {
    let io = on(o, sub, object).1;
    unsafe { io.s.cast::<Matrixf>().read_unaligned() }
}

fn translation(m: &Matrixf) -> Vector3f {
    Vector3f {
        x: m.m[0][3],
        y: m.m[1][3],
        z: m.m[2][3],
    }
}

fn entity_core(roster: &Roster, ent: usize) -> Option<*mut Core> {
    roster.find(ent).map(|(_, core, _)| core)
}

struct Player {
    body: Body,
    pitch: Option<f32>,
}

fn player(o: &dyn Ops) -> Option<Player> {
    let (found, io) = go(o, sub::PLAYER, |_| ());
    (found != 0).then(|| Player {
        body: Body {
            feet: Vector3f {
                x: io.f[0],
                y: io.f[1],
                z: io.f[2],
            },
            yaw: io.f[3],
            active_size: io.i[1],
        },
        pitch: (io.i[2] != 0).then(|| f32::from_bits(io.i[3] as u32)),
    })
}

type Carried = Vec<(Vec<u8>, Vec<Matrixf>)>;

fn carried(o: &dyn Ops, roster: &Roster, rel: &transfer::Rel, size: Vector3f) -> Carried {
    let mut out = Carried::new();
    for (ent, core, names) in roster.snapshot() {
        let c = unsafe { &*core };
        if c.meType != TYPE_PROP || !c.mbAllowMapTransfer || !c.mbActive {
            continue;
        }
        let bodies = bodies(o, ent);
        let Some(&first) = bodies.first() else {
            continue;
        };
        let pos = translation(&matrix(o, sub::BODY_MATRIX, first));
        if !transfer::carries(&rel.inv, pos, size) {
            continue;
        }
        let local = bodies
            .iter()
            .map(|&b| matrix_mul(&rel.inv, &matrix(o, sub::BODY_MATRIX, b)))
            .collect();
        out.push((unsafe { &*names }.name().to_vec(), local));
    }
    out
}

fn restore(o: &dyn Ops, roster: &Roster, area: &Matrixf, carried: &Carried) {
    for (name, local) in carried {
        let ent = roster.by_name(name);
        let count = if ent == 0 { 0 } else { bodies(o, ent).len() };
        let is_static = ent != 0 && on(o, sub::IS_STATIC, ent).0 != 0;
        match transfer::restore_prop(ent != 0, count == local.len(), is_static) {
            Restore::Skip => continue,
            Restore::MakeDynamicThenSet => {
                on(o, sub::MAKE_DYNAMIC, ent);
            }
            Restore::Set => {}
        }
        for (b, m) in bodies(o, ent).into_iter().zip(local) {
            let world = matrix_mul(area, m);
            go(o, sub::BODY_SET, |io| {
                io.p[1] = b as *mut c_void;
                io.s = std::ptr::from_ref(&world).cast();
                io.n = size_of::<Matrixf>();
            });
        }
    }
}

fn arrive(o: &dyn Ops, a: &transfer::Arrival, rel: &transfer::Rel) {
    go(o, sub::ARRIVE, |io| {
        io.f = [a.feet.x, a.feet.y, a.feet.z, a.yaw];
        io.i[1] = rel.active_size;
        io.i[2] = a.crouching.into();
        io.i[3] = rel.pitch.to_bits() as i32;
    });
}

fn change(o: &dyn Ops, c: &Change) {
    let before = state_of(o);
    if c.new_game {
        s9_map::unpause_game(o);
        reset_for_new_game(o);
    }
    log(
        o,
        LOG_S9,
        &[
            b"chg ",
            &c.map[..],
            b" '",
            &c.start,
            b"' '",
            &c.transfer,
            b"'",
        ]
        .concat(),
    );
    let begin = transfer::begin(
        c.transfer.is_empty(),
        before.has(state::HAS_MAP),
        &s9_map::preload_map(),
        &c.map,
    );
    let area_name: &[u8] = if begin.use_transfer { &c.transfer } else { b"" };
    let mut moved = None;
    if let (true, Some(p), Some(roster)) = (begin.lookup_area, player(o), before.roster()) {
        let area = roster.by_name(area_name);
        if let Some(core) = entity_core(roster, area) {
            let size = unsafe { &*core }.mvSize;
            let rel = transfer::capture(&matrix(o, sub::ENT_MATRIX, area), &p.body, p.pitch);
            let props = carried(o, roster, &rel, size);
            moved = Some((rel, props));
        }
    }
    let captured = moved.is_some();
    s9_map::set_transfer(captured);

    let splash = !s9_map::claim_preload(&c.map);
    let start: &[u8] = if c.start.is_empty() { b"*" } else { &c.start };
    let request = [&c.map[..], start].join(&0u8);
    let (loaded, error) = go(o, sub::LOAD, |io| {
        io.i[1] = splash.into();
        io.s = request.as_ptr();
        io.n = request.len();
    });
    let error = error.text();
    let fade = s9_map::take_fade();
    if fade >= 0.0 {
        go(o, sub::VOICE_FADE, |io| io.f[0] = fade);
    }
    let after = state_of(o);
    match transfer::after_load(loaded != 0, captured, after.has(state::HAS_MAP)) {
        AfterLoad::LoadFailed => log(o, LOG_ERROR, &[b"SOMA script: ", &error[..]].concat()),
        AfterLoad::Done => {}
        AfterLoad::Transfer => {
            let found = after.roster().and_then(|r| {
                let area = r.by_name(area_name);
                (area != 0).then_some((r, area))
            });
            s9_map::set_transfer(transfer::applies(captured, found.is_some()));
            if let (Some((roster, area)), Some((rel, props))) = (found, &moved) {
                let new_area = matrix(o, sub::ENT_MATRIX, area);
                arrive(o, &transfer::arrive(&new_area, rel), rel);
                restore(o, roster, &new_area, props);
            } else {
                let line = [
                    b"SOMA script: transfer area '",
                    area_name,
                    b"' not found in ",
                    &c.map,
                ]
                .concat();
                log(o, LOG_WARNING, &line);
            }
        }
    }
    s9_map::set_transfer(false);
}

fn reset_for_new_game(o: &dyn Ops) {
    let menu = go(o, sub::NEW_GAME, |_| ()).1.p[0];
    if !menu.is_null() {
        clear_save_files_flag(menu);
    }
}

#[cfg(test)]
fn clear_save_files_flag(_: *mut c_void) {}

#[cfg(not(test))]
fn clear_save_files_flag(menu: *mut c_void) {
    let Some(ty) = (unsafe { s2_as::object_type_of(menu) }) else {
        return;
    };
    for p in ty.props() {
        if p.name == b"mbHasSaveFiles" {
            unsafe { menu.cast::<u8>().add(p.offset as usize).write(0) };
        }
    }
}

fn frame(o: &dyn Ops, dt: f32) {
    let before = state_of(o);
    if before.has(state::HELD) {
        return;
    }
    go(o, sub::AUTOSAVE, |_| ());
    if let Some(c) = s9_map::take_change() {
        change(o, &c);
        return;
    }
    s9_map::preload_update(o, before.frame);
    let has_map = before.has(state::HAS_MAP);
    if before.has(state::HAS_GAME) {
        go(o, sub::GAME_UPDATE, |io| {
            io.i[1] = (has_map && state_of(o).has(state::REAL_PLAYER)).into();
            io.f[0] = dt;
        });
    }
    let s = state_of(o);
    let plan = pause::frame_plan(
        s.has(state::HAS_GAME),
        s.has(state::HAS_MAP),
        s.has(state::MAP_ACTIVE),
        has_map && s.has(state::REAL_PLAYER),
        s.has(state::PAUSED),
    );
    if plan.map_update {
        go(o, sub::MAP_UPDATE, |io| io.f[0] = dt);
    }
    s9_map::tick_saving(dt);
    if plan.update_when_paused {
        for mesh in s9_map::update_when_paused() {
            go(o, sub::UPDATE_LOGIC, |io| {
                io.p[1] = mesh as *mut c_void;
                io.f[0] = dt;
            });
        }
    }
    UPDATED.store(true, Relaxed);
}

fn post_frame(o: &dyn Ops, dt: f32) {
    let s = state_of(o);
    let updated = UPDATED.load(Relaxed);
    let held = s.has(state::HELD);
    let (game, map) = pause::post_plan(
        updated,
        held,
        s.has(state::PAUSED),
        s.has(state::HAS_GAME),
        s.has(state::HAS_MAP),
        s.has(state::MAP_ACTIVE),
    );
    if updated && !held {
        UPDATED.store(false, Relaxed);
    }
    if game || map {
        go(o, sub::POST, |io| {
            io.i[1] = i32::from(game) | i32::from(map) << 1;
            io.f[0] = dt;
        });
    }
}

fn bounds(area: &Matrixf, size: Vector3f) -> (Vector3f, Vector3f) {
    let half = |i: i32, bit: i32| if i & bit != 0 { 0.5 } else { -0.5 };
    let corners = (0..8).map(|i| {
        matrix_mul_vec(
            area,
            Vector3f {
                x: half(i, 1) * size.x,
                y: half(i, 2) * size.y,
                z: half(i, 4) * size.z,
            },
        )
    });
    let zip = |a: Vector3f, b: Vector3f, f: fn(f32, f32) -> f32| Vector3f {
        x: f(a.x, b.x),
        y: f(a.y, b.y),
        z: f(a.z, b.z),
    };
    let start = |v: f32| Vector3f { x: v, y: v, z: v };
    corners.fold((start(1e9), start(-1e9)), |(min, max), v| {
        (zip(min, v, f32::min), zip(max, v, f32::max))
    })
}

pub fn log_error(o: &dyn Ops, line: &[u8]) {
    log(o, LOG_ERROR, line);
}

pub fn deload(o: &dyn Ops, area_name: &[u8]) {
    let s = state_of(o);
    let found = s.roster().and_then(|r| {
        let area = r.by_name(area_name);
        entity_core(r, area).map(|core| (r, area, core))
    });
    let Some((roster, area, core)) = found else {
        let line = [b"SOMA script: deload area '", area_name, b"' not found"].concat();
        log(o, LOG_ERROR, &line);
        return;
    };
    let size = unsafe { &*core }.mvSize;
    let (min, max) = bounds(&matrix(o, sub::ENT_MATRIX, area), size);
    let mut owned = HashSet::new();
    for (ent, _, _) in roster.snapshot() {
        owned.extend(read_array::<usize>(&on(o, sub::OWNED, ent).1));
    }
    let objects: Vec<WorldObject> = read_array(&on(o, sub::WORLD_OBJECTS, s.map).1);
    let mut hidden = 0;
    for (index, w) in objects.iter().enumerate() {
        if owned.contains(&w.object) || aabb_intersection(min, max, w.min, w.max) {
            continue;
        }
        on(o, sub::HIDE, index);
        hidden += 1;
    }
    let tail = format!("': {hidden} hidden");
    let line = [b"SOMA deload outside '", area_name, tail.as_bytes()].concat();
    log(o, LOG_INFO, &line);
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_slx_updater_update(dt: f32) {
    with_ops(|o| frame(o, dt));
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_slx_updater_post_update(dt: f32) {
    with_ops(|o| post_frame(o, dt));
}

#[cfg(test)]
mod tests;
