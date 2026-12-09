//! C ABI of `h4_res.rs`, mirrored in `HPL2/core/include/resources/RustResourcesH4.h`.

use super::h4_res::{Res, ResOps};
use crate::backend::sdl::fs;
use crate::physics::cxx::{CxxStr, cxx, ptr_member, val_member};
use crate::platform::{Kind, SystemEnv, special_path};
use crate::resmgr;
use crate::string_ffi::units;
use crate::system::ser_file::narrow;
use std::ffi::{CStr, c_char, c_void};

/// # Safety
/// `ops` is a valid table whose callbacks accept its `ctx` for the life of the returned handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h4_res_new(ops: *const ResOps) -> *mut Res {
    // SAFETY: caller contract; the table is plain data.
    Box::into_raw(Box::new(Res::new(unsafe { std::ptr::read(ops) })))
}

/// # Safety
/// `r` live; pointers valid for their lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h4_res_add_dir(
    r: *const Res,
    dir: *const u32,
    dn: usize,
    sub: bool,
    mask: *const u8,
    mn: usize,
) -> bool {
    // SAFETY: caller contract.
    unsafe { &*r }.add_resource_dir(unsafe { units(dir, dn) }, sub, unsafe { units(mask, mn) })
}

/// # Safety
/// `r` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h4_res_clear_dirs(r: *const Res) {
    // SAFETY: caller contract.
    unsafe { &*r }.clear_dirs();
}

/// # Safety
/// `r` live; `name` valid for `n` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h4_res_add_loader(
    r: *mut Res,
    area: bool,
    name: *const u8,
    n: usize,
    loader: *mut c_void,
    set_default: bool,
) {
    // SAFETY: caller contract.
    let (r, name) = unsafe { (&mut *r, units(name, n)) };
    if area {
        r.add_area_loader(name, loader, set_default);
    } else {
        r.add_entity_loader(name, loader, set_default);
    }
}

/// # Safety
/// `r` live; `name` valid for `n` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h4_res_get_loader(
    r: *const Res,
    area: bool,
    name: *const u8,
    n: usize,
) -> *mut c_void {
    // SAFETY: caller contract.
    let (r, name) = unsafe { (&*r, units(name, n)) };
    if area {
        r.area_loader(name)
    } else {
        r.entity_loader(name)
    }
}

/// # Safety
/// `r` live; pointers valid for their lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h4_res_dirs_file(
    r: *const Res,
    file: *const u8,
    n: usize,
    alt: *const u32,
    an: usize,
) -> bool {
    // SAFETY: caller contract.
    unsafe { &*r }.load_resource_dirs_file(unsafe { units(file, n) }, unsafe { units(alt, an) })
}

/// # Safety
/// `r` live; `name` valid for `n` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h4_res_load_xml(
    r: *mut Res,
    name: *const u8,
    n: usize,
) -> *mut c_void {
    // SAFETY: caller contract.
    unsafe { &mut *r }.load_xml_document(unsafe { units(name, n) })
}

/// # Safety
/// `r` live; `name` valid for `n` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h4_res_load_bin(
    r: *mut Res,
    name: *const u8,
    n: usize,
) -> *mut c_void {
    // SAFETY: caller contract.
    unsafe { &mut *r }.load_binary_buffer(unsafe { units(name, n) })
}

/// # Safety
/// `r` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h4_res_destroy_xml(r: *mut Res, doc: *mut c_void) {
    // SAFETY: caller contract.
    unsafe { &mut *r }.destroy_xml_document(doc);
}

/// # Safety
/// `r` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h4_res_destroy_bin(r: *mut Res, buf: *mut c_void) {
    // SAFETY: caller contract.
    unsafe { &mut *r }.destroy_binary_buffer(buf);
}

const RS: usize = 40;
const INIT: usize = 48;
const FILE_SEARCHER: usize = 80;

unsafe fn res<'a>(this: *const u8) -> &'a mut Res {
    unsafe { ptr_member(this, RS) }
}

fn slot(this: *const u8, off: usize) -> *mut *mut c_void {
    this.cast_mut().wrapping_add(off).cast()
}

#[cfg_attr(test, link(name = "stdc++"))]
unsafe extern "C" {
    #[link_name = "_ZNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEC1EPKwmRKS3_"]
    fn wstring_init(this: *mut u8, p: *const u32, n: usize, alloc: *const u8);
}

cxx! { res;
    "_ZN3hpl10cResources7DestroyEv" destroy[this, r]() => {
        r.dump_managers(c"end");
        r.shutdown();
        drop(Box::from_raw(slot(this, RS).read().cast::<Res>()));
        slot(this, RS).write(std::ptr::null_mut());
    };
    "_ZN3hpl10cResources4InitEPNS_9cGraphicsEPNS_7cSystemEPNS_6cSoundEPNS_6cSceneEPNS_4cGuiEPNS_8cPhysicsE" init[this, r](g: *mut c_void, s: *mut c_void, snd: *mut c_void, sc: *mut c_void, gui: *mut c_void, ph: *mut c_void) => {
        let args = [g, s, snd, sc, gui, ph];
        slot(this, INIT).write(args.as_ptr().cast_mut().cast());
        r.init();
        slot(this, INIT).write(std::ptr::null_mut());
    };
    "_ZN3hpl10cResources12DumpManagersEPKc" dump_managers[this, r](when: *const c_char) => r.dump_managers(CStr::from_ptr(when));
    "_ZN3hpl10cResources6UpdateEf" update[this, r](dt: f32) => r.update(i64::from(dt.to_bits().cast_signed()));
    "_ZN3hpl10cResources15GetFileSearcherEv" file_searcher[this, r]() -> *mut c_void => val_member(this, FILE_SEARCHER);
}

pub fn cache_file_dirs(home: &[u8], file: &[u32], ext: &[u32]) -> Vec<u32> {
    let (path, dirs) = resmgr::cache_file(&fs::to_wide(home), file, ext);
    for d in dirs {
        let dir = narrow(path.get(..d).unwrap_or_default());
        if !fs::folder_exists(&dir) {
            fs::create_folder(&dir);
        }
    }
    path
}

unsafe extern "C" fn cache_file(file: *const CxxStr, ext: *const CxxStr, out: *mut u8) -> *mut u8 {
    let home = special_path(&SystemEnv, Kind::CacheHome).unwrap_or_default();
    unsafe {
        let path = cache_file_dirs(&home, CxxStr::wide(file), CxxStr::wide(ext));
        wstring_init(out, path.as_ptr(), path.len(), &0u8);
    }
    out
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
#[unsafe(export_name = "_ZN3hpl10cResources12GetCacheFileERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEES8_")]
unsafe extern "C" fn cache_file_sret() {
    std::arch::naked_asm!("mov x2, x8", "b {imp}", imp = sym cache_file)
}

#[cfg(not(target_arch = "aarch64"))]
#[unsafe(export_name = "_ZN3hpl10cResources12GetCacheFileERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEES8_")]
unsafe extern "C" fn cache_file_sret(
    out: *mut u8,
    file: *const CxxStr,
    ext: *const CxxStr,
) -> *mut u8 {
    unsafe { cache_file(file, ext, out) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(C)]
    struct WString {
        p: *const u32,
        n: usize,
        buf: [u64; 2],
    }

    unsafe extern "C" {
        #[link_name = "_ZN3hpl10cResources12GetCacheFileERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEES8_"]
        fn get_cache_file(file: *const CxxStr, ext: *const CxxStr) -> WString;
    }

    fn wide(s: &[u8]) -> Vec<u32> {
        crate::string::utf8_to_wide(s)
    }

    #[test]
    fn cache_file_creates_each_parent_under_the_cache_home() {
        let root = std::env::temp_dir().join(format!("ohpl-h2a3-{}", std::process::id()));
        let home = [root.as_os_str().as_encoded_bytes(), b"/"].concat();
        let path = cache_file_dirs(&home, &wide(b"/game/a/b.dae"), &wide(b"msh"));
        assert_eq!(
            crate::string::wide_to_utf8(&path),
            [home.as_slice(), b"open-hpl/files/game/a/b.msh"].concat()
        );
        assert!(root.join("open-hpl/files/game/a").is_dir());
        assert!(!root.join("open-hpl/files/game/a/b.msh").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn get_cache_file_returns_the_path_through_the_sret_shim() {
        let (file, ext) = (wide(b"ohpl-h2a3-sret.dae"), wide(b"msh"));
        let file_str = [file.as_ptr().expose_provenance(), file.len(), 0, 0];
        let ext_str = [ext.as_ptr().expose_provenance(), ext.len(), 0, 0];
        let out = unsafe { get_cache_file(file_str.as_ptr().cast(), ext_str.as_ptr().cast()) };
        let path = unsafe { std::slice::from_raw_parts(out.p, out.n) };
        let home = special_path(&SystemEnv, Kind::CacheHome).unwrap_or_default();
        assert_eq!(
            crate::string::wide_to_utf8(path),
            [home.as_slice(), b"open-hpl/files/ohpl-h2a3-sret.msh"].concat()
        );
        assert!(out.buf[0] >= out.n as u64);
    }
}
