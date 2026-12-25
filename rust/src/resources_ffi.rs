//! C ABI for `resources.rs`, mirrored in `HPL2/core/include/resources/RustResources.h`.
//! Handles are owned by the C++ object that created them; resource and loader pointers are opaque.

use crate::hplmap::abi::{LogKind, engine_log};
use crate::physics::cxx::{CxxStr, cxx};
use crate::resources::h3_ffi::ohpl_h3_log_create_get;
use crate::resources::h3_ops::unix_time;
use crate::resources::{ExtList, LoaderTable, MapEntry, ResMap, ResMeta};
use crate::string_ffi::units;
use std::ffi::c_void;

type Matches = unsafe extern "C" fn(*mut c_void, *mut c_void) -> bool;

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_resmap_new() -> *mut ResMap {
    Box::into_raw(Box::default())
}

/// # Safety
/// `m` comes from `ohpl_resmap_new` and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_resmap_free(m: *mut ResMap) {
    // SAFETY: caller contract.
    drop(unsafe { Box::from_raw(m) });
}

/// # Safety
/// `m` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_resmap_len(m: *const ResMap) -> usize {
    // SAFETY: caller contract.
    unsafe { &*m }.len()
}

/// Entry `i`, valid until the next insert or remove; null past the end.
///
/// # Safety
/// `m` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_resmap_at(m: *mut ResMap, i: usize) -> *mut MapEntry {
    // SAFETY: caller contract.
    unsafe { &mut *m }.at(i)
}

/// # Safety
/// `m` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_resmap_insert(m: *mut ResMap, hash: u32, res: *mut c_void) {
    // SAFETY: caller contract.
    unsafe { &mut *m }.insert(hash, res);
}

/// # Safety
/// `m` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_resmap_remove(m: *mut ResMap, hash: u32, res: *mut c_void) -> bool {
    // SAFETY: caller contract.
    unsafe { &mut *m }.remove(hash, res)
}

/// First resource under `hash` for which `matches(ctx, res)` holds, or null.
///
/// # Safety
/// `m` live; `matches` accepts `ctx` and must not touch the map.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_resmap_find(
    m: *const ResMap,
    hash: u32,
    matches: Matches,
    ctx: *mut c_void,
) -> *mut c_void {
    // SAFETY: caller contract.
    unsafe { &*m }.find(hash, |r| unsafe { matches(ctx, r) })
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_exts_new() -> *mut ExtList {
    Box::into_raw(Box::default())
}

/// # Safety
/// `e` comes from `ohpl_exts_new` and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_exts_free(e: *mut ExtList) {
    // SAFETY: caller contract.
    drop(unsafe { Box::from_raw(e) });
}

/// # Safety
/// `e` live; `s` valid for `n`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_exts_add(e: *mut ExtList, s: *const u8, n: usize) {
    // SAFETY: caller contract.
    unsafe { &mut *e }.0.push(unsafe { units(s, n) }.to_vec());
}

/// # Safety
/// `e` live; `s` valid for `n`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_exts_supports(e: *const ExtList, s: *const u8, n: usize) -> bool {
    // SAFETY: caller contract.
    unsafe { &*e }.supports(unsafe { units(s, n) })
}

/// # Safety
/// `e` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_exts_len(e: *const ExtList) -> usize {
    // SAFETY: caller contract.
    unsafe { &*e }.0.len()
}

/// Extension `i` as (pointer, length), valid until the list changes.
///
/// # Safety
/// `e` live; `n` writable. Out-of-range `i` yields length 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_exts_at(e: *const ExtList, i: usize, n: *mut usize) -> *const u8 {
    // SAFETY: caller contract.
    let s = unsafe { &*e }.0.get(i).map_or(&[][..], Vec::as_slice);
    // SAFETY: caller contract.
    unsafe { *n = s.len() };
    s.as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_loaders_new() -> *mut LoaderTable {
    Box::into_raw(Box::default())
}

/// # Safety
/// `t` comes from `ohpl_loaders_new` and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_loaders_free(t: *mut LoaderTable) {
    // SAFETY: caller contract.
    drop(unsafe { Box::from_raw(t) });
}

/// # Safety
/// `t` live; `exts` outlives the table's lookups.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_loaders_add(
    t: *mut LoaderTable,
    loader: *mut c_void,
    exts: *const ExtList,
) {
    // SAFETY: caller contract.
    unsafe { (&mut *t).add(loader, exts) };
}

/// # Safety
/// `t` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_loaders_len(t: *const LoaderTable) -> usize {
    // SAFETY: caller contract.
    unsafe { &*t }.len()
}

/// # Safety
/// `t` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_loaders_at(t: *const LoaderTable, i: usize) -> *mut c_void {
    // SAFETY: caller contract.
    unsafe { &*t }.at(i)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_resmeta_dec_user(m: *mut ResMeta) {
    unsafe { &mut *m }.dec_user();
}

const NAME_OFFSET: usize = 8;
const META_OFFSET: usize = 40;
const FULL_PATH_OFFSET: usize = 80;

#[cfg_attr(test, link(name = "stdc++"))]
unsafe extern "C" {
    #[link_name = "_ZNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEC1ERKS4_"]
    fn string_copy(this: *mut CxxStr, other: *const CxxStr);
    #[link_name = "_ZNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEC1ERKS4_"]
    fn wstring_copy(this: *mut CxxStr, other: *const CxxStr);
    #[link_name = "_ZNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEaSERKS4_"]
    fn wstring_assign(this: *mut CxxStr, other: *const CxxStr) -> *mut CxxStr;
}

fn member<T>(this: *const u8, offset: usize) -> *mut T {
    this.cast_mut().wrapping_add(offset).cast()
}

unsafe fn meta<'a>(this: *const u8) -> &'a mut ResMeta {
    unsafe { &mut *member(this, META_OFFSET) }
}

#[unsafe(export_name = "_ZN3hpl13iResourceBaseC2ERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKNS2_IwS3_IwESaIwEEEm")]
unsafe extern "C" fn construct_resource(
    this: *mut u8,
    name: *const CxxStr,
    full_path: *const CxxStr,
    prio: u64,
) {
    unsafe {
        string_copy(member(this, NAME_OFFSET), name);
        member::<ResMeta>(this, META_OFFSET).write(ResMeta::new(prio as u32, unix_time()));
        wstring_copy(member(this, FULL_PATH_OFFSET), full_path);
    }
}

fn destroyed_line(m: &ResMeta, name: &[u8], enabled: bool) -> Option<Vec<u8>> {
    (m.log_destruction && enabled).then(|| [b"  Destroyed resource '", name, b"'\n"].concat())
}

cxx! { meta;
    "_ZN3hpl13iResourceBase12IncUserCountEv" inc_user_count[this, m]() => m.inc_user(unix_time());
    "_ZN3hpl13iResourceBase11SetFullPathERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEE" set_full_path[this, m](path: *const CxxStr) => {
        wstring_assign(member(this, FULL_PATH_OFFSET), path);
    };
    "_ZN3hpl13iResourceBase12LogDestroyedEv" log_destroyed[this, m]() => {
        let name = CxxStr::bytes(member(this, NAME_OFFSET));
        if let Some(line) = destroyed_line(m, name, ohpl_h3_log_create_get()) {
            engine_log(LogKind::Log, &line);
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hplmap::abi::engine_log_taken;

    unsafe extern "C" {
        #[link_name = "_ZNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEC1EPKcmRKS3_"]
        fn string_new(this: *mut CxxStr, p: *const u8, n: usize, alloc: *const u8);
        #[link_name = "_ZNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEC1EPKwmRKS3_"]
        fn wstring_new(this: *mut u8, p: *const u32, n: usize, alloc: *const u8);
        #[link_name = "_ZNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEED1Ev"]
        fn string_drop(this: *mut CxxStr);
        #[link_name = "_ZNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEED1Ev"]
        fn wstring_drop(this: *mut CxxStr);
    }

    struct Resource(Box<[u64; 14]>);

    impl Resource {
        fn new(name: &[u8], path: &[u32], prio: u64) -> Self {
            let mut object = Self(Box::new([u64::MAX; 14]));
            let (mut n, mut p) = ([0u64; 4], [0u64; 4]);
            unsafe {
                string_new(n.as_mut_ptr().cast(), name.as_ptr(), name.len(), &0);
                wstring_new(p.as_mut_ptr().cast(), path.as_ptr(), path.len(), &0);
                construct_resource(
                    object.0.as_mut_ptr().cast(),
                    n.as_ptr().cast(),
                    p.as_ptr().cast(),
                    prio,
                );
                string_drop(n.as_mut_ptr().cast());
                wstring_drop(p.as_mut_ptr().cast());
            }
            object
        }

        fn this(&mut self) -> *const u8 {
            self.0.as_mut_ptr().cast()
        }

        fn full_path(&mut self) -> Vec<u32> {
            unsafe { CxxStr::wide(member(self.this(), FULL_PATH_OFFSET)) }.to_vec()
        }
    }

    impl Drop for Resource {
        fn drop(&mut self) {
            unsafe {
                string_drop(member(self.this(), NAME_OFFSET));
                wstring_drop(member(self.this(), FULL_PATH_OFFSET));
            }
        }
    }

    const LONG_NAME: &[u8] = b"textures/a_name_beyond_the_small_string.dds";

    #[test]
    fn resource_constructor_copies_strings_and_resets_bookkeeping() {
        let path: Vec<u32> = (0..40).map(|i| 0x1F600 + i).collect();
        let before = unix_time();
        let mut r = Resource::new(LONG_NAME, &path, 0x1_0000_0007);
        let name = unsafe { CxxStr::bytes(member(r.this(), NAME_OFFSET)) };
        assert_eq!(name, LONG_NAME);
        assert_eq!(r.full_path(), path);
        let m = unsafe { meta(r.this()) };
        assert_eq!((m.handle, m.size, m.prio, m.user_count), (0, 0, 7, 0));
        assert!(!m.log_destruction);
        assert!((before..=unix_time()).contains(&m.time));
    }

    #[test]
    fn inc_user_count_counts_and_refreshes_the_time() {
        let mut r = Resource::new(b"a", &[], 0);
        unsafe { meta(r.this()) }.time = 1;
        let before = unix_time();
        unsafe {
            inc_user_count(r.this());
            inc_user_count(r.this());
        }
        let m = unsafe { meta(r.this()) };
        assert_eq!(m.user_count, 2);
        assert!((before..=unix_time()).contains(&m.time));
    }

    #[test]
    fn set_full_path_replaces_the_path_and_accepts_its_own() {
        let mut r = Resource::new(b"a", &[1, 2, 3], 0);
        let mut other = Resource::new(b"b", &[9; 50], 0);
        unsafe {
            set_full_path(r.this(), member(other.this(), FULL_PATH_OFFSET));
            set_full_path(r.this(), member(r.this(), FULL_PATH_OFFSET));
        }
        assert_eq!(r.full_path(), [9; 50]);
    }

    #[test]
    fn destruction_is_logged_only_when_both_switches_are_on() {
        let mut m = ResMeta::new(0, 0);
        assert_eq!(destroyed_line(&m, b"a.dds", true), None);
        m.log_destruction = true;
        assert_eq!(destroyed_line(&m, b"a.dds", false), None);
        assert_eq!(
            destroyed_line(&m, b"a.dds", true).as_deref(),
            Some(b"  Destroyed resource 'a.dds'\n".as_slice())
        );
    }

    #[test]
    fn destroying_an_unmarked_resource_logs_nothing() {
        let mut r = Resource::new(LONG_NAME, &[], 0);
        engine_log_taken();
        unsafe { log_destroyed(r.this()) };
        assert!(engine_log_taken().is_empty());
    }

    #[test]
    fn exts_at_out_of_range_is_empty() {
        let e = ohpl_exts_new();
        let mut n = 7;
        // SAFETY: `e` is live and `n` is a local.
        unsafe {
            ohpl_exts_add(e, b"png".as_ptr(), 3);
            assert!(!ohpl_exts_at(e, 0, &mut n).is_null());
            assert_eq!(n, 3);
            ohpl_exts_at(e, 1, &mut n);
            assert_eq!(n, 0);
            ohpl_exts_free(e);
        }
    }
}
