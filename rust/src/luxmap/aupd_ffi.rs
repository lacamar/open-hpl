//! C ABI of `aupd.rs`.

use super::a7_area::A7Area;
use super::aupd;
use std::ffi::c_void;

/// # Safety
/// `a` a live sticky block; `body` a live physics body.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_a7_area_sticky_attach_body(a: *mut A7Area, body: *mut c_void) {
    // SAFETY: caller contract.
    unsafe { aupd::attach_body(a, body as usize) };
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_a7_sticky_allow(set: bool, value: bool) -> bool {
    if set {
        aupd::set_allow_attachment(value);
    }
    aupd::allow_attachment()
}
