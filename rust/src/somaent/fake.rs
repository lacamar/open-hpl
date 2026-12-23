use super::driver::tests::{HOST, log};
use super::driver::{ARG_ADDRESS, ARG_FLOAT, ARG_INT, ARG_STRING, Arg, Text};
use super::ent_core::Core;
use super::natives::install;
use std::ffi::c_void;
use std::mem::offset_of;

type P = *mut c_void;

#[repr(C)]
#[derive(Default)]
pub struct FakeEnt {
    pub core: Box<Core>,
    pub can_interact: bool,
}

impl FakeEnt {
    pub fn new() -> FakeEnt {
        install(offset_of!(FakeEnt, core), &HOST);
        FakeEnt::default()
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
