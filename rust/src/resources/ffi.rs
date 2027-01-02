//! C ABI for the opaque H2 handles, mirrored in `HPL2/core/include/resources/RustResourcesH2.h`.

use super::searcher::Searcher;
use crate::physics::cxx::{CxxStr, cxx, ptr_member};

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
