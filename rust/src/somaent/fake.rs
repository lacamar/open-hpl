use super::driver::tests::{HOST, log};
use super::driver::{ARG_ADDRESS, ARG_FLOAT, ARG_INT, ARG_STRING, Arg, Text};
use super::ent_core::Core;
use super::names::Names;
use super::natives::install;
use crate::resources::vars::Vars;
use std::ffi::c_void;
use std::mem::offset_of;

type P = *mut c_void;

#[repr(C)]
#[derive(Default)]
pub struct FakeEnt {
    pub core: Box<Core>,
    pub can_interact: bool,
    pub map: usize,
    pub vars: Box<Vars>,
    pub instance: Box<Vars>,
    pub names: Box<Names>,
}

impl FakeEnt {
    pub fn new() -> FakeEnt {
        install(offset_of!(FakeEnt, core), &HOST);
        FakeEnt::default()
    }

    pub fn on_map(map: usize) -> FakeEnt {
        FakeEnt {
            map,
            ..FakeEnt::new()
        }
    }

    pub fn ptr(&mut self) -> P {
        std::ptr::from_mut(self).cast()
    }
}

fn show(t: Text) -> String {
    String::from_utf8_lossy(unsafe { crate::string_ffi::units(t.p, t.n) }).into_owned()
}

fn show_args(args: *const Arg, n: usize) -> String {
    unsafe { crate::string_ffi::units(args, n) }
        .iter()
        .map(|a| match a.kind {
            ARG_FLOAT => format!(" {}", a.f),
            ARG_INT => format!(" {}", a.i),
            ARG_ADDRESS => format!(" @{}", a.p as usize),
            ARG_STRING => format!(" '{}'", show(a.s)),
            k => format!(" ?{k}"),
        })
        .collect()
}

pub unsafe extern "C" fn call_entity(e: P, d: Text, a: *const Arg, n: usize, ret: *mut bool) {
    log(format!("call {}{}", show(d), show_args(a, n)));
    if let Some(r) = unsafe { ret.as_mut() } {
        *r = unsafe { (*e.cast::<FakeEnt>()).can_interact };
    }
}

pub unsafe extern "C" fn map_or_current(e: P) -> usize {
    unsafe { (*e.cast::<FakeEnt>()).map }
}

pub unsafe extern "C" fn names(e: P) -> *mut Names {
    unsafe { &raw mut *(*e.cast::<FakeEnt>()).names }
}

pub unsafe extern "C" fn vars(e: P, instance: bool) -> *const u8 {
    let e = e.cast::<FakeEnt>();
    unsafe {
        if instance {
            (&raw const (*e).instance).cast()
        } else {
            (&raw const (*e).vars).cast()
        }
    }
}

pub unsafe extern "C" fn do_break(e: P) {
    log(format!("break {}", unsafe { map_or_current(e) }));
}

pub unsafe extern "C" fn set_break(_: unsafe extern "C" fn(P)) {}
