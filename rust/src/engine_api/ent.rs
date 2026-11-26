use crate::scene::h10::{self, EntBox, Host};
use crate::types::{Matrixf, Vector3f};
use std::sync::atomic::{AtomicPtr, Ordering};

static HOST: AtomicPtr<Host> = AtomicPtr::new(std::ptr::null_mut());

unsafe extern "C" fn nop(_: usize) {}

static NOP_HOST: Host = Host {
    ent_on_updated: nop,
    ent_callbacks: nop,
    node_delete: nop,
};

pub(crate) const ENT_POD: usize = 8;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_engine_api_set_host(h: *const Host) {
    HOST.store(h.cast_mut(), Ordering::Release);
}

fn host<'a>() -> &'a Host {
    unsafe { HOST.load(Ordering::Acquire).as_ref() }.unwrap_or(&NOP_HOST)
}

fn translation(m: &Matrixf) -> Vector3f {
    Vector3f {
        x: m.m[0][3],
        y: m.m[1][3],
        z: m.m[2][3],
    }
}

#[derive(Clone, Copy)]
pub struct Ent(*mut EntBox);

impl Ent {
    pub unsafe fn from_pod(pod: *mut EntBox) -> Ent {
        Ent(pod)
    }

    pub unsafe fn from_entity(entity: usize) -> Ent {
        Ent(unsafe { *(entity as *const u8).add(ENT_POD).cast::<*mut EntBox>() })
    }

    pub fn pod(self) -> *mut EntBox {
        self.0
    }

    pub fn ext(self) -> usize {
        unsafe { (*self.0).s.ext }
    }

    pub fn active(self) -> bool {
        unsafe { (*self.0).s.active }
    }

    pub fn set_active(self, v: bool) {
        unsafe { (*self.0).s.active = v };
    }

    pub fn local_matrix(self) -> Matrixf {
        unsafe { (*self.0).s.local }
    }

    pub fn local_position(self) -> Vector3f {
        translation(&self.local_matrix())
    }

    pub fn world_matrix(self) -> Matrixf {
        unsafe {
            h10::ent_update_world(host(), self.0);
            (*self.0).s.world
        }
    }

    pub fn world_position(self) -> Vector3f {
        translation(&self.world_matrix())
    }

    pub fn set_matrix(self, m: &Matrixf) {
        unsafe { h10::ent_set_matrix(host(), self.0, m) };
    }

    pub fn set_position(self, p: Vector3f) {
        unsafe { h10::ent_set_position(host(), self.0, p) };
    }
}
