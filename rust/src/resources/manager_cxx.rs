use super::h3_ops::{Create, ERROR, Flow, Info, Ops, Str, WARNING, WStr, c};
use super::h4_ffi::{FILE_SEARCHER, LOW_LEVEL_RESOURCES};
use super::h4_ops::{delete_virtual, virtual_fn};
use super::manager::Manager;
use super::searcher::Searcher;
use crate::hplmap::abi::{LogKind, engine_log};
use crate::physics::cxx::{CxxStr, CxxView, ptr_member, val_member};
use crate::resources::ResMeta;
use crate::string_ffi::{Sink, units};
use std::ffi::{CStr, c_char, c_void};
use std::io::Write;
use std::os::unix::ffi::OsStringExt;
use std::sync::atomic::{AtomicPtr, Ordering};

type Ptr = *mut c_void;

const MANAGER: usize = 8;
const OPS: usize = 16;
const MAP: usize = 96;
const MAP_OWNED: usize = 104;
const SEARCHER: usize = 112;
const LOW_RESOURCES: usize = 120;
const LOW_SYSTEM: usize = 128;
const PARTICLE_GRAPHICS: usize = 136;
const PARTICLE_RESOURCES: usize = 144;

const RESOURCES_LOW_SYSTEM: usize = 72;

const RESOURCE_NAME: usize = 8;
const RESOURCE_META: usize = 40;
const RESOURCE_PATH: usize = 80;

const DESTROY: usize = 2;
const H3_CREATE: usize = 6;
const H3_CALL: usize = 7;
const H3_TEXT: usize = 8;

#[unsafe(export_name = "_ZN3hpl16iResourceManager18mpLoadTickCallbackE")]
static LOAD_TICK: AtomicPtr<()> = AtomicPtr::new(std::ptr::null_mut());

#[cfg_attr(test, link(name = "stdc++"))]
unsafe extern "C" {
    #[link_name = "_ZN3hpl9cPlatform18GetApplicationTimeEv"]
    fn application_time() -> u64;
    #[link_name = "_ZN3hpl18cEngineDiagnostics11AddLoadTimeERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEd"]
    fn add_load_time(name: *const CxxStr, ms: f64);
    #[link_name = "_ZTVN3hpl16cParticleManagerE"]
    static PARTICLE_VTABLE: [usize; 3];
}

unsafe extern "C" fn log(_: Ptr, level: i32, msg: *const u8, n: usize) {
    let kind = match level {
        ERROR => LogKind::Error,
        WARNING => LogKind::Warning,
        _ => LogKind::Log,
    };
    engine_log(kind, unsafe { units(msg, n) });
}

unsafe extern "C" fn now(_: Ptr) -> u64 {
    unsafe { application_time() }
}

unsafe extern "C" fn file_path(
    this: Ptr,
    name: *const u8,
    n: usize,
    count: *mut i32,
    len: *mut usize,
) -> *const u32 {
    unsafe {
        let searcher: *const u8 = val_member(this.cast(), SEARCHER);
        let searcher: &mut Searcher = ptr_member(searcher, 0);
        let path = CxxStr::wide(searcher.file_path(units(name, n), count.as_mut()));
        *len = path.len();
        path.as_ptr()
    }
}

unsafe extern "C" fn info(_: Ptr, resource: Ptr, out: *mut Info) {
    let res = resource.cast::<u8>();
    unsafe {
        let name = Str::of(CxxStr::bytes(res.add(RESOURCE_NAME).cast()));
        let path = WStr::of(CxxStr::wide(res.add(RESOURCE_PATH).cast()));
        let meta = res.add(RESOURCE_META).cast::<ResMeta>();
        out.write(Info { name, path, meta });
    }
}

unsafe extern "C" fn destroy(_: Ptr, resource: Ptr) {
    unsafe { delete_virtual(resource) };
}

unsafe extern "C" fn load_done(_: Ptr, name: *const u8, n: usize, elapsed: u64) {
    unsafe { add_load_time(CxxView::new(units(name, n)).as_cxx(), elapsed as f64) };
    let tick = LOAD_TICK.load(Ordering::Relaxed);
    if !tick.is_null() {
        unsafe { std::mem::transmute::<*mut (), unsafe extern "C" fn()>(tick)() };
    }
}

unsafe extern "C" fn create(this: Ptr, what: *mut Create) -> Ptr {
    unsafe {
        let h3_create: unsafe extern "C" fn(Ptr, *mut Create) -> Ptr = virtual_fn(this, H3_CREATE);
        h3_create(this, what)
    }
}

unsafe extern "C" fn call(this: Ptr, what: i32, obj: Ptr, arg: i64) -> i64 {
    unsafe {
        if what == c::DESTROY_VIRTUAL {
            let destroy: unsafe extern "C" fn(Ptr, Ptr) = virtual_fn(this, DESTROY);
            destroy(this, obj);
            return 0;
        }
        let h3_call: unsafe extern "C" fn(Ptr, i32, Ptr, i64) -> i64 = virtual_fn(this, H3_CALL);
        h3_call(this, what, obj, arg)
    }
}

unsafe extern "C" fn text(this: Ptr, what: i32, obj: Ptr, path: WStr, sink: Sink<u8>, ctx: Ptr) {
    unsafe {
        let h3_text: unsafe extern "C" fn(Ptr, i32, Ptr, *const WStr, Sink<u8>, Ptr) =
            virtual_fn(this, H3_TEXT);
        h3_text(this, what, obj, &raw const path, sink, ctx);
    }
}

#[unsafe(export_name = "_ZN3hpl16iResourceManagerC2EPNS_13cFileSearcherEPNS_18iLowLevelResourcesEPNS_15iLowLevelSystemE")]
unsafe extern "C" fn construct(this: *mut u8, searcher: Ptr, low_resources: Ptr, low_system: Ptr) {
    let manager = Box::into_raw(Box::<Manager>::default());
    let ops = Ops {
        ctx: this.cast(),
        log,
        now,
        file_path,
        info,
        destroy,
        load_done,
        create,
        call,
        text,
    };
    unsafe {
        this.add(MANAGER).cast::<*mut Manager>().write(manager);
        this.add(OPS).cast::<Ops>().write(ops);
        this.add(MAP)
            .cast::<Ptr>()
            .write((&raw mut *(*manager).map_mut()).cast());
        this.add(MAP_OWNED).write(0);
        this.add(SEARCHER).cast::<Ptr>().write(searcher);
        this.add(LOW_RESOURCES).cast::<Ptr>().write(low_resources);
        this.add(LOW_SYSTEM).cast::<Ptr>().write(low_system);
    }
}

#[cfg_attr(
    not(test),
    unsafe(export_name = "_ZN3hpl16cParticleManagerC1EPNS_9cGraphicsEPNS_10cResourcesE")
)]
unsafe extern "C" fn construct_particle(this: *mut u8, graphics: Ptr, resources: *const u8) {
    unsafe {
        construct(
            this,
            val_member(resources, FILE_SEARCHER),
            val_member(resources, LOW_LEVEL_RESOURCES),
            val_member(resources, RESOURCES_LOW_SYSTEM),
        );
        let vptr = (&raw const PARTICLE_VTABLE).cast::<usize>().add(2);
        this.cast::<*const usize>().write(vptr);
        this.add(PARTICLE_GRAPHICS).cast::<Ptr>().write(graphics);
        this.add(PARTICLE_RESOURCES)
            .cast::<*const u8>()
            .write(resources);
    }
}

unsafe fn flow<'a>(this: *const u8) -> Flow<'a> {
    unsafe { Flow::from_raw(val_member(this, MANAGER), &*this.add(OPS).cast()) }
}

unsafe fn type_name<'a>(this: *const u8) -> &'a [u8] {
    unsafe {
        let vptr = this.cast::<*const *const *const c_char>().read();
        let name = CStr::from_ptr(vptr.sub(1).read().add(1).read()).to_bytes();
        name.strip_prefix(b"*").unwrap_or(name)
    }
}

#[cfg_attr(
    not(test),
    unsafe(export_name = "_ZN3hpl16iResourceManager9DumpStateEPKc")
)]
unsafe extern "C" fn dump_state(this: *const u8, when: *const c_char) {
    let Some(path) = std::env::var_os("OHPL_RS_MGRDUMP") else {
        return;
    };
    let manager: &mut Manager = unsafe { ptr_member(this, MANAGER) };
    let mut lines: Vec<Vec<u8>> = manager
        .resources()
        .into_iter()
        .map(|r| unsafe {
            let res = r.cast_const().cast::<u8>();
            let users = (*res.add(RESOURCE_META).cast::<ResMeta>()).user_count;
            let name = CxxStr::bytes(res.add(RESOURCE_NAME).cast());
            [name, b"\t", users.to_string().as_bytes()].concat()
        })
        .collect();
    lines.sort();
    let (when, class) = unsafe { (CStr::from_ptr(when).to_bytes(), type_name(this)) };
    let count = lines.len().to_string();
    let mut out = [when, b" ", class, b" ", count.as_bytes(), b"\n"].concat();
    for line in lines {
        out.extend([b"  ".as_slice(), &line, b"\n"].concat());
    }
    let path = std::path::PathBuf::from(std::ffi::OsString::from_vec(path.into_vec()));
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
    {
        let _ = file.write_all(&out);
    }
}

#[unsafe(export_name = "_ZN3hpl16iResourceManager13DestroyUnusedEi")]
unsafe extern "C" fn destroy_unused(this: *const u8, keep: i32) {
    unsafe {
        dump_state(this, c"unused".as_ptr());
        flow(this).destroy_unused(i64::from(keep));
    }
}

#[unsafe(export_name = "_ZN3hpl16iResourceManager19DestroyAllResourcesEv")]
unsafe extern "C" fn destroy_all(this: *const u8) {
    unsafe {
        dump_state(this, c"all".as_ptr());
        flow(this).destroy_all();
    }
}

#[unsafe(export_name = "_ZN3hpl16iResourceManager9FreeStateEv")]
unsafe extern "C" fn free(this: *const u8) {
    drop(unsafe { Box::from_raw(val_member::<*mut Manager>(this, MANAGER)) });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[unsafe(export_name = "_ZN3hpl9cPlatform18GetApplicationTimeEv")]
    unsafe extern "C" fn application_time_fake() -> u64 {
        0
    }

    #[unsafe(export_name = "_ZN3hpl18cEngineDiagnostics11AddLoadTimeERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEd")]
    unsafe extern "C" fn add_load_time_fake(_: *const CxxStr, _: f64) {}

    #[unsafe(export_name = "_ZTVN3hpl16cParticleManagerE")]
    static VTABLE_FAKE: [usize; 3] = [0; 3];

    #[test]
    fn particle_manager_takes_its_services_from_resources() {
        let mut resources = [0usize; 33];
        resources[7] = 56;
        resources[9] = 72;
        resources[10] = 80;
        let mut object = [u64::MAX; 19];
        let this = object.as_mut_ptr().cast::<u8>();
        unsafe {
            construct_particle(
                this,
                std::ptr::without_provenance_mut(5),
                resources.as_ptr().cast(),
            );
        }
        assert_eq!(
            object[0],
            (&raw const VTABLE_FAKE).wrapping_byte_add(16).addr() as u64
        );
        assert_eq!(
            &object[14..],
            &[80, 56, 72, 5, resources.as_ptr().addr() as u64]
        );
        assert_eq!(object[13] & 0xff, 0);
        let manager: &mut Manager = unsafe { ptr_member(this, MANAGER) };
        assert!(manager.is_empty());
        assert_eq!(
            object[12],
            std::ptr::from_mut(manager.map_mut()).addr() as u64
        );
        unsafe { free(this) };
    }
}
