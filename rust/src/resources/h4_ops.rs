use super::h3_ops::{ERROR, Str, WARNING, WStr};
use super::h4_ffi::{FILE_SEARCHER, INIT, LOW_LEVEL_RESOURCES, slot};
use super::h4_res::{EachDir, ResOps, w};
use super::vars::{attribute, for_each_child};
use crate::backend::sdl::fs;
use crate::hplmap::abi::{LogKind, engine_log};
use crate::physics::cxx::{CxxStr, CxxView, val_member};
use crate::string;
use crate::string_ffi::units;
use std::ffi::{c_char, c_void};

type Ptr = *mut c_void;

const LOW_LEVEL_GRAPHICS: usize = 64;
const LOW_LEVEL_SYSTEM: usize = 72;
const LANGUAGE_FILE: usize = 184;
const MESH_HANDLER: usize = 200;
const BITMAP_HANDLER: usize = 208;
const WORLD_HANDLER: usize = 216;
const VIDEO_HANDLER: usize = 224;

const BINARY_BUFFER_SIZE: usize = 40;
const HPL_MAP_LOADER_SIZE: usize = 304;
const HPM_LOADER_SIZE: usize = 48;

const DELETING_DESTRUCTOR: usize = 1;
const ADD_BITMAP_LOADERS: usize = 2;
const ADD_MESH_LOADERS: usize = 3;
const ADD_VIDEO_LOADERS: usize = 4;
const CREATE_XML_DOCUMENT: usize = 5;
const MANAGER_UPDATE: usize = 5;

#[cfg_attr(test, link(name = "stdc++"))]
unsafe extern "C" {
    #[link_name = "_Znwm"]
    fn operator_new(size: usize) -> Ptr;
    #[link_name = "_ZdlPv"]
    fn operator_delete(obj: Ptr);
}

unsafe extern "C" {
    #[link_name = "_ZN3hpl13cFileSearcherD1Ev"]
    fn file_searcher_destruct(searcher: Ptr);
    #[link_name = "_ZN3hpl13cFileSearcher11GetFilePathERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPi"]
    fn get_file_path(searcher: Ptr, name: *const CxxStr, equal_count: *mut i32) -> *const CxxStr;
    #[link_name = "_ZN3hpl13cFileSearcher12AddDirectoryERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEERKNS2_IcS3_IcESaIcEEEb"]
    fn add_directory(searcher: Ptr, dir: *const CxxStr, mask: *const CxxStr, sub_dirs: bool);
    #[link_name = "_ZN3hpl13cFileSearcher16ClearDirectoriesEv"]
    fn clear_directories(searcher: Ptr);
    #[link_name = "_ZN3hpl13cLanguageFileD1Ev"]
    fn language_file_destruct(language: Ptr);
    #[link_name = "_ZN3hpl13cBinaryBufferC1ERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEE"]
    fn binary_buffer_construct(buffer: Ptr, file: *const CxxStr);
    #[link_name = "_ZN3hpl13cBinaryBufferD1Ev"]
    fn binary_buffer_destruct(buffer: Ptr);
    #[link_name = "_ZN3hpl13cBinaryBuffer4LoadEv"]
    fn binary_buffer_load(buffer: Ptr) -> bool;
    #[link_name = "_ZN3hpl12iXmlDocument14CreateFromFileERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEE"]
    fn xml_create_from_file(doc: Ptr, path: *const CxxStr) -> bool;
    #[link_name = "_ZN3hpl7cSystem11GetLowLevelEv"]
    fn system_low_level(system: Ptr) -> Ptr;
    #[link_name = "_ZN3hpl16iResourceManager9DumpStateEPKc"]
    fn manager_dump_state(manager: Ptr, when: *const c_char);
    #[link_name = "_ZN3hpl22iResourceLoaderHandler9AddLoaderEPNS_15iResourceLoaderE"]
    fn handler_add_loader(handler: Ptr, loader: Ptr);
    #[link_name = "_ZN3hpl18cWorldLoaderHplMapC1Ev"]
    fn hpl_map_loader_construct(loader: Ptr);
    #[link_name = "_ZN3hpl15cWorldLoaderHpmC1Ev"]
    fn hpm_loader_construct(loader: Ptr);
}

unsafe fn member(this: Ptr, off: usize) -> Ptr {
    unsafe { val_member(this.cast(), off) }
}

macro_rules! sources {
    ($($name:ident => $off:expr;)*) => {$(
        unsafe fn $name(this: Ptr) -> Ptr {
            unsafe { member(this, $off) }
        }
    )*};
}

unsafe fn resources(this: Ptr) -> Ptr {
    this
}

sources! {
    low_level_resources => LOW_LEVEL_RESOURCES;
    low_level_graphics => LOW_LEVEL_GRAPHICS;
    low_level_system => LOW_LEVEL_SYSTEM;
    file_searcher => FILE_SEARCHER;
}

macro_rules! init_args {
    ($($name:ident => $index:literal;)*) => {$(
        unsafe fn $name(this: Ptr) -> Ptr {
            unsafe { member(this, INIT).cast::<Ptr>().add($index).read() }
        }
    )*};
}

init_args! {
    graphics => 0;
    system => 1;
    sound => 2;
    scene => 3;
    gui => 4;
    physics => 5;
}

unsafe fn virtual_fn<F: Copy>(obj: Ptr, index: usize) -> F {
    const { assert!(size_of::<F>() == size_of::<usize>()) };
    unsafe { obj.cast::<*const F>().read().add(index).read() }
}

unsafe fn delete_virtual(obj: Ptr) {
    if !obj.is_null() {
        unsafe { virtual_fn::<unsafe extern "C" fn(Ptr)>(obj, DELETING_DESTRUCTOR)(obj) };
    }
}

unsafe fn delete(obj: Ptr, destruct: unsafe extern "C" fn(Ptr)) {
    if !obj.is_null() {
        unsafe {
            destruct(obj);
            operator_delete(obj);
        }
    }
}

macro_rules! members {
    ($($what:ident at $off:tt size $size:literal: $ctor:literal($($arg:ident),*), $deleting:literal;)*) => {
        unsafe fn create_member(this: Ptr, what: i32) -> Ptr {
            match what {
                $(w::$what => {
                    unsafe extern "C" {
                        #[link_name = $ctor]
                        fn construct(obj: Ptr $(, $arg: Ptr)*);
                    }
                    unsafe {
                        let obj = operator_new($size);
                        construct(obj $(, $arg(this))*);
                        slot(this.cast(), $off).write(obj);
                        obj
                    }
                })*
                _ => std::ptr::null_mut(),
            }
        }

        unsafe fn delete_member(this: Ptr, what: i32) {
            match what {
                $(w::$what => {
                    unsafe extern "C" {
                        #[link_name = $deleting]
                        fn deleting_destructor(obj: Ptr);
                    }
                    unsafe {
                        let obj = member(this, $off);
                        if !obj.is_null() {
                            deleting_destructor(obj);
                        }
                    }
                })*
                _ => {}
            }
        }
    };
}

members! {
    MESH_HANDLER at MESH_HANDLER size 80: "_ZN3hpl18cMeshLoaderHandlerC1EPNS_10cResourcesEPNS_6cSceneE"(resources, scene), "_ZN3hpl18cMeshLoaderHandlerD0Ev";
    BITMAP_HANDLER at BITMAP_HANDLER size 80: "_ZN3hpl20cBitmapLoaderHandlerC1EPNS_10cResourcesEPNS_9cGraphicsE"(resources, graphics), "_ZN3hpl20cBitmapLoaderHandlerD0Ev";
    WORLD_HANDLER at WORLD_HANDLER size 96: "_ZN3hpl19cWorldLoaderHandlerC1EPNS_10cResourcesEPNS_9cGraphicsEPNS_6cSceneEPNS_8cPhysicsE"(resources, graphics, scene, physics), "_ZN3hpl19cWorldLoaderHandlerD0Ev";
    VIDEO_HANDLER at VIDEO_HANDLER size 80: "_ZN3hpl19cVideoLoaderHandlerC1EPNS_10cResourcesEPNS_9cGraphicsE"(resources, graphics), "_ZN3hpl19cVideoLoaderHandlerD0Ev";
    IMAGE at 88 size 288: "_ZN3hpl13cImageManagerC1EPNS_10cResourcesEPNS_17iLowLevelGraphicsEPNS_15iLowLevelSystemE"(resources, low_level_graphics, low_level_system), "_ZN3hpl13cImageManagerD0Ev";
    GPU_SHADER at 96 size 248: "_ZN3hpl17cGpuShaderManagerC1EPNS_13cFileSearcherEPNS_17iLowLevelGraphicsEPNS_18iLowLevelResourcesEPNS_15iLowLevelSystemE"(file_searcher, low_level_graphics, low_level_resources, low_level_system), "_ZN3hpl17cGpuShaderManagerD0Ev";
    PARTICLE at 104 size 152: "_ZN3hpl16cParticleManagerC1EPNS_9cGraphicsEPNS_10cResourcesE"(graphics, resources), "_ZN3hpl16cParticleManagerD0Ev";
    SOUND at 112 size 176: "_ZN3hpl13cSoundManagerC1EPNS_6cSoundEPNS_10cResourcesE"(sound, resources), "_ZN3hpl13cSoundManagerD0Ev";
    FONT at 120 size 160: "_ZN3hpl12cFontManagerC1EPNS_9cGraphicsEPNS_4cGuiEPNS_10cResourcesE"(graphics, gui, resources), "_ZN3hpl12cFontManagerD0Ev";
    SCRIPT at 128 size 152: "_ZN3hpl14cScriptManagerC1EPNS_7cSystemEPNS_10cResourcesE"(system, resources), "_ZN3hpl14cScriptManagerD0Ev";
    TEXTURE at 136 size 216: "_ZN3hpl15cTextureManagerC1EPNS_9cGraphicsEPNS_10cResourcesE"(graphics, resources), "_ZN3hpl15cTextureManagerD0Ev";
    MATERIAL at 144 size 208: "_ZN3hpl16cMaterialManagerC1EPNS_9cGraphicsEPNS_10cResourcesE"(graphics, resources), "_ZN3hpl16cMaterialManagerD0Ev";
    SOUND_ENTITY at 152 size 168: "_ZN3hpl19cSoundEntityManagerC1EPNS_6cSoundEPNS_10cResourcesE"(sound, resources), "_ZN3hpl19cSoundEntityManagerD0Ev";
    ANIMATION at 160 size 152: "_ZN3hpl17cAnimationManagerC1EPNS_9cGraphicsEPNS_10cResourcesE"(graphics, resources), "_ZN3hpl17cAnimationManagerD0Ev";
    VIDEO at 168 size 152: "_ZN3hpl13cVideoManagerC1EPNS_9cGraphicsEPNS_10cResourcesE"(graphics, resources), "_ZN3hpl13cVideoManagerD0Ev";
    ENT_FILE at 176 size 144: "_ZN3hpl15cEntFileManagerC1EPNS_10cResourcesE"(resources), "_ZN3hpl15cEntFileManagerD0Ev";
    MESH at 192 size 192: "_ZN3hpl12cMeshManagerC1EPNS_9cGraphicsEPNS_10cResourcesE"(graphics, resources), "_ZN3hpl12cMeshManagerD0Ev";
}

unsafe fn load_xml(this: Ptr, path: &[u32]) -> Ptr {
    unsafe {
        let low = low_level_resources(this);
        let create: unsafe extern "C" fn(Ptr, *const CxxStr) -> Ptr =
            virtual_fn(low, CREATE_XML_DOCUMENT);
        let doc = create(low, CxxView::new(b"").as_cxx());
        if xml_create_from_file(doc, CxxView::new(path).as_cxx()) {
            return doc;
        }
        delete_virtual(doc);
    }
    std::ptr::null_mut()
}

unsafe fn load_binary(path: &[u32]) -> Ptr {
    unsafe {
        let buffer = operator_new(BINARY_BUFFER_SIZE);
        binary_buffer_construct(buffer, CxxView::new(path).as_cxx());
        if binary_buffer_load(buffer) {
            return buffer;
        }
        delete(buffer, binary_buffer_destruct);
    }
    std::ptr::null_mut()
}

unsafe fn add_loaders(this: Ptr) {
    unsafe {
        let low = low_level_resources(this);
        for (index, handler) in [
            (ADD_BITMAP_LOADERS, BITMAP_HANDLER),
            (ADD_MESH_LOADERS, MESH_HANDLER),
            (ADD_VIDEO_LOADERS, VIDEO_HANDLER),
        ] {
            let add: unsafe extern "C" fn(Ptr, Ptr) = virtual_fn(low, index);
            add(low, member(this, handler));
        }
        let world = member(this, WORLD_HANDLER);
        let hpl_map = operator_new(HPL_MAP_LOADER_SIZE);
        hpl_map_loader_construct(hpl_map);
        handler_add_loader(world, hpl_map);
        let hpm = operator_new(HPM_LOADER_SIZE);
        hpm_loader_construct(hpm);
        handler_add_loader(world, hpm);
    }
}

unsafe extern "C" fn log(_: Ptr, level: i32, msg: *const u8, n: usize) {
    let kind = match level {
        ERROR => LogKind::Error,
        WARNING => LogKind::Warning,
        _ => LogKind::Log,
    };
    engine_log(kind, unsafe { units(msg, n) });
}

unsafe extern "C" fn create(this: Ptr, what: i32, arg: WStr) -> Ptr {
    unsafe {
        match what {
            w::XML_DOC => load_xml(this, units(arg.p, arg.n)),
            w::BIN_BUFFER => load_binary(units(arg.p, arg.n)),
            _ => create_member(this, what),
        }
    }
}

unsafe extern "C" fn destroy(this: Ptr, what: i32, obj: Ptr) {
    unsafe {
        match what {
            w::FILE_SEARCHER => delete(file_searcher(this), file_searcher_destruct),
            w::LANGUAGE => delete(member(this, LANGUAGE_FILE), language_file_destruct),
            w::BIN_BUFFER => delete(obj, binary_buffer_destruct),
            w::XML_DOC | w::ENTITY_LOADER | w::AREA_LOADER => delete_virtual(obj),
            _ => delete_member(this, what),
        }
    }
}

unsafe extern "C" fn call(this: Ptr, what: i32, obj: Ptr, arg: i64) -> i64 {
    unsafe {
        match what {
            w::LOW_LEVEL_SYSTEM => {
                slot(this.cast(), LOW_LEVEL_SYSTEM).write(system_low_level(system(this)));
            }
            w::LOADERS_ADD => add_loaders(this),
            w::UPDATE_MANAGER => {
                let update: unsafe extern "C" fn(Ptr, f32) = virtual_fn(obj, MANAGER_UPDATE);
                update(obj, f32::from_bits(arg as u32));
            }
            w::HAS_LANGUAGE => return i64::from(!member(this, LANGUAGE_FILE).is_null()),
            w::DUMP_MANAGER => {
                manager_dump_state(obj, std::ptr::with_exposed_provenance(arg as usize));
            }
            _ => {}
        }
    }
    0
}

unsafe extern "C" fn file_path(
    this: Ptr,
    name: *const u8,
    n: usize,
    _: *mut i32,
    len: *mut usize,
) -> *const u32 {
    unsafe {
        let name = CxxView::new(units(name, n));
        let path = get_file_path(file_searcher(this), name.as_cxx(), std::ptr::null_mut());
        let path = CxxStr::wide(path);
        *len = path.len();
        path.as_ptr()
    }
}

unsafe extern "C" fn add_dir(this: Ptr, dir: WStr, mask: Str, sub_dirs: bool) {
    unsafe {
        let dir = CxxView::new(units(dir.p, dir.n));
        let mask = CxxView::new(units(mask.p, mask.n));
        add_directory(file_searcher(this), dir.as_cxx(), mask.as_cxx(), sub_dirs);
    }
}

unsafe extern "C" fn clear_dirs(this: Ptr) {
    unsafe { clear_directories(file_searcher(this)) };
}

unsafe extern "C" fn read_dirs(this: Ptr, file: Str, each: EachDir, ctx: Ptr) -> bool {
    unsafe {
        let doc = load_xml(this, &fs::to_wide(units(file.p, file.n)));
        if doc.is_null() {
            return false;
        }
        let path_key = CxxView::new(b"Path");
        let sub_dirs_key = CxxView::new(b"AddSubDirs");
        for_each_child(doc.cast(), |el| {
            let path = attribute(el, path_key.as_cxx());
            if !path.is_empty() {
                let sub_dirs = string::to_bool(attribute(el, sub_dirs_key.as_cxx()));
                each(ctx, Str::of(path), sub_dirs);
            }
        });
        delete_virtual(doc);
    }
    true
}

pub(super) fn ops(resources: *mut u8) -> ResOps {
    ResOps {
        ctx: resources.cast(),
        log,
        create,
        destroy,
        call,
        file_path,
        add_dir,
        clear_dirs,
        read_dirs,
    }
}
