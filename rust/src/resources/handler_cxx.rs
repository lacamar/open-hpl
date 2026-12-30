use super::h3_ops::WStr;
use super::h4_handler::HandlerOps;
use super::h4_ops::{delete_virtual, virtual_fn};
use crate::hplmap::abi::{LogKind, engine_log};
use crate::physics::cxx::{ptr_member, val_member};
use crate::resources::{ExtList, LoaderTable};
use crate::string_ffi::units;
use std::ffi::c_void;

type Ptr = *mut c_void;

const OPS: usize = 8;
const SUPPORTED_TYPES: usize = 32;
const LOADERS: usize = 56;
const LOADER_EXTENSIONS: usize = 8;

const SETUP_LOADER: usize = 2;
const H4_CALL: usize = 3;
const ADD_SUPPORTED_TYPE: usize = 4;

unsafe extern "C" fn log(_: Ptr, _: i32, msg: *const u8, n: usize) {
    engine_log(LogKind::Error, unsafe { units(msg, n) });
}

unsafe extern "C" fn call(
    this: Ptr,
    what: i32,
    loader: Ptr,
    file: WStr,
    arg: i64,
    data: Ptr,
) -> Ptr {
    unsafe {
        let h4_call: unsafe extern "C" fn(Ptr, i32, Ptr, *const WStr, i64, Ptr) -> Ptr =
            virtual_fn(this, H4_CALL);
        h4_call(this, what, loader, &raw const file, arg, data)
    }
}

#[unsafe(export_name = "_ZN3hpl22iResourceLoaderHandlerC2Ev")]
unsafe extern "C" fn construct(this: *mut u8) {
    let ops = HandlerOps {
        ctx: this.cast(),
        log,
        call,
    };
    unsafe {
        this.add(OPS).cast::<HandlerOps>().write(ops);
        this.add(SUPPORTED_TYPES).cast::<[usize; 3]>().write([0; 3]);
        this.add(LOADERS)
            .cast::<*mut LoaderTable>()
            .write(Box::into_raw(Box::default()));
    }
}

#[cfg_attr(
    not(test),
    unsafe(export_name = "_ZN3hpl22iResourceLoaderHandler9AddLoaderEPNS_15iResourceLoaderE")
)]
unsafe extern "C" fn add_loader(this: Ptr, loader: Ptr) {
    unsafe {
        let exts: *const ExtList = val_member(loader.cast(), LOADER_EXTENSIONS);
        ptr_member::<LoaderTable>(this.cast(), LOADERS).add(loader, exts);
        let setup: unsafe extern "C" fn(Ptr, Ptr) = virtual_fn(this, SETUP_LOADER);
        setup(this, loader);
        let add_type: unsafe extern "C" fn(Ptr, *const u8, usize) =
            virtual_fn(this, ADD_SUPPORTED_TYPE);
        let types = (*exts).0.clone();
        for ext in types {
            add_type(this, ext.as_ptr(), ext.len());
        }
    }
}

#[unsafe(export_name = "_ZN3hpl22iResourceLoaderHandler13DeleteLoadersEv")]
unsafe extern "C" fn delete_loaders(this: *const u8) {
    unsafe {
        let table = Box::from_raw(val_member::<*mut LoaderTable>(this, LOADERS));
        for i in 0..table.len() {
            delete_virtual(table.at(i));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        static CALLS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    fn note(s: String) {
        CALLS.with_borrow_mut(|c| c.push(s));
    }

    unsafe extern "C" fn setup_loader(_: Ptr, loader: Ptr) {
        let exts: *const ExtList = unsafe { val_member(loader.cast(), LOADER_EXTENSIONS) };
        let exts = exts.cast_mut();
        unsafe { (*exts).0.push(b"late".to_vec()) };
        note("setup".into());
    }

    unsafe extern "C" fn add_type(_: Ptr, p: *const u8, n: usize) {
        note(String::from_utf8_lossy(unsafe { units(p, n) }).into_owned());
    }

    unsafe extern "C" fn delete_loader(loader: Ptr) {
        note(format!("delete {}", unsafe {
            val_member::<usize>(loader.cast(), 16)
        }));
    }

    #[test]
    fn added_loaders_register_their_types_and_are_deleted_with_the_handler() {
        let handler_table = [
            0,
            0,
            setup_loader as *const () as usize,
            0,
            add_type as *const () as usize,
        ];
        let loader_table = [0, delete_loader as *const () as usize];
        let mut exts = ExtList(vec![b"png".to_vec()]);
        let mut handler = [0u64; 8];
        let mut loader = [
            loader_table.as_ptr().expose_provenance(),
            (&raw mut exts).expose_provenance(),
            7,
        ];
        handler[0] = handler_table.as_ptr().expose_provenance() as u64;
        let this = handler.as_mut_ptr().cast::<u8>();
        unsafe {
            construct(this);
            add_loader(this.cast(), loader.as_mut_ptr().cast());
            let table = ptr_member::<LoaderTable>(this, LOADERS);
            assert_eq!(table.find(b"late"), loader.as_mut_ptr().cast());
            delete_loaders(this);
        }
        assert_eq!(CALLS.take(), ["setup", "png", "late", "delete 7"]);
    }
}
