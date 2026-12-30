#![allow(clippy::missing_safety_doc)]

use super::a7_area::{A7Area, Pod, st};
use super::a7_shell::{Sv, V, Vt};
use super::aupd::{self, aop, env, host};
use super::mhost::{A, S, slice_of};
use super::{a7_ffi::Ctx, abody, area};
use crate::math::geom::angle_from_points_3d;
use crate::types::Vector3f;
use std::ffi::c_void;

pub const INIT: i32 = 0;
pub const CAN_INTERACT: i32 = 1;
pub const CROSSHAIR: i32 = 2;
pub const FOCUS_TEXT: i32 = 3;
pub const ON_INTERACT: i32 = 4;
pub const START_ROTATION: i32 = 5;
pub const STR: i32 = 6;
pub const UPDATE: i32 = 7;
pub const DETACH: i32 = 8;
pub const SAVE: i32 = 9;
pub const LOAD: i32 = 10;

pub mod var {
    pub const FLOAT: i32 = 0;
    pub const INT: i32 = 1;
    pub const BOOL: i32 = 2;
    pub const STRING: i32 = 3;
}

pub mod ent {
    pub const MAX_FOCUS: i32 = 0;
    pub const LOOK_AT: i32 = 1;
    pub const INTERACT: i32 = 2;
}

pub mod ui {
    pub const FACTS: i32 = 0;
    pub const MESSAGE: i32 = 1;
    pub const GUI_SOUND: i32 = 2;
}

pub mod ladder {
    pub const READ: i32 = 0;
    pub const FITS: i32 = 1;
    pub const ENTER: i32 = 2;
}

pub mod doc {
    pub const OPEN: i32 = 0;
    pub const FLOAT: i32 = 1;
    pub const STRING: i32 = 2;
    pub const CLOSE: i32 = 3;
}

struct VtCtx {
    shell: usize,
    loader: usize,
    world: usize,
}

fn key<'a>(p: *const u8, n: usize) -> &'a [u8] {
    slice_of(p, n)
}

fn ctx<'a>(c: *mut c_void) -> &'a VtCtx {
    unsafe { &*c.cast::<VtCtx>() }
}

fn sub(o: i32, s: i32, f: impl FnOnce(&mut A)) -> A {
    host(o, |a| {
        a.i[0] = s;
        f(a);
    })
}

fn lent(a: &A) -> Sv {
    Sv {
        p: a.rs[0].p,
        n: a.rs[0].n,
    }
}

fn read_var(c: *mut c_void, kind: i32, k: &[u8], f: impl FnOnce(&mut A)) -> A {
    sub(aop::VAR, kind, |a| {
        a.p[0] = ctx(c).loader;
        a.s[0] = S::of(k);
        f(a);
    })
}

unsafe extern "C" fn var_f(c: *mut c_void, p: *const u8, n: usize, d: f32) -> f32 {
    read_var(c, var::FLOAT, key(p, n), |a| a.f[0] = d).f[0]
}

unsafe extern "C" fn var_i(c: *mut c_void, p: *const u8, n: usize, d: i32) -> i32 {
    read_var(c, var::INT, key(p, n), |a| a.i[1] = d).i[1]
}

unsafe extern "C" fn var_b(c: *mut c_void, p: *const u8, n: usize, d: bool) -> bool {
    read_var(c, var::BOOL, key(p, n), |a| a.i[1] = i32::from(d)).i[1] != 0
}

unsafe extern "C" fn var_s(c: *mut c_void, p: *const u8, n: usize, d: *const u8, dn: usize) -> Sv {
    lent(&read_var(c, var::STRING, key(p, n), |a| {
        a.s[1] = S::of(key(d, dn))
    }))
}

fn cfg(string: bool, section: &[u8], name: &[u8], d: f32) -> A {
    sub(aop::CFG, i32::from(string), |a| {
        a.s = [S::of(section), S::of(name)];
        a.f[0] = d;
    })
}

unsafe extern "C" fn cfg_f(
    _: *mut c_void,
    s: *const u8,
    sn: usize,
    k: *const u8,
    kn: usize,
    d: f32,
) -> f32 {
    cfg(false, key(s, sn), key(k, kn), d).f[0]
}

unsafe extern "C" fn cfg_s(_: *mut c_void, s: *const u8, sn: usize, k: *const u8, kn: usize) -> Sv {
    lent(&cfg(true, key(s, sn), key(k, kn), 0.0))
}

fn preload(particles: bool, name: &[u8]) {
    sub(aop::PRELOAD, i32::from(particles), |a| a.s[0] = S::of(name));
}

unsafe extern "C" fn preload_sound(_: *mut c_void, p: *const u8, n: usize) {
    preload(false, key(p, n));
}

unsafe extern "C" fn preload_ps(_: *mut c_void, p: *const u8, n: usize) {
    preload(true, key(p, n));
}

unsafe extern "C" fn mat_find(c: *mut c_void, p: *const u8, n: usize) -> usize {
    sub(aop::MATERIAL, 0, |a| {
        a.p[..2].copy_from_slice(&[ctx(c).shell, ctx(c).world]);
        a.s[0] = S::of(key(p, n));
    })
    .r
}

unsafe extern "C" fn mat_name(_: *mut c_void, material: usize) -> Sv {
    lent(&sub(aop::MATERIAL, 1, |a| a.p[0] = material))
}

unsafe extern "C" fn body_ids(_: *mut c_void, body: usize, out: *mut i32) {
    let r = sub(aop::BODY_IDS, 0, |a| a.p[0] = body);
    unsafe { std::ptr::copy_nonoverlapping(r.i[1..3].as_ptr(), out, 2) };
}

unsafe extern "C" fn find_body(c: *mut c_void, entity: i32, body: i32) -> usize {
    sub(aop::BODY_IDS, 1, |a| {
        a.p[0] = ctx(c).shell;
        a.i[1..3].copy_from_slice(&[entity, body]);
    })
    .r
}

fn entity_op(c: *mut c_void, which: i32, f: impl FnOnce(&mut A)) {
    sub(aop::ENTITY, which, |a| {
        a.p[0] = ctx(c).shell;
        f(a);
    });
}

unsafe extern "C" fn max_focus(c: *mut c_void, distance: f32) {
    entity_op(c, ent::MAX_FOCUS, |a| a.f[0] = distance);
}

unsafe extern "C" fn callback(c: *mut c_void, which: i32, p: *const u8, n: usize, remove: bool) {
    let target = if which == 0 {
        ent::LOOK_AT
    } else {
        ent::INTERACT
    };
    entity_op(c, target, |a| {
        a.s[0] = S::of(key(p, n));
        a.i[1] = i32::from(remove);
    });
}

fn doc_op(c: *mut c_void, which: i32, name: &[u8]) -> A {
    sub(aop::DOC, which, |a| {
        a.p[0] = ctx(c).shell;
        a.s[0] = S::of(name);
    })
}

unsafe extern "C" fn doc_open(c: *mut c_void, p: *const u8, n: usize) -> bool {
    doc_op(c, doc::OPEN, key(p, n)).i[1] != 0
}

unsafe extern "C" fn doc_f(c: *mut c_void, p: *const u8, n: usize) -> f32 {
    doc_op(c, doc::FLOAT, key(p, n)).f[0]
}

unsafe extern "C" fn doc_s(c: *mut c_void, p: *const u8, n: usize) -> Sv {
    lent(&doc_op(c, doc::STRING, key(p, n)))
}

unsafe extern "C" fn doc_close(c: *mut c_void) {
    doc_op(c, doc::CLOSE, b"");
}

pub fn with_vt<R>(shell: usize, loader: usize, world: usize, f: impl FnOnce(&V) -> R) -> R {
    let mut c = VtCtx {
        shell,
        loader,
        world,
    };
    let vt = Vt {
        ctx: std::ptr::from_mut(&mut c).cast(),
        var_f,
        var_i,
        var_b,
        var_s,
        cfg_f,
        cfg_s,
        preload_sound,
        preload_ps,
        mat_find,
        mat_name,
        body_ids,
        find_body,
        max_focus,
        callback,
        doc_open,
        doc_f,
        doc_s,
        doc_close,
    };
    f(&unsafe { V::new(&vt) })
}

pub unsafe fn setup(a: *mut A7Area, shell: usize) {
    if !matches!(unsafe { &(*a).pod }, Pod::Liquid(_) | Pod::Ladder(_)) {
        return;
    }
    let e = env(shell);
    let s = unsafe { &mut *a };
    s.liquid_setup(e.pos.y, e.size.y);
    s.ladder_setup(&e.mtx, e.pos.y, e.size.y);
}

fn facts(shell: usize) -> A {
    sub(aop::UI, ui::FACTS, |a| a.p[0] = shell)
}

fn show_examine(a: *mut A7Area, sanity: f32) {
    let out = unsafe { (*a).examine(sanity) };
    let text = |i: usize| unsafe { (*a).strs.get(i).cloned().unwrap_or_default() };
    if out.show_text {
        let cat = if out.insane_text {
            st::INSANE_CAT
        } else {
            st::DESC_CAT
        };
        let (cat, entry) = (text(cat), text(cat + 1));
        sub(aop::UI, ui::MESSAGE, |x| x.s = [S::of(&cat), S::of(&entry)]);
    }
    if out.play_sound {
        let sound = text(if out.insane_sound {
            st::INSANE_SOUND
        } else {
            st::EXAMINE_SOUND
        });
        sub(aop::UI, ui::GUI_SOUND, |x| x.s[0] = S::of(&sound));
    }
}

fn vec3(f: &[f32]) -> Vector3f {
    match *f {
        [x, y, z] => Vector3f { x, y, z },
        _ => Vector3f::default(),
    }
}

fn put(a: &mut A, v: Vector3f) {
    a.f[..3].copy_from_slice(&[v.x, v.y, v.z]);
}

fn climb_ladder(a: *mut A7Area, shell: usize) -> bool {
    let r = sub(aop::LADDER, ladder::READ, |x| x.p[0] = shell);
    let size = vec3(&r.f[..3]);
    let player = vec3(&r.f[3..6]);
    let ladder_pos = vec3(&r.f[6..9]);
    let (start, max_y) = {
        let s = unsafe { &*a };
        let max_y = match s.pod {
            Pod::Ladder(l) => l.max_y,
            _ => 0.0,
        };
        (s.ladder_start(ladder_pos, size, player.y), max_y)
    };
    let found = area::ladder_find_start(start, max_y, &mut |p| {
        sub(aop::LADDER, ladder::FITS, |x| put(x, p)).i[1] != 0
    });
    let Some(start) = found else {
        return false;
    };
    sub(aop::LADDER, ladder::ENTER, |x| {
        x.p[0] = shell;
        put(x, start);
    });
    true
}

fn on_interact(a: *mut A7Area, shell: usize) -> bool {
    let f = facts(shell);
    match unsafe { (*a).pod } {
        Pod::Script(_) => unsafe { (*a).on_interact_script(f.i[1] != 0) },
        Pod::Ladder(_) => climb_ladder(a, shell),
        Pod::Examine(_) => {
            show_examine(a, f.f[0]);
            true
        }
        _ => false,
    }
}

fn start_rotation(a: *mut A7Area) -> (Vector3f, bool) {
    let f = match unsafe { (*a).pod } {
        Pod::Ladder(l) => l.forward,
        _ => Vector3f::default(),
    };
    let back = Vector3f {
        x: -f.x,
        y: -f.y,
        z: -f.z,
    };
    angle_from_points_3d(Vector3f::default(), back)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_a7_area_call(
    method: i32,
    a: *mut A7Area,
    shell: *mut c_void,
    io: *mut A,
) {
    let shell = shell as usize;
    let io = unsafe { &mut *io };
    let [data, other, ..] = io.p;
    let [step, ..] = io.f;
    let result = |b: bool| i32::from(b);
    unsafe {
        match method {
            INIT => {
                let name = key(io.s[0].p, io.s[0].n).to_vec();
                if with_vt(shell, 0, 0, |v| (*a).init(&name, v)) {
                    sub(aop::ENT_SAVE, 1, |x| {
                        x.p[0] = shell;
                        x.i[1] = 1;
                    });
                }
            }
            CAN_INTERACT => io.i[0] = result((*a).can_interact(facts(shell).i[1] != 0)),
            CROSSHAIR => {
                let f = facts(shell);
                let [_, table @ ..] = f.p;
                let table = [table[0], table[1], table[2], table[3]].map(|v| v as i32);
                io.i[0] = (*a).crosshair(f.i[1] != 0, f.i[2], &table);
            }
            FOCUS_TEXT => {
                let s = &*a;
                io.i[0] = result(matches!(s.pod, Pod::Sign(_)));
                io.rs = [S::of(&s.strs[st::TEXT_CAT]), S::of(&s.strs[st::TEXT_ENTRY])];
            }
            ON_INTERACT => io.i[0] = result(on_interact(a, shell)),
            START_ROTATION => {
                let (angle, degenerate) = start_rotation(a);
                put(io, angle);
                io.i[0] = result(degenerate);
            }
            STR => {
                let s = &*a;
                let i = io.i[0] as usize;
                io.rs[0] = S::of(s.strs.get(i).map_or(&[][..], Vec::as_slice));
            }
            UPDATE => aupd::update(a, shell, other as *mut Ctx, step),
            DETACH => aupd::detach_body(a, shell, other as *mut Ctx),
            SAVE => with_vt(shell, 0, 0, |v| (*a).save(data as *mut u8, v)),
            LOAD => with_vt(shell, 0, other, |v| {
                abody::load_area(a, data as *const u8, shell, other, v)
            }),
            _ => {}
        }
    }
}
