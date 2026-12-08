use super::env::{Env, Op};
use super::game;
use super::layout::{
    cLuxEffectHandler_SoundMul_SaveData as SoundMul,
    cLuxInsanityHandler_Event_SaveData as EventRec, cLuxInsanityHandler_SaveData as InsSave,
    cLuxInsanityHandler_Set_SaveData as SetRec,
};
use crate::luxfx::ffi12 as ins;
use crate::luxmap::mhost::slice_of;
use crate::system::ffi::{CHost, OhplSerHost};
use crate::system::serialize::{Host, Obj, lookup};
use std::ffi::c_void;
use std::mem::offset_of;

pub trait Rec {
    fn text(&self, s: Obj) -> Vec<u8>;
    fn set_text(&self, s: Obj, v: &[u8]);
    fn items(&self, cont: Obj) -> Vec<Obj>;
    fn push(&self, cont: Obj, class: &[u8], fill: &mut dyn FnMut(Obj));
}

impl Rec for CHost<'_> {
    fn text(&self, s: Obj) -> Vec<u8> {
        self.str_get(s)
    }
    fn set_text(&self, s: Obj, v: &[u8]) {
        self.str_set(s, v);
    }
    fn items(&self, cont: Obj) -> Vec<Obj> {
        let it = self.cont_iter(cont);
        let v = std::iter::from_fn(|| self.iter_next(it)).collect();
        self.iter_free(it);
        v
    }
    fn push(&self, cont: Obj, class: &[u8], fill: &mut dyn FnMut(Obj)) {
        crate::system::h1::ohpl_h1_ser_flush();
        let Some(create) = lookup(class).and_then(|c| c.create) else {
            return;
        };
        let e = unsafe { create() };
        fill(e);
        self.cont_add_class(cont, e);
        self.destroy(e);
    }
}

fn obj<T>(p: &mut T) -> Obj {
    (p as *mut T).cast()
}

const EVENT: &[u8] = b"cLuxInsanityHandler_Event_SaveData";
const SET: &[u8] = b"cLuxInsanityHandler_Set_SaveData";

#[derive(Debug, Default, PartialEq)]
pub struct Insanity {
    pub new_count: f32,
    pub used: Vec<bool>,
    pub sets: Vec<Vec<u8>>,
}

pub fn insanity_from(r: &dyn Rec, s: &mut InsSave, v: &Insanity) {
    s.mfNewEventCount = v.new_count;
    let at = offset_of!(EventRec, mbUsed);
    for &u in &v.used {
        r.push(obj(&mut s.mvEvents), EVENT, &mut |e| unsafe {
            e.wrapping_add(at).write(u8::from(u));
        });
    }
    let name = offset_of!(SetRec, msName);
    for n in &v.sets {
        r.push(obj(&mut s.mvDisabledSets), SET, &mut |e| {
            r.set_text(e.wrapping_add(name), n)
        });
    }
}

pub fn insanity_of(r: &dyn Rec, s: &mut InsSave) -> Insanity {
    let at = offset_of!(EventRec, mbUsed);
    Insanity {
        new_count: s.mfNewEventCount,
        used: r
            .items(obj(&mut s.mvEvents))
            .into_iter()
            .map(|e| unsafe { e.wrapping_add(at).read() } != 0)
            .collect(),
        sets: (r.items(obj(&mut s.mvDisabledSets)).into_iter())
            .map(|e| r.text(e.wrapping_add(offset_of!(SetRec, msName))))
            .collect(),
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GsEntry {
    pub val: f32,
    pub dest: f32,
    pub speed: f32,
    pub types: u32,
    pub destroy_at_dest: bool,
}

struct InsanityTo<'a> {
    h: u64,
    saved: &'a Insanity,
}

fn count(n: usize) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX)
}

impl Env for InsanityTo<'_> {
    fn call(&mut self, op: Op, a: i32, _: i32) -> i32 {
        let (h, i) = (self.h, usize::try_from(a).unwrap_or(usize::MAX));
        match op {
            Op::InsToCount => ins::ohpl_a12b_ins_set_new_count(h, self.saved.new_count),
            Op::InsSavedEventN => return count(self.saved.used.len()),
            Op::InsLiveEventN => return ins::ohpl_a12b_ins_count(h),
            Op::InsEventTo => {
                if let Some(&u) = self.saved.used.get(i) {
                    ins::ohpl_a12b_ins_set_used(h, a, i32::from(u));
                }
            }
            Op::InsClearSets => unsafe { ins::ohpl_a12b_ins_set(h, 2, std::ptr::null(), 0) },
            Op::InsSavedSetN => return count(self.saved.sets.len()),
            Op::InsInsertSet => {
                if let Some(n) = self.saved.sets.get(i) {
                    unsafe { ins::ohpl_a12b_ins_set(h, 0, n.as_ptr(), n.len()) };
                }
            }
            _ => {}
        }
        0
    }
}

unsafe extern "C" fn collect(ctx: *mut c_void, p: *const u8, n: usize) {
    unsafe { (*ctx.cast::<Vec<Vec<u8>>>()).push(slice_of(p, n).to_vec()) };
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_sv_insanity_from(host: &OhplSerHost, save: &mut InsSave, h: u64) {
    let mut v = Insanity {
        new_count: ins::ohpl_a12b_ins_new_count(h),
        ..Insanity::default()
    };
    v.used = (0..ins::ohpl_a12b_ins_count(h))
        .map(|i| {
            let mut info = ins::EventInfo::default();
            unsafe { ins::ohpl_a12b_ins_event(h, i, &raw mut info, None, std::ptr::null_mut()) };
            info.used != 0
        })
        .collect();
    unsafe { ins::ohpl_a12b_ins_sets(h, Some(collect), (&raw mut v.sets).cast()) };
    insanity_from(&CHost(host), save, &v);
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_sv_insanity_to(host: &OhplSerHost, save: &mut InsSave, h: u64) {
    let saved = insanity_of(&CHost(host), save);
    game::insanity_to(&mut InsanityTo { h, saved: &saved });
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_sv_sound_mul_from(s: &mut SoundMul, e: Option<&GsEntry>) {
    s.mbActive = u8::from(e.is_some());
    if let Some(e) = e {
        s.mfVal = e.val;
        s.mfDest = e.dest;
        s.mfSpeed = e.speed;
        s.mTypes = e.types;
        s.mbDestroyAtDest = u8::from(e.destroy_at_dest);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_sv_sound_mul_to(s: &SoundMul, e: &mut GsEntry) {
    e.val = s.mfVal;
    e.dest = s.mfDest;
    e.speed = s.mfSpeed;
    e.types = s.mTypes;
    e.destroy_at_dest = s.mbDestroyAtDest != 0;
}
