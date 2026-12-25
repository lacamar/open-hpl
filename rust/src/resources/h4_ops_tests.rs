use super::h4_res::{RULE, Res};
use crate::hplmap::abi::{LogKind, engine_log_taken};
use crate::physics::cxx::{CxxStr, CxxView};
use crate::string::{utf8_to_wide, wide_to_utf8};
use std::cell::RefCell;
use std::ffi::{CStr, c_char, c_void};

type Ptr = *mut c_void;
type Calls = Vec<(&'static str, Vec<usize>)>;

thread_local! {
    static CALLS: RefCell<Calls> = const { RefCell::new(Vec::new()) };
    static TEXT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn record(name: &'static str, args: Vec<usize>) {
    CALLS.with_borrow_mut(|calls| calls.push((name, args)));
}

fn note(text: String) {
    TEXT.with_borrow_mut(|lines| lines.push(text));
}

fn text(units: &[u32]) -> String {
    String::from_utf8_lossy(&wide_to_utf8(units)).into_owned()
}

macro_rules! fakes {
    ($($sym:literal $name:ident($($arg:ident),*);)*) => {$(
        #[unsafe(export_name = $sym)]
        unsafe extern "C" fn $name(this: Ptr $(, $arg: Ptr)*) {
            unsafe { construct_or_free(stringify!($name), this) };
            record(stringify!($name), vec![this.addr() $(, $arg.addr())*]);
        }
    )*};
}

unsafe fn construct_or_free(name: &str, this: Ptr) {
    unsafe {
        if name.ends_with("_manager_new") {
            this.cast::<*const Ptr>().write(MANAGER_VTABLE.0.as_ptr());
        }
        if name.ends_with("_delete") {
            operator_delete(this);
        }
    }
}

unsafe extern "C" {
    #[link_name = "_ZdlPv"]
    fn operator_delete(obj: Ptr);
    #[link_name = "_ZN3hpl10cResources7H4SetupEv"]
    fn setup(this: *mut usize);
    #[link_name = "_ZN3hpl10cResources4InitEPNS_9cGraphicsEPNS_7cSystemEPNS_6cSoundEPNS_6cSceneEPNS_4cGuiEPNS_8cPhysicsE"]
    fn init(this: *mut usize, g: Ptr, s: Ptr, snd: Ptr, sc: Ptr, gui: Ptr, ph: Ptr);
    #[link_name = "_ZN3hpl10cResources6UpdateEf"]
    fn update(this: *mut usize, dt: f32);
    #[link_name = "_ZN3hpl10cResources7DestroyEv"]
    fn destroy(this: *mut usize);
    #[link_name = "_ZN3hpl10cResources12DumpManagersEPKc"]
    fn dump(this: *mut usize, when: *const c_char);
    #[link_name = "_ZN3hpl10cResources11GetLowLevelEv"]
    fn low_level(this: *mut usize) -> usize;
    #[link_name = "_ZN3hpl10cResources15LoadXmlDocumentERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"]
    fn load_xml(this: *mut usize, file: *const CxxStr) -> Ptr;
    #[link_name = "_ZN3hpl10cResources18DestroyXmlDocumentEPNS_12iXmlDocumentE"]
    fn destroy_xml(this: *mut usize, doc: Ptr);
    #[link_name = "_ZN3hpl10cResources16LoadBinaryBufferERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"]
    fn load_bin(this: *mut usize, file: *const CxxStr) -> Ptr;
    #[link_name = "_ZN3hpl10cResources19DestroyBinaryBufferEPNS_13cBinaryBufferE"]
    fn destroy_bin(this: *mut usize, buf: Ptr);
}

struct Vtable<const N: usize>([Ptr; N]);
unsafe impl<const N: usize> Sync for Vtable<N> {}

const UNUSED: Ptr = std::ptr::null_mut();

static MANAGER_VTABLE: Vtable<6> = Vtable([
    UNUSED,
    UNUSED,
    UNUSED,
    UNUSED,
    UNUSED,
    manager_update as Ptr,
]);
static LOW_LEVEL_VTABLE: Vtable<6> = Vtable([
    UNUSED,
    UNUSED,
    add_bitmap_loaders as Ptr,
    add_mesh_loaders as Ptr,
    add_video_loaders as Ptr,
    create_xml_document as Ptr,
]);
static DOC_VTABLE: Vtable<2> = Vtable([UNUSED, doc_delete as Ptr]);

unsafe extern "C" fn manager_update(this: Ptr, dt: f32) {
    record("update", vec![this.addr(), dt.to_bits() as usize]);
}

unsafe extern "C" fn add_bitmap_loaders(_: Ptr, handler: Ptr) {
    record("add_bitmap_loaders", vec![handler.addr()]);
}

unsafe extern "C" fn add_mesh_loaders(_: Ptr, handler: Ptr) {
    record("add_mesh_loaders", vec![handler.addr()]);
}

unsafe extern "C" fn add_video_loaders(_: Ptr, handler: Ptr) {
    record("add_video_loaders", vec![handler.addr()]);
}

#[repr(C)]
struct Node {
    next: *const Node,
    prev: *const Node,
    element: *const Element,
}

struct Element {
    path: Option<&'static CStr>,
    sub_dirs: Option<&'static CStr>,
}

#[repr(C)]
struct Doc {
    vtable: *const Ptr,
    fields: [usize; 6],
    children: Node,
    nodes: [Node; 4],
}

static ELEMENTS: [Element; 4] = [
    Element {
        path: Some(c"a"),
        sub_dirs: Some(c"True"),
    },
    Element {
        path: Some(c""),
        sub_dirs: Some(c"true"),
    },
    Element {
        path: None,
        sub_dirs: None,
    },
    Element {
        path: Some(c"b"),
        sub_dirs: None,
    },
];

unsafe extern "C" fn create_xml_document(_: Ptr, name: *const CxxStr) -> Ptr {
    assert!(unsafe { CxxStr::bytes(name) }.is_empty());
    let node = |i: usize| Node {
        next: std::ptr::null(),
        prev: std::ptr::null(),
        element: ELEMENTS.get(i).map_or(std::ptr::null(), std::ptr::from_ref),
    };
    let doc = Box::into_raw(Box::new(Doc {
        vtable: DOC_VTABLE.0.as_ptr(),
        fields: [0; 6],
        children: node(4),
        nodes: [node(0), node(1), node(2), node(3)],
    }));
    unsafe {
        let mut at = &raw mut (*doc).children;
        for i in 0..4 {
            let next = (&raw mut (*doc).nodes).cast::<Node>().add(i);
            (*at).next = next;
            at = next;
        }
        (*at).next = &raw const (*doc).children;
    }
    doc.cast()
}

unsafe extern "C" fn doc_delete(doc: Ptr) {
    note("doc delete".to_string());
    drop(unsafe { Box::from_raw(doc.cast::<Doc>()) });
}

#[unsafe(export_name = "_ZN3hpl12iXmlDocument14CreateFromFileERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEE")]
unsafe extern "C" fn create_from_file(_: Ptr, path: *const CxxStr) -> bool {
    let path = text(unsafe { CxxStr::wide(path) });
    let ok = !path.contains("bad");
    note(format!("parse {path}"));
    ok
}

#[unsafe(export_name = "_ZN3hpl8iXmlNode9ToElementEv")]
unsafe extern "C" fn to_element(node: *const u8) -> *const u8 {
    node
}

#[unsafe(export_name = "_ZN3hpl11cXmlElement12GetAttributeERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE")]
unsafe extern "C" fn get_attribute(el: *const Element, name: *const CxxStr) -> *const c_char {
    let value = unsafe {
        match CxxStr::bytes(name) {
            b"Path" => (*el).path,
            b"AddSubDirs" => (*el).sub_dirs,
            _ => None,
        }
    };
    value.map_or(std::ptr::null(), CStr::as_ptr)
}

#[unsafe(export_name = "_ZN3hpl13cFileSearcher11GetFilePathERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPi")]
unsafe extern "C" fn get_file_path(
    searcher: *const CxxView<u32>,
    name: *const CxxStr,
    count: *mut i32,
) -> *const CxxStr {
    assert!(count.is_null());
    let known = unsafe { CxxStr::bytes(name) } != b"missing";
    let bad = unsafe { CxxStr::bytes(name) } == b"bad";
    unsafe { (*searcher.add(usize::from(known) + usize::from(bad))).as_cxx() }
}

#[unsafe(export_name = "_ZN3hpl13cFileSearcher12AddDirectoryERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEERKNS2_IcS3_IcESaIcEEEb")]
unsafe extern "C" fn add_directory(_: Ptr, dir: *const CxxStr, mask: *const CxxStr, sub: bool) {
    let (dir, mask) = unsafe { (text(CxxStr::wide(dir)), CxxStr::bytes(mask)) };
    note(format!("dir {dir} {} {sub}", String::from_utf8_lossy(mask)));
}

#[unsafe(export_name = "_ZN3hpl13cFileSearcher16ClearDirectoriesEv")]
unsafe extern "C" fn clear_directories(_: Ptr) {
    note("clear".to_string());
}

#[unsafe(export_name = "_ZN3hpl13cBinaryBufferC1ERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEE")]
unsafe extern "C" fn binary_buffer_new(buffer: *mut bool, file: *const CxxStr) {
    let file = text(unsafe { CxxStr::wide(file) });
    unsafe { buffer.write(!file.contains("bad")) };
    note(format!("buffer {file}"));
}

#[unsafe(export_name = "_ZN3hpl13cBinaryBuffer4LoadEv")]
unsafe extern "C" fn binary_buffer_load(buffer: *const bool) -> bool {
    unsafe { *buffer }
}

#[unsafe(export_name = "_ZN3hpl13cBinaryBufferD1Ev")]
unsafe extern "C" fn binary_buffer_destruct(_: Ptr) {
    note("buffer destruct".to_string());
}

#[unsafe(export_name = "_ZN3hpl7cSystem11GetLowLevelEv")]
unsafe extern "C" fn system_low_level(system: usize) -> usize {
    system + 1000
}

#[unsafe(export_name = "_ZN3hpl16iResourceManager9DumpStateEPKc")]
unsafe extern "C" fn dump_state(manager: Ptr, when: *const c_char) {
    record("dump", vec![manager.addr()]);
    note(
        unsafe { CStr::from_ptr(when) }
            .to_string_lossy()
            .into_owned(),
    );
}

fakes! {
    "_ZN3hpl13cFileSearcherD1Ev" file_searcher_destruct();
    "_ZN3hpl13cLanguageFileD1Ev" language_file_destruct();
    "_ZN3hpl22iResourceLoaderHandler9AddLoaderEPNS_15iResourceLoaderE" add_loader(a);
    "_ZN3hpl18cWorldLoaderHplMapC1Ev" hpl_map_loader_new();
    "_ZN3hpl15cWorldLoaderHpmC1Ev" hpm_loader_new();
    "_ZN3hpl18cMeshLoaderHandlerC1EPNS_10cResourcesEPNS_6cSceneE" mesh_loader_handler_new(a, b);
    "_ZN3hpl18cMeshLoaderHandlerD0Ev" mesh_loader_handler_delete();
    "_ZN3hpl20cBitmapLoaderHandlerC1EPNS_10cResourcesEPNS_9cGraphicsE" bitmap_loader_handler_new(a, b);
    "_ZN3hpl20cBitmapLoaderHandlerD0Ev" bitmap_loader_handler_delete();
    "_ZN3hpl19cWorldLoaderHandlerC1EPNS_10cResourcesEPNS_9cGraphicsEPNS_6cSceneEPNS_8cPhysicsE" world_loader_handler_new(a, b, c, d);
    "_ZN3hpl19cWorldLoaderHandlerD0Ev" world_loader_handler_delete();
    "_ZN3hpl19cVideoLoaderHandlerC1EPNS_10cResourcesEPNS_9cGraphicsE" video_loader_handler_new(a, b);
    "_ZN3hpl19cVideoLoaderHandlerD0Ev" video_loader_handler_delete();
    "_ZN3hpl13cImageManagerC1EPNS_10cResourcesEPNS_17iLowLevelGraphicsEPNS_15iLowLevelSystemE" image_manager_new(a, b, c);
    "_ZN3hpl13cImageManagerD0Ev" image_manager_delete();
    "_ZN3hpl17cGpuShaderManagerC1EPNS_13cFileSearcherEPNS_17iLowLevelGraphicsEPNS_18iLowLevelResourcesEPNS_15iLowLevelSystemE" gpu_shader_manager_new(a, b, c, d);
    "_ZN3hpl17cGpuShaderManagerD0Ev" gpu_shader_manager_delete();
    "_ZN3hpl16cParticleManagerC1EPNS_9cGraphicsEPNS_10cResourcesE" particle_manager_new(a, b);
    "_ZN3hpl16cParticleManagerD0Ev" particle_manager_delete();
    "_ZN3hpl13cSoundManagerC1EPNS_6cSoundEPNS_10cResourcesE" sound_manager_new(a, b);
    "_ZN3hpl13cSoundManagerD0Ev" sound_manager_delete();
    "_ZN3hpl12cFontManagerC1EPNS_9cGraphicsEPNS_4cGuiEPNS_10cResourcesE" font_manager_new(a, b, c);
    "_ZN3hpl12cFontManagerD0Ev" font_manager_delete();
    "_ZN3hpl14cScriptManagerC1EPNS_7cSystemEPNS_10cResourcesE" script_manager_new(a, b);
    "_ZN3hpl14cScriptManagerD0Ev" script_manager_delete();
    "_ZN3hpl15cTextureManagerC1EPNS_9cGraphicsEPNS_10cResourcesE" texture_manager_new(a, b);
    "_ZN3hpl15cTextureManagerD0Ev" texture_manager_delete();
    "_ZN3hpl16cMaterialManagerC1EPNS_9cGraphicsEPNS_10cResourcesE" material_manager_new(a, b);
    "_ZN3hpl16cMaterialManagerD0Ev" material_manager_delete();
    "_ZN3hpl19cSoundEntityManagerC1EPNS_6cSoundEPNS_10cResourcesE" sound_entity_manager_new(a, b);
    "_ZN3hpl19cSoundEntityManagerD0Ev" sound_entity_manager_delete();
    "_ZN3hpl17cAnimationManagerC1EPNS_9cGraphicsEPNS_10cResourcesE" animation_manager_new(a, b);
    "_ZN3hpl17cAnimationManagerD0Ev" animation_manager_delete();
    "_ZN3hpl13cVideoManagerC1EPNS_9cGraphicsEPNS_10cResourcesE" video_manager_new(a, b);
    "_ZN3hpl13cVideoManagerD0Ev" video_manager_delete();
    "_ZN3hpl15cEntFileManagerC1EPNS_10cResourcesE" ent_file_manager_new(a);
    "_ZN3hpl15cEntFileManagerD0Ev" ent_file_manager_delete();
    "_ZN3hpl12cMeshManagerC1EPNS_9cGraphicsEPNS_10cResourcesE" mesh_manager_new(a, b);
    "_ZN3hpl12cMeshManagerD0Ev" mesh_manager_delete();
}

const RES: usize = 5;
const LOW_LEVEL: usize = 7;
const FILE_SEARCHER: usize = 10;
const LANGUAGE_FILE: usize = 23;

fn fake_resources(low: &*const Ptr, searcher: usize) -> Box<[usize; 33]> {
    CALLS.take();
    TEXT.take();
    engine_log_taken();
    let mut obj = Box::new([0usize; 33]);
    obj[LOW_LEVEL] = std::ptr::from_ref(low).expose_provenance();
    obj[8] = 88;
    obj[FILE_SEARCHER] = searcher;
    unsafe { setup(obj.as_mut_ptr()) };
    assert_ne!(obj[RES], 0);
    obj
}

fn names(calls: &Calls) -> Vec<&'static str> {
    calls.iter().map(|(name, _)| *name).collect()
}

fn heap(bytes: usize) -> usize {
    Box::into_raw(vec![0u64; bytes / 8].into_boxed_slice())
        .cast::<u64>()
        .expose_provenance()
}

#[test]
fn init_constructs_members_with_the_cpp_arguments_and_destroy_deletes_them() {
    let low = LOW_LEVEL_VTABLE.0.as_ptr();
    let searcher = heap(8);
    let mut obj = fake_resources(&low, searcher);
    let this = obj.as_mut_ptr();
    let res = this.addr();
    let (graphics, system, sound, scene, gui, physics) = (1, 2, 3, 4, 5, 6);
    let arg = std::ptr::without_provenance_mut;
    unsafe {
        init(
            this,
            arg(graphics),
            arg(system),
            arg(sound),
            arg(scene),
            arg(gui),
            arg(physics),
        );
    }
    let low_ptr = unsafe { low_level(this) };
    assert_eq!(low_ptr, std::ptr::from_ref(&low).addr());
    let obj_after: Vec<usize> = (0..33).map(|i| unsafe { *this.add(i) }).collect();
    let member = |off: usize| obj_after[off / 8];
    assert_eq!(member(72), 1002);
    let calls = CALLS.take();
    let world = member(216);
    let (hpl_map, hpm) = (calls[20].1[0], calls[22].1[0]);
    let expected: Calls = vec![
        ("mesh_loader_handler_new", vec![member(200), res, scene]),
        (
            "bitmap_loader_handler_new",
            vec![member(208), res, graphics],
        ),
        (
            "world_loader_handler_new",
            vec![world, res, graphics, scene, physics],
        ),
        ("video_loader_handler_new", vec![member(224), res, graphics]),
        ("image_manager_new", vec![member(88), res, 88, 1002]),
        (
            "gpu_shader_manager_new",
            vec![member(96), searcher, 88, low_ptr, 1002],
        ),
        ("particle_manager_new", vec![member(104), graphics, res]),
        ("sound_manager_new", vec![member(112), sound, res]),
        ("font_manager_new", vec![member(120), graphics, gui, res]),
        ("script_manager_new", vec![member(128), system, res]),
        ("texture_manager_new", vec![member(136), graphics, res]),
        ("material_manager_new", vec![member(144), graphics, res]),
        ("mesh_manager_new", vec![member(192), graphics, res]),
        ("sound_entity_manager_new", vec![member(152), sound, res]),
        ("animation_manager_new", vec![member(160), graphics, res]),
        ("video_manager_new", vec![member(168), graphics, res]),
        ("ent_file_manager_new", vec![member(176), res]),
        ("add_bitmap_loaders", vec![member(208)]),
        ("add_mesh_loaders", vec![member(200)]),
        ("add_video_loaders", vec![member(224)]),
        ("hpl_map_loader_new", vec![hpl_map]),
        ("add_loader", vec![world, hpl_map]),
        ("hpm_loader_new", vec![hpm]),
        ("add_loader", vec![world, hpm]),
    ];
    assert_eq!(calls, expected);

    unsafe { update(this, 0.25) };
    let updates = CALLS.take();
    assert_eq!(updates.len(), 13);
    let dt = 0.25f32.to_bits() as usize;
    assert_eq!(updates[0], ("update", vec![member(88), dt]));
    assert_eq!(updates[12], ("update", vec![member(176), dt]));

    unsafe { dump(this, c"now".as_ptr()) };
    assert_eq!(CALLS.take()[0], ("dump", vec![member(136)]));
    assert_eq!(TEXT.take(), ["now"; 13]);

    engine_log_taken();
    let language = heap(8);
    unsafe {
        this.add(LANGUAGE_FILE).write(language);
        destroy(this);
    }
    let calls = CALLS.take();
    assert_eq!(
        names(&calls)[13..],
        [
            "font_manager_delete",
            "script_manager_delete",
            "particle_manager_delete",
            "sound_manager_delete",
            "mesh_manager_delete",
            "material_manager_delete",
            "gpu_shader_manager_delete",
            "image_manager_delete",
            "texture_manager_delete",
            "sound_entity_manager_delete",
            "animation_manager_delete",
            "video_manager_delete",
            "ent_file_manager_delete",
            "file_searcher_destruct",
            "mesh_loader_handler_delete",
            "bitmap_loader_handler_delete",
            "world_loader_handler_delete",
            "video_loader_handler_delete",
            "language_file_destruct",
        ]
    );
    assert_eq!(calls[13].1, [member(120)]);
    assert_eq!(calls[26].1, [searcher]);
    assert_eq!(calls[31].1, [language]);
    let log = engine_log_taken();
    assert_eq!(
        log[0],
        (LogKind::Log, b"Exiting Resources Module\n".to_vec())
    );
    assert_eq!(log[1], (LogKind::Log, RULE.to_vec()));
}

#[test]
fn destroy_without_init_skips_null_members() {
    let low = LOW_LEVEL_VTABLE.0.as_ptr();
    let mut obj = fake_resources(&low, 0);
    unsafe { destroy(obj.as_mut_ptr()) };
    assert!(CALLS.take().is_empty());
}

#[test]
fn documents_buffers_and_dir_files_go_through_the_cpp_objects() {
    let low = LOW_LEVEL_VTABLE.0.as_ptr();
    let paths = ["", "/g/ok", "/g/bad"].map(|p| CxxView::new(&utf8_to_wide(p.as_bytes())));
    let mut obj = fake_resources(&low, paths.as_ptr().expose_provenance());
    let this = obj.as_mut_ptr();
    let (ok, bad, missing) = (
        CxxView::new(b"ok"),
        CxxView::new(b"bad"),
        CxxView::new(b"missing"),
    );
    unsafe {
        let doc = load_xml(this, ok.as_cxx());
        assert!(!doc.is_null());
        assert_eq!(TEXT.take(), ["parse /g/ok"]);
        assert!(load_xml(this, bad.as_cxx()).is_null());
        assert_eq!(TEXT.take(), ["parse /g/bad", "doc delete"]);
        assert!(load_xml(this, missing.as_cxx()).is_null());
        destroy_xml(this, doc);
        assert_eq!(TEXT.take(), ["doc delete"]);

        let buffer = load_bin(this, ok.as_cxx());
        assert!(!buffer.is_null());
        assert_eq!(TEXT.take(), ["buffer /g/ok"]);
        assert!(load_bin(this, bad.as_cxx()).is_null());
        assert_eq!(TEXT.take(), ["buffer /g/bad", "buffer destruct"]);
        assert!(load_bin(this, missing.as_cxx()).is_null());
        destroy_bin(this, buffer);
        assert_eq!(TEXT.take(), ["buffer destruct"]);

        let errors = engine_log_taken();
        assert!(errors.iter().all(|(kind, _)| *kind == LogKind::Error));
        assert_eq!(errors.len(), 4);
        assert_eq!(errors[0].1, b"Could not parse/load XML from /g/bad\n");

        let res = &*std::ptr::with_exposed_provenance::<Res>(*this.add(RES));
        assert!(res.load_resource_dirs_file(b"/g/dirs.cfg", &[]));
        assert_eq!(
            TEXT.take(),
            [
                "parse /g/dirs.cfg",
                "dir a *.* true",
                "dir b *.* false",
                "doc delete"
            ]
        );
        assert!(!res.load_resource_dirs_file(b"/g/bad.cfg", &[]));
        assert_eq!(TEXT.take(), ["parse /g/bad.cfg", "doc delete"]);
        res.clear_dirs();
        assert_eq!(TEXT.take(), ["clear"]);

        load_xml(this, ok.as_cxx());
        load_bin(this, ok.as_cxx());
        TEXT.take();
        this.add(FILE_SEARCHER).write(0);
        destroy(this);
    }
    assert_eq!(TEXT.take(), ["doc delete", "buffer destruct"]);
}
