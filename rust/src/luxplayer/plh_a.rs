#![allow(clippy::missing_safety_doc)]

use super::a2b_helpers::{self as b, CAMDIR_CAP, CamDirState, bq};
use super::helpers::CamDir;
use crate::types::Vector2f;
use std::ffi::c_void;

#[repr(C)]
pub struct PlhHost {
    pub ctx: *mut c_void,
    pub query: extern "C" fn(*mut c_void, u32, f32, f32) -> f32,
}

impl PlhHost {
    fn q(&self, kind: u32) -> f32 {
        (self.query)(self.ctx, kind, 0.0, 0.0)
    }
}

pub enum Helper {
    CamDir(CamDirState),
}

pub struct Plh {
    host: PlhHost,
    helper: Helper,
}

impl Plh {
    pub fn camdir(host: PlhHost, start_max_sanity: f32, max_positions: i32) -> Self {
        let k = CamDir {
            start_max_sanity,
            max_positions,
            ..CamDir::default()
        };
        Self {
            host,
            helper: Helper::CamDir(CamDirState {
                k,
                count: 0,
                list: [Vector2f::default(); CAMDIR_CAP],
            }),
        }
    }

    pub fn reset(&mut self) {
        match &mut self.helper {
            Helper::CamDir(s) => b::camdir_reset(s),
        }
    }

    pub fn update(&mut self, dt: f32) {
        match &mut self.helper {
            Helper::CamDir(s) => b::camdir_update(s, self.host.q(bq::SANITY), dt),
        }
    }

    pub fn camdir_add(&mut self, yaw: bool, x: f32) -> f32 {
        match &mut self.helper {
            Helper::CamDir(s) => b::camdir_add(s, yaw, x),
        }
    }

    pub fn state(&self) -> &[u8] {
        match &self.helper {
            Helper::CamDir(s) => {
                let k: *const CamDir = &s.k;
                unsafe { std::slice::from_raw_parts(k.cast(), size_of::<CamDir>()) }
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_plh_camdir_new(
    host: PlhHost,
    start_max_sanity: f32,
    max_positions: i32,
) -> *mut Plh {
    Box::into_raw(Box::new(Plh::camdir(host, start_max_sanity, max_positions)))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_plh_free(p: *mut Plh) {
    if !p.is_null() {
        drop(unsafe { Box::from_raw(p) });
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_plh_reset(p: *mut Plh) {
    unsafe { &mut *p }.reset();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_plh_update(p: *mut Plh, dt: f32) {
    unsafe { &mut *p }.update(dt);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_plh_camdir_add(p: *mut Plh, yaw: bool, x: f32) -> f32 {
    unsafe { &mut *p }.camdir_add(yaw, x)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_plh_state(p: *const Plh, size: *mut usize) -> *const c_void {
    let st = unsafe { &*p }.state();
    unsafe { *size = st.len() };
    st.as_ptr().cast()
}
