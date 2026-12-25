//! C ABI for the opaque H2 handles, mirrored in `HPL2/core/include/resources/RustResourcesH2.h`.

use super::config::Config;
use super::searcher::Searcher;
use crate::physics::cxx::{CxxStr, cxx, ptr_member};
use crate::string;
use crate::string_ffi::{Sink, emit, units};
use std::ffi::c_void;

unsafe fn searcher<'a>(this: *const u8) -> &'a mut Searcher {
    unsafe { ptr_member(this, 0) }
}

#[unsafe(export_name = "_ZN3hpl13cFileSearcherC1Ev")]
unsafe extern "C" fn searcher_new(this: *mut *mut Searcher) {
    unsafe { this.write(Box::into_raw(Box::default())) };
}

#[unsafe(export_name = "_ZN3hpl13cFileSearcherD1Ev")]
unsafe extern "C" fn searcher_free(this: *mut *mut Searcher) {
    drop(unsafe { Box::from_raw(this.read()) });
}

cxx! { searcher;
    "_ZN3hpl13cFileSearcher12AddDirectoryERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEERKNS2_IcS3_IcESaIcEEEb" searcher_add_directory[this, s](dir: *const CxxStr, mask: *const CxxStr, sub_dirs: bool) => s.add_directory(CxxStr::wide(dir), CxxStr::bytes(mask), sub_dirs);
    "_ZN3hpl13cFileSearcher16ClearDirectoriesEv" searcher_clear[this, s]() => s.clear();
    "_ZN3hpl13cFileSearcher11GetFilePathERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPi" searcher_get[this, s](name: *const CxxStr, equal_count: *mut i32) -> *const CxxStr => s.file_path(CxxStr::bytes(name), equal_count.as_mut());
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_h2_cfg_new() -> *mut Config {
    Box::into_raw(Box::default())
}

/// # Safety
/// `cfg` comes from `ohpl_h2_cfg_new` and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h2_cfg_free(cfg: *mut Config) {
    // SAFETY: caller contract.
    drop(unsafe { Box::from_raw(cfg) });
}

/// 0 ok, 1 open failed, 2 CRC check failed, 3 parse failed.
///
/// # Safety
/// `cfg` live; `file` valid for `n` wide units.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h2_cfg_load(
    cfg: *mut Config,
    file: *const u32,
    n: usize,
    use_crc: bool,
) -> i32 {
    // SAFETY: caller contract.
    let (cfg, file) = unsafe { (&mut *cfg, units(file, n)) };
    cfg.load(&string::wide_to_utf8(file), use_crc) as i32
}

/// 0 ok, 1 open or write failed.
///
/// # Safety
/// `cfg` live; `file` valid for `n` wide units.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h2_cfg_save(
    cfg: *const Config,
    file: *const u32,
    n: usize,
    use_crc: bool,
) -> i32 {
    // SAFETY: caller contract.
    let (cfg, file) = unsafe { (&*cfg, units(file, n)) };
    cfg.save(&string::wide_to_utf8(file), use_crc) as i32
}

/// # Safety
/// `cfg` live; byte arguments valid for their lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h2_cfg_set(
    cfg: *mut Config,
    level: *const u8,
    ln: usize,
    name: *const u8,
    nn: usize,
    val: *const u8,
    vn: usize,
) {
    // SAFETY: caller contract.
    let (cfg, level, name, val) =
        unsafe { (&mut *cfg, units(level, ln), units(name, nn), units(val, vn)) };
    cfg.set(level, name, val);
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h2_cfg_set_int(
    cfg: *mut Config,
    level: *const u8,
    ln: usize,
    name: *const u8,
    nn: usize,
    val: i32,
) {
    let (cfg, level, name) = unsafe { (&mut *cfg, units(level, ln), units(name, nn)) };
    cfg.set_int(level, name, val);
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h2_cfg_set_float(
    cfg: *mut Config,
    level: *const u8,
    ln: usize,
    name: *const u8,
    nn: usize,
    val: f32,
) {
    let (cfg, level, name) = unsafe { (&mut *cfg, units(level, ln), units(name, nn)) };
    cfg.set_float(level, name, val);
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h2_cfg_set_bool(
    cfg: *mut Config,
    level: *const u8,
    ln: usize,
    name: *const u8,
    nn: usize,
    val: bool,
) {
    let (cfg, level, name) = unsafe { (&mut *cfg, units(level, ln), units(name, nn)) };
    cfg.set_bool(level, name, val);
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h2_cfg_set_floats(
    cfg: *mut Config,
    level: *const u8,
    ln: usize,
    name: *const u8,
    nn: usize,
    vals: *const f32,
    n: usize,
) {
    let (cfg, level, name, vals) =
        unsafe { (&mut *cfg, units(level, ln), units(name, nn), units(vals, n)) };
    cfg.set_floats(level, name, vals);
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h2_cfg_set_ints(
    cfg: *mut Config,
    level: *const u8,
    ln: usize,
    name: *const u8,
    nn: usize,
    vals: *const i32,
    n: usize,
) {
    let (cfg, level, name, vals) =
        unsafe { (&mut *cfg, units(level, ln), units(name, nn), units(vals, n)) };
    cfg.set_ints(level, name, vals);
}

/// # Safety
/// `cfg` live; byte arguments valid for their lengths; `sink` accepts `ctx`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h2_cfg_get(
    cfg: *const Config,
    level: *const u8,
    ln: usize,
    name: *const u8,
    nn: usize,
    sink: Sink<u8>,
    ctx: *mut c_void,
) -> bool {
    // SAFETY: caller contract.
    let (cfg, level, name) = unsafe { (&*cfg, units(level, ln), units(name, nn)) };
    let Some(v) = cfg.get(level, name) else {
        return false;
    };
    // SAFETY: caller contract.
    unsafe { emit(sink, ctx, v) };
    true
}
