//! C ABI of `HPL2/core/include/resources/HplMapBuilder.h`: mirrors of its structs, the builder and
//! element-tree adapters over its callback tables, and the exported entry points.

use super::cache::{ELEMENT_KINDS, FORMAT_BYTE, compression_of, read_cache, write_cache};
use super::document::{Document, load_document};
use super::parse::parse_map;
use super::statics::{BoxTreeParams, STATIC_BOX_TREE, visit_leaves};
use super::{
    BillboardLink, BodyOut, Builder, CacheArray, CacheBody, CacheMesh, CacheShape, CacheSource,
    CacheSummary, Decal, Entity, Fog, LightBillboard, MeshOut, NodeKind, Options, Parsed, Phase,
    Plane, ShapeBody, StaticObject, Xml,
};
use crate::backend::gl_res::vb::{VBS, Vb};
use crate::binary_buffer::BinaryBuffer;
use crate::ffi::slice;
use crate::scene::boxtree_dyn::Handle;
use crate::scene::boxtree_dyn_ffi::{FfiHost, HostVt};
use crate::scene::wd::{World, ohpl_wd_set_skybox, ohpl_wd_set_skybox_color};
use crate::types::{Color, Matrixf, Vector2f, Vector3f};
use std::ffi::{CStr, CString, c_char, c_int, c_void};

type Node = *const c_void;
type NodeSink = extern "C" fn(*mut c_void, Node);
type LinkSink = unsafe extern "C" fn(*mut c_void, i32, *const u8, usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Str {
    p: *const u8,
    n: usize,
}

impl Str {
    pub(super) fn new(s: &[u8]) -> Self {
        Self {
            p: s.as_ptr(),
            n: s.len(),
        }
    }

    /// # Safety
    /// `p` is valid for `n` bytes (or `n` is 0) for the returned lifetime.
    pub(super) unsafe fn bytes<'a>(self) -> &'a [u8] {
        // SAFETY: caller contract.
        unsafe { slice(self.p, self.n) }
    }
}

#[repr(C)]
pub struct XmlView {
    ctx: *mut c_void,
    first_child: extern "C" fn(*mut c_void, Node, Str) -> Node,
    children: extern "C" fn(*mut c_void, Node, NodeSink, *mut c_void),
    attr: extern "C" fn(*mut c_void, Node, Str) -> *const c_char,
    value: extern "C" fn(*mut c_void, Node) -> *const c_char,
}

#[repr(C)]
pub struct MapOptions {
    flags: u32,
    log_cache: bool,
    file: Str,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawShape {
    kind: c_int,
    size: Vector3f,
    offset: Matrixf,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawArray {
    kind: c_int,
    format: c_int,
    prog_var: c_int,
    elem_num: c_int,
    compression: c_int,
    data: *const c_void,
    count: usize,
}

#[repr(C)]
pub struct MapBuilder {
    ctx: *mut c_void,
    log: Option<extern "C" fn(*mut c_void, Str)>,
    warning: Option<extern "C" fn(*mut c_void, Str)>,
    error: Option<extern "C" fn(*mut c_void, Str)>,
    phase: Option<extern "C" fn(*mut c_void, c_int, bool)>,
    set_fog: Option<extern "C" fn(*mut c_void, bool, Color, f32, f32, f32, bool)>,
    set_skybox: Option<extern "C" fn(*mut c_void, bool, Color, Str)>,
    world: *mut World,
    cube_map: Option<extern "C" fn(*mut c_void, Str) -> *mut c_void>,
    static_begin: Option<extern "C" fn(*mut c_void, *const BoxTreeParams)>,
    static_object:
        extern "C" fn(*mut c_void, Str, Str, Vector3f, Vector3f, Vector3f, bool, bool, c_int),
    static_plane: extern "C" fn(
        *mut c_void,
        Str,
        Str,
        bool,
        bool,
        c_int,
        Vector3f,
        Vector3f,
        Vector3f,
        Vector3f,
        Vector3f,
        *const Vector2f,
    ),
    static_decal: extern "C" fn(*mut c_void, Str, Color, c_int, Str, Node),
    static_loading_done: extern "C" fn(*mut c_void),
    static_combo: extern "C" fn(*mut c_void, c_int, *const c_int, usize),
    static_compile: Option<extern "C" fn(*mut c_void) -> Handle>,
    container_host: *const HostVt,
    static_leaf: Option<extern "C" fn(*mut c_void, Handle)>,
    static_end: Option<extern "C" fn(*mut c_void, *mut i32)>,
    set_fastload_material: extern "C" fn(*mut c_void, bool),
    entity: extern "C" fn(
        *mut c_void,
        Str,
        c_int,
        bool,
        Vector3f,
        Vector3f,
        Vector3f,
        Str,
        Node,
        *const Matrixf,
        bool,
    ),
    area_loader: extern "C" fn(*mut c_void, Str) -> c_int,
    area: extern "C" fn(
        *mut c_void,
        Str,
        c_int,
        bool,
        Vector3f,
        Vector3f,
        Vector3f,
        Str,
        Node,
        *const Matrixf,
    ),
    attach_billboard: extern "C" fn(*mut c_void, Str, c_int) -> c_int,
    fog_area: extern "C" fn(*mut c_void, Node),
    particle_system: extern "C" fn(*mut c_void, Node),
    sound: extern "C" fn(*mut c_void, Node),
    billboard: extern "C" fn(*mut c_void, Node, LinkSink, *mut c_void),
    light: extern "C" fn(*mut c_void, Node),
    cache_header: extern "C" fn(*mut c_void, c_int, c_int, c_int),
    cache_mesh_body: extern "C" fn(*mut c_void, Str, Str, bool, bool),
    cache_shape_body:
        extern "C" fn(*mut c_void, Str, *const Matrixf, bool, bool, *const RawShape, usize),
    cache_mesh: extern "C" fn(
        *mut c_void,
        Str,
        Str,
        bool,
        c_int,
        *const RawArray,
        usize,
        *const u32,
        usize,
    ),
}

#[repr(C)]
struct RawBodyOut {
    name: Str,
    material: Str,
    blocks_light: bool,
    char_collider: bool,
}

#[repr(C)]
struct RawShapeBodyOut {
    material: Str,
    transform: Matrixf,
    char_collider: bool,
    blocks_light: bool,
    n_colliders: usize,
}

#[repr(C)]
struct RawMeshOut {
    name: Str,
    material: Str,
    cast_shadows: bool,
    vertex_buffer: u64,
}

type Object = *mut c_void;

#[repr(C)]
pub struct MapCacheSource {
    ctx: *mut c_void,
    error: extern "C" fn(*mut c_void, Str),
    body: extern "C" fn(*mut c_void, Object, *mut RawBodyOut),
    write_body_shape: extern "C" fn(*mut c_void, Object),
    shape_body: extern "C" fn(*mut c_void, Object, *mut RawShapeBodyOut),
    collider: extern "C" fn(*mut c_void, Object, usize, *mut RawShape),
    mesh: extern "C" fn(*mut c_void, Object, *mut RawMeshOut),
    bodies: *const Object,
    n_bodies: usize,
    shape_bodies: *const Object,
    n_shape_bodies: usize,
    meshes: *const Object,
    n_meshes: usize,
}

const _: () = {
    use std::mem::{offset_of, size_of};
    assert!(size_of::<Str>() == 16);
    assert!(size_of::<MapOptions>() == 24 && offset_of!(MapOptions, file) == 8);
    assert!(size_of::<RawShape>() == 80);
    assert!(size_of::<RawArray>() == 40 && offset_of!(RawArray, data) == 24);
    assert!(size_of::<RawBodyOut>() == 40);
    assert!(size_of::<RawShapeBodyOut>() == 16 + 64 + 8 + 8);
    assert!(size_of::<RawMeshOut>() == 16 + 16 + 8 + 8);
};

struct CXml<'a>(&'a XmlView);

fn name_str(name: &[u8]) -> Str {
    Str::new(name)
}

impl Xml for CXml<'_> {
    type Node = Node;

    fn first_child(&self, node: Node, name: &[u8]) -> Option<Node> {
        let child = (self.0.first_child)(self.0.ctx, node, name_str(name));
        (!child.is_null()).then_some(child)
    }

    fn children(&self, node: Node) -> Vec<Node> {
        extern "C" fn push(ctx: *mut c_void, node: Node) {
            // SAFETY: `ctx` is the `Vec` passed below, alive for the whole call.
            unsafe { &mut *ctx.cast::<Vec<Node>>() }.push(node);
        }
        let mut out = Vec::new();
        (self.0.children)(self.0.ctx, node, push, (&raw mut out).cast());
        out
    }

    fn attr(&self, node: Node, name: &[u8]) -> Option<&[u8]> {
        let p = (self.0.attr)(self.0.ctx, node, name_str(name));
        // SAFETY: a non-null result is a NUL-terminated string owned by the tree, which outlives `self`.
        (!p.is_null()).then(|| unsafe { CStr::from_ptr(p) }.to_bytes())
    }

    fn value(&self, node: Node) -> &[u8] {
        // SAFETY: the result is a NUL-terminated string owned by the tree, which outlives `self`.
        unsafe { CStr::from_ptr((self.0.value)(self.0.ctx, node)) }.to_bytes()
    }
}

fn opt(node: Option<Node>) -> Node {
    node.unwrap_or(std::ptr::null())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LogKind {
    Log,
    Warning,
    Error,
}

#[cfg(not(test))]
pub(crate) fn engine_log(kind: LogKind, msg: &[u8]) {
    unsafe extern "C" {
        #[link_name = "_ZN3hpl3LogEPKcz"]
        fn hpl_log(fmt: *const c_char, ...);
        #[link_name = "_ZN3hpl7WarningEPKcz"]
        fn hpl_warning(fmt: *const c_char, ...);
        #[link_name = "_ZN3hpl5ErrorEPKcz"]
        fn hpl_error(fmt: *const c_char, ...);
    }
    let print: unsafe extern "C" fn(*const c_char, ...) = match kind {
        LogKind::Log => hpl_log,
        LogKind::Warning => hpl_warning,
        LogKind::Error => hpl_error,
    };
    let len = c_int::try_from(msg.len()).unwrap_or(c_int::MAX);
    unsafe { print(c"%.*s".as_ptr(), len, msg.as_ptr()) }
}

#[cfg(test)]
thread_local! {
    static ENGINE_LOG: std::cell::RefCell<Vec<(LogKind, Vec<u8>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(test)]
pub(crate) fn engine_log(kind: LogKind, msg: &[u8]) {
    ENGINE_LOG.with_borrow_mut(|log| log.push((kind, msg.to_vec())));
}

#[cfg(test)]
pub(crate) fn engine_log_taken() -> Vec<(LogKind, Vec<u8>)> {
    ENGINE_LOG.take()
}

#[cfg(not(test))]
fn ticks() -> u32 {
    crate::backend::sdl::ohpl_l1_ticks()
}

#[cfg(test)]
thread_local! {
    static TICKS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
fn ticks() -> u32 {
    TICKS.get()
}

const PHASE_TEXTS: [&str; 6] = [
    "  Static Objects",
    "    MeshEntity Loading",
    "    Primitive Loading",
    "    Decal Loading",
    "    Object Combining",
    "  Entities",
];

fn log_ms(text: &str, ms: i32) {
    engine_log(LogKind::Log, format!("{text}: {ms} ms\n").as_bytes());
}

fn elapsed(start: u32) -> i32 {
    ticks().wrapping_sub(start).cast_signed()
}

struct CBuilder<'a>(&'a MapBuilder, [u32; 6]);

impl<'a> CBuilder<'a> {
    fn new(builder: &'a MapBuilder) -> Self {
        Self(builder, [0; 6])
    }

    fn message(&self, hook: Option<extern "C" fn(*mut c_void, Str)>, kind: LogKind, msg: &[u8]) {
        match hook {
            Some(hook) => hook(self.0.ctx, Str::new(msg)),
            None => engine_log(kind, msg),
        }
    }
}

fn billboard_link(code: c_int) -> BillboardLink {
    match code {
        0 => BillboardLink::Attached,
        1 => BillboardLink::NoLight,
        _ => BillboardLink::NoBillboard,
    }
}

unsafe extern "C" fn push_link(ctx: *mut c_void, id: i32, light: *const u8, len: usize) {
    let link = unsafe { &mut *ctx.cast::<Option<LightBillboard>>() };
    *link = Some(LightBillboard {
        billboard_id: id,
        light: unsafe { slice(light, len) }.to_vec(),
    });
}

impl Builder<Node> for CBuilder<'_> {
    fn log(&mut self, msg: &[u8]) {
        self.message(self.0.log, LogKind::Log, msg);
    }

    fn warning(&mut self, msg: &[u8]) {
        self.message(self.0.warning, LogKind::Warning, msg);
    }

    fn error(&mut self, msg: &[u8]) {
        self.message(self.0.error, LogKind::Error, msg);
    }

    fn phase(&mut self, phase: Phase, begin: bool) {
        if let Some(hook) = self.0.phase {
            return hook(self.0.ctx, phase as c_int, begin);
        }
        let now = ticks();
        let index = phase as usize;
        let (Some(start), Some(text)) = (self.1.get_mut(index), PHASE_TEXTS.get(index)) else {
            return;
        };
        if begin {
            *start = now;
            return;
        }
        log_ms(text, now.wrapping_sub(*start).cast_signed());
    }

    fn set_fog(&mut self, fog: Fog) {
        if let Some(hook) = self.0.set_fog {
            return hook(
                self.0.ctx,
                fog.active,
                fog.color,
                fog.falloff_exp,
                fog.start,
                fog.end,
                fog.culling,
            );
        }
        let pod = unsafe { &mut (*self.0.world).pod };
        pod.fog_active = fog.active;
        pod.fog_color = fog.color;
        pod.fog_falloff = fog.falloff_exp;
        pod.fog_start = fog.start;
        pod.fog_end = fog.end;
        pod.fog_culling = fog.culling;
    }

    fn set_skybox(&mut self, active: bool, color: Color, texture: &[u8]) {
        if let Some(hook) = self.0.set_skybox {
            return hook(self.0.ctx, active, color, Str::new(texture));
        }
        let world = self.0.world;
        unsafe {
            (*world).pod.sky_active = active;
            ohpl_wd_set_skybox_color(world, &color);
        }
        let Some(cube_map) = self.0.cube_map.filter(|_| !texture.is_empty()) else {
            return;
        };
        let texture = cube_map(self.0.ctx, Str::new(texture));
        if !texture.is_null() {
            unsafe { ohpl_wd_set_skybox(world, texture, true) }
        }
    }

    fn static_begin(&mut self) {
        if let Some(begin) = self.0.static_begin {
            begin(self.0.ctx, &STATIC_BOX_TREE);
        }
    }

    fn static_object(&mut self, o: &StaticObject) {
        (self.0.static_object)(
            self.0.ctx,
            Str::new(o.name),
            Str::new(o.file),
            o.at.pos,
            o.at.rot,
            o.at.scale,
            o.collides,
            o.cast_shadows,
            o.id,
        );
    }

    fn static_plane(&mut self, p: &Plane) {
        (self.0.static_plane)(
            self.0.ctx,
            Str::new(p.name),
            Str::new(p.material),
            p.cast_shadows,
            p.collides,
            p.id,
            p.at.pos,
            p.at.scale,
            p.at.rot,
            p.start_corner,
            p.end_corner,
            p.uv.as_ptr(),
        );
    }

    fn static_decal(&mut self, d: &Decal<Node>) {
        (self.0.static_decal)(
            self.0.ctx,
            Str::new(d.name),
            d.color,
            d.id,
            Str::new(d.material),
            opt(d.mesh),
        );
    }

    fn static_loading_done(&mut self) {
        (self.0.static_loading_done)(self.0.ctx);
    }

    fn static_combo(&mut self, group_id: i32, ids: &[i32]) {
        (self.0.static_combo)(self.0.ctx, group_id, ids.as_ptr(), ids.len());
    }

    fn static_compile(&mut self) {
        let Some(compile) = self.0.static_compile else {
            return;
        };
        let start = ticks();
        let root = compile(self.0.ctx);
        log_ms("    Compilation", elapsed(start));

        let start = ticks();
        let host = unsafe { FfiHost::new(self.0.container_host, std::ptr::null_mut()) };
        if let (Some(leaf), Some(mut host)) = (self.0.static_leaf, host.filter(|_| root != 0)) {
            visit_leaves(&mut host, root, &mut |node| leaf(self.0.ctx, node));
        }
        let combining = elapsed(start);
        let mut totals = [0; 3];
        if let Some(end) = self.0.static_end {
            end(self.0.ctx, totals.as_mut_ptr());
        }
        log_ms("    Combining", combining);
        log_ms("     Sorting", totals[0]);
        log_ms("     Meshes", totals[1]);
        log_ms("     Bodies", totals[2]);
    }

    fn set_fastload_material(&mut self, on: bool) {
        (self.0.set_fastload_material)(self.0.ctx, on);
    }

    fn entity(&mut self, e: &Entity<Node>, skip_non_static: bool) {
        (self.0.entity)(
            self.0.ctx,
            Str::new(e.name),
            e.id,
            e.active,
            e.at.pos,
            e.at.rot,
            e.at.scale,
            Str::new(e.file),
            opt(e.user_vars),
            &e.transform,
            skip_non_static,
        );
    }

    fn area_creates_static(&mut self, area_type: &[u8]) -> Option<bool> {
        match (self.0.area_loader)(self.0.ctx, Str::new(area_type)) {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }

    fn area(&mut self, a: &Entity<Node>) {
        (self.0.area)(
            self.0.ctx,
            Str::new(a.name),
            a.id,
            a.active,
            a.at.pos,
            a.at.rot,
            a.at.scale,
            Str::new(a.file),
            opt(a.user_vars),
            &a.transform,
        );
    }

    fn attach_billboard(&mut self, link: &LightBillboard) -> BillboardLink {
        billboard_link((self.0.attach_billboard)(
            self.0.ctx,
            Str::new(&link.light),
            link.billboard_id,
        ))
    }

    fn node(&mut self, kind: NodeKind, node: Node) -> Option<LightBillboard> {
        let load = match kind {
            NodeKind::FogArea => self.0.fog_area,
            NodeKind::ParticleSystem => self.0.particle_system,
            NodeKind::Sound => self.0.sound,
            NodeKind::Light => self.0.light,
            NodeKind::Billboard => {
                let mut link = None;
                (self.0.billboard)(self.0.ctx, node, push_link, (&raw mut link).cast());
                return link;
            }
        };
        load(self.0.ctx, node);
        None
    }

    fn cache_header(&mut self, s: CacheSummary) {
        (self.0.cache_header)(self.0.ctx, s.mesh_bodies, s.shape_bodies, s.mesh_entities);
    }

    fn cache_mesh_body(&mut self, b: &CacheBody, _buffer: *mut BinaryBuffer) {
        (self.0.cache_mesh_body)(
            self.0.ctx,
            Str::new(b.name),
            Str::new(b.material),
            b.blocks_light,
            b.char_collider,
        );
    }

    fn cache_shape_body(&mut self, b: &ShapeBody) {
        let shapes: Vec<RawShape> = b
            .colliders
            .iter()
            .map(|s| RawShape {
                kind: s.kind,
                size: s.size,
                offset: s.offset,
            })
            .collect();
        (self.0.cache_shape_body)(
            self.0.ctx,
            Str::new(b.material),
            &raw const b.transform,
            b.char_collider,
            b.blocks_light,
            shapes.as_ptr(),
            shapes.len(),
        );
    }

    fn cache_mesh(&mut self, m: &CacheMesh) {
        let arrays: Vec<RawArray> = m
            .arrays
            .iter()
            .map(|a| RawArray {
                kind: a.kind,
                format: a.format,
                prog_var: a.prog_var,
                elem_num: a.elem_num,
                compression: a.compression,
                data: a.data.as_ptr().cast(),
                count: a.count,
            })
            .collect();
        (self.0.cache_mesh)(
            self.0.ctx,
            Str::new(m.name),
            Str::new(m.material),
            m.cast_shadows,
            m.vertex_num,
            arrays.as_ptr(),
            arrays.len(),
            m.indices.as_ptr(),
            m.indices.len(),
        );
    }
}

struct CSource<'a> {
    raw: &'a MapCacheSource,
    bodies: std::slice::Iter<'a, Object>,
    shape_bodies: std::slice::Iter<'a, Object>,
    meshes: std::slice::Iter<'a, Object>,
    body: Object,
    shapes: Vec<CacheShape>,
    arrays: Vec<CacheArray<'static>>,
}

fn take(list: &mut std::slice::Iter<Object>) -> Object {
    list.next().copied().unwrap_or(std::ptr::null_mut())
}

fn fill<T>(f: impl FnOnce(*mut T)) -> T {
    let mut out = std::mem::MaybeUninit::uninit();
    f(out.as_mut_ptr());
    unsafe { out.assume_init() }
}

fn vertex_arrays(vb: &mut Vb) -> (i32, Vec<CacheArray<'static>>, &'static [u32]) {
    let vertex_num = vb.vertex_count();
    let arrays = (0..ELEMENT_KINDS)
        .filter_map(|kind| {
            let (elem_num, format, prog_var) = vb.element_desc(kind);
            let count = vertex_num.wrapping_mul(elem_num) as usize;
            let width = match (compression_of(kind), format) {
                (0, FORMAT_BYTE) => 1,
                (0, 0 | 1) | (1.., _) => 4,
                _ => 0,
            };
            (elem_num > 0).then(|| CacheArray {
                kind,
                format,
                prog_var,
                elem_num,
                compression: 0,
                count,
                data: unsafe { slice(vb.array_ptr(kind).cast::<u8>(), count * width) },
            })
        })
        .collect();
    let indices = unsafe { slice(vb.index_ptr(), vb.index_num().max(0) as usize) };
    (vertex_num, arrays, indices)
}

impl CacheSource for CSource<'_> {
    fn error(&mut self, msg: &[u8]) {
        (self.raw.error)(self.raw.ctx, Str::new(msg));
    }

    fn counts(&mut self) -> CacheSummary {
        CacheSummary {
            mesh_bodies: self.bodies.len() as i32,
            shape_bodies: self.shape_bodies.len() as i32,
            mesh_entities: self.meshes.len() as i32,
        }
    }

    fn next_body(&mut self) -> BodyOut<'_> {
        self.body = take(&mut self.bodies);
        let out = fill(|out| (self.raw.body)(self.raw.ctx, self.body, out));
        BodyOut {
            name: unsafe { out.name.bytes() },
            material: unsafe { out.material.bytes() },
            blocks_light: out.blocks_light,
            char_collider: out.char_collider,
        }
    }

    fn write_body_shape(&mut self) {
        (self.raw.write_body_shape)(self.raw.ctx, self.body);
    }

    fn next_shape_body(&mut self) -> ShapeBody<'_> {
        let body = take(&mut self.shape_bodies);
        let out = fill(|out| (self.raw.shape_body)(self.raw.ctx, body, out));
        self.shapes = (0..out.n_colliders)
            .map(|i| {
                let shape = fill(|out| (self.raw.collider)(self.raw.ctx, body, i, out));
                CacheShape {
                    kind: shape.kind,
                    size: shape.size,
                    offset: shape.offset,
                }
            })
            .collect();
        ShapeBody {
            material: unsafe { out.material.bytes() },
            transform: out.transform,
            char_collider: out.char_collider,
            blocks_light: out.blocks_light,
            colliders: &self.shapes,
        }
    }

    fn next_mesh(&mut self) -> MeshOut<'_> {
        let out = fill(|out| (self.raw.mesh)(self.raw.ctx, take(&mut self.meshes), out));
        let (vertex_num, arrays, indices) = VBS
            .with(out.vertex_buffer, vertex_arrays)
            .unwrap_or_default();
        self.arrays = arrays;
        MeshOut {
            name: unsafe { out.name.bytes() },
            material: unsafe { out.material.bytes() },
            cast_shadows: out.cast_shadows,
            vertex_num,
            arrays: &self.arrays,
            indices,
        }
    }
}

/// # Safety
/// `view`, `builder` and `options` are live for the call; `doc` is a node of the view's tree;
/// every callback honours the header's contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_map_parse(
    view: *const XmlView,
    doc: Node,
    builder: *const MapBuilder,
    options: *const MapOptions,
    cache_loaded: bool,
) -> c_int {
    // SAFETY: caller contract.
    let (view, builder, options) = unsafe { (&*view, &*builder, &*options) };
    let options = Options {
        flags: options.flags,
        log_cache: options.log_cache,
        // SAFETY: caller contract.
        file: unsafe { options.file.bytes() },
    };
    match parse_map(
        &CXml(view),
        doc,
        &mut CBuilder::new(builder),
        &options,
        cache_loaded,
    ) {
        Parsed::Ok => 0,
        Parsed::NoContents => 1,
        Parsed::Abort => 2,
    }
}

/// # Safety
/// `buffer` is live; `builder` and `options` are live for the call; the builder's
/// `cache_mesh_body` reads the mesh shape from `buffer` itself.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_map_cache_read(
    buffer: *mut BinaryBuffer,
    builder: *const MapBuilder,
    options: *const MapOptions,
) -> bool {
    // SAFETY: caller contract.
    let (builder, options) = unsafe { (&*builder, &*options) };
    let options = Options {
        flags: options.flags,
        log_cache: options.log_cache,
        // SAFETY: caller contract.
        file: unsafe { options.file.bytes() },
    };
    // SAFETY: caller contract.
    unsafe { read_cache(buffer, &mut CBuilder::new(builder), &options) }
}

/// # Safety
/// `buffer` is live; `source` is live for the call and its `write_body_shape` appends to `buffer`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_map_cache_write(
    buffer: *mut BinaryBuffer,
    source: *const MapCacheSource,
) {
    // SAFETY: caller contract.
    let raw = unsafe { &*source };
    let mut source = CSource {
        raw,
        bodies: unsafe { slice(raw.bodies, raw.n_bodies) }.iter(),
        shape_bodies: unsafe { slice(raw.shape_bodies, raw.n_shape_bodies) }.iter(),
        meshes: unsafe { slice(raw.meshes, raw.n_meshes) }.iter(),
        body: std::ptr::null_mut(),
        shapes: Vec::new(),
        arrays: Vec::new(),
    };
    // SAFETY: caller contract.
    unsafe { write_cache(buffer, &mut source) };
}

type StrSink = extern "C" fn(*mut c_void, Str);

#[repr(C)]
pub struct MapDocument {
    ctx: *mut c_void,
    load_file: extern "C" fn(*mut c_void) -> bool,
    load_text: extern "C" fn(*mut c_void, *const c_char) -> bool,
    save_text: extern "C" fn(*mut c_void, StrSink, *mut c_void),
    error: extern "C" fn(*mut c_void, Str),
}

impl Document for &MapDocument {
    fn load_file(&mut self) -> bool {
        (self.load_file)(self.ctx)
    }

    fn load_text(&mut self, text: &CString) -> bool {
        (self.load_text)(self.ctx, text.as_ptr())
    }

    fn save_text(&mut self) -> Vec<u8> {
        extern "C" fn push(ctx: *mut c_void, text: Str) {
            unsafe { &mut *ctx.cast::<Vec<u8>>() }.extend_from_slice(unsafe { text.bytes() });
        }
        let mut out = Vec::new();
        (self.save_text)(self.ctx, push, (&raw mut out).cast());
        out
    }

    fn error(&mut self, msg: &[u8]) {
        (self.error)(self.ctx, Str::new(msg));
    }
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_map_load_document(
    doc: *const MapDocument,
    file: Str,
    compressed_maps: bool,
) -> bool {
    let (mut doc, file) = unsafe { (&*doc, file.bytes()) };
    load_document(file, compressed_maps, &mut doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::boxtree_dyn::{NodeBase, PtrVec};

    #[test]
    fn vertex_arrays_follow_element_order_and_width() {
        let mut vb = Vb::with_reserve(false, 0, 0);
        vb.create_array(1, 0, 4, -1);
        vb.create_array(0, 0, 3, 2);
        vb.create_array(5, 3, 2, -1);
        for i in 0..2u8 {
            let f = f32::from(i);
            vb.add_vec4(1, [f, 1.0, 2.0, 3.0]);
            vb.add_vec3(
                0,
                Vector3f {
                    x: f,
                    y: 0.5,
                    z: -1.0,
                },
            );
            vb.add_index(u32::from(i));
        }
        let (vertex_num, arrays, indices) = vertex_arrays(&mut vb);
        let summary: Vec<_> = arrays
            .iter()
            .map(|a| {
                (
                    a.kind,
                    a.format,
                    a.prog_var,
                    a.elem_num,
                    a.count,
                    a.data.len(),
                )
            })
            .collect();
        assert_eq!(vertex_num, 2);
        assert_eq!(
            summary,
            [
                (0, 0, 2, 3, 6, 24),
                (1, 0, -1, 4, 8, 32),
                (5, 3, -1, 2, 4, 0)
            ]
        );
        assert_eq!(arrays[0].data[12..16], 1.0f32.to_ne_bytes());
        assert_eq!(indices, [0, 1]);
    }

    #[test]
    fn billboard_sink_and_attach_codes() {
        let mut link = None;
        let light = b"lamp";
        unsafe { push_link((&raw mut link).cast(), 7, light.as_ptr(), light.len()) };
        assert_eq!(
            link,
            Some(LightBillboard {
                billboard_id: 7,
                light: light.to_vec(),
            })
        );
        assert_eq!(
            [0, 1, 2].map(billboard_link),
            [
                BillboardLink::Attached,
                BillboardLink::NoLight,
                BillboardLink::NoBillboard
            ]
        );
    }

    const CUBE_MAP: usize = 0x5ca1ab1e0;

    extern "C" fn cube_map(_: *mut c_void, texture: Str) -> *mut c_void {
        assert_eq!(unsafe { texture.bytes() }, b"sky.dds");
        CUBE_MAP as *mut c_void
    }

    fn engine_builder(world: *mut World) -> MapBuilder {
        extern "C" fn unused() {}
        const WORDS: usize = size_of::<MapBuilder>() / size_of::<usize>();
        let mut b: MapBuilder =
            unsafe { std::mem::transmute([unused as *const () as usize; WORDS]) };
        b.ctx = std::ptr::null_mut();
        (b.log, b.warning, b.error, b.phase) = (None, None, None, None);
        (b.set_fog, b.set_skybox) = (None, None);
        b.world = world;
        b.cube_map = Some(cube_map);
        b
    }

    #[test]
    fn messages_without_hooks_go_to_the_engine_log() {
        let b = engine_builder(std::ptr::null_mut());
        let mut c = CBuilder::new(&b);
        c.log(b"a");
        c.warning(b"b");
        c.error(b"c");
        assert_eq!(
            engine_log_taken(),
            [
                (LogKind::Log, b"a".to_vec()),
                (LogKind::Warning, b"b".to_vec()),
                (LogKind::Error, b"c".to_vec())
            ]
        );
    }

    #[test]
    fn phase_without_hook_logs_its_time_on_end() {
        let b = engine_builder(std::ptr::null_mut());
        let mut c = CBuilder::new(&b);
        TICKS.set(10);
        c.phase(Phase::Decals, true);
        TICKS.set(12);
        c.phase(Phase::Static, true);
        assert!(engine_log_taken().is_empty());
        TICKS.set(25);
        c.phase(Phase::Decals, false);
        c.phase(Phase::Static, false);
        assert_eq!(
            engine_log_taken(),
            [
                (LogKind::Log, b"    Decal Loading: 15 ms\n".to_vec()),
                (LogKind::Log, b"  Static Objects: 13 ms\n".to_vec())
            ]
        );
    }

    #[test]
    fn fog_and_skybox_without_hooks_write_the_world() {
        let mut world = std::mem::MaybeUninit::<World>::zeroed();
        let w = world.as_mut_ptr();
        unsafe { (*w).pod.fog_brightness = 2.0 };
        let b = engine_builder(w);
        let mut c = CBuilder::new(&b);
        let color = Color {
            r: 0.1,
            g: 0.2,
            b: 0.3,
            a: 0.4,
        };
        c.set_fog(Fog {
            active: true,
            color,
            falloff_exp: 1.5,
            start: 2.0,
            end: 30.0,
            culling: true,
        });
        c.set_skybox(true, color, b"");
        let pod = unsafe { &(*w).pod };
        assert!(pod.fog_active && pod.fog_culling && pod.sky_active);
        assert_eq!((pod.fog_color, pod.sky_color), (color, color));
        assert_eq!(
            (
                pod.fog_falloff,
                pod.fog_start,
                pod.fog_end,
                pod.fog_brightness
            ),
            (1.5, 2.0, 30.0, 2.0)
        );
        assert!(pod.sky_tex.is_null());
        c.set_skybox(false, color, b"sky.dds");
        let pod = unsafe { &(*w).pod };
        assert!(!pod.sky_active && pod.auto_destroy_sky);
        assert_eq!(pod.sky_tex as usize, CUBE_MAP);
    }

    struct Leaves {
        nodes: Vec<Handle>,
        events: Vec<String>,
    }

    fn leaves<'a>(c: *mut c_void) -> &'a mut Leaves {
        unsafe { &mut *c.cast() }
    }

    extern "C" fn begin(c: *mut c_void, p: *const BoxTreeParams) {
        let p = unsafe { &*p };
        leaves(c).events.push(format!("begin {p:?}"));
    }

    extern "C" fn compile(c: *mut c_void) -> Handle {
        TICKS.set(TICKS.get() + 4);
        leaves(c).events.push("compile".into());
        leaves(c).nodes[0]
    }

    extern "C" fn leaf(c: *mut c_void, node: Handle) {
        TICKS.set(TICKS.get() + 5);
        let index = leaves(c).nodes.iter().position(|&n| n == node).unwrap();
        leaves(c).events.push(format!("leaf {index}"));
    }

    extern "C" fn end(c: *mut c_void, totals: *mut i32) {
        TICKS.set(TICKS.get() + 100);
        unsafe { totals.copy_from([1, 2, 3].as_ptr(), 3) };
        leaves(c).events.push("end".into());
    }

    unsafe extern "C" fn base(_: *mut c_void, node: Handle) -> *mut NodeBase {
        node as *mut NodeBase
    }

    fn tree_node(children: &[Handle], objects: usize) -> Handle {
        let mut b = Box::new(NodeBase::new(false));
        b.children = Box::into_raw(Box::new(PtrVec(children.to_vec())));
        b.objects = Box::into_raw(Box::new(PtrVec(vec![1; objects])));
        Box::into_raw(b) as Handle
    }

    #[test]
    fn static_compile_combines_leaves_children_first_and_logs_times() {
        let a = tree_node(&[], 1);
        let c3 = tree_node(&[], 2);
        let b2 = tree_node(&[c3], 0);
        let root = tree_node(&[a, b2], 1);
        let mut rec = Leaves {
            nodes: vec![root, a, b2, c3],
            events: Vec::new(),
        };
        let mut vt: HostVt = unsafe { std::mem::zeroed() };
        vt.base = Some(base);
        let mut b = engine_builder(std::ptr::null_mut());
        b.ctx = (&raw mut rec).cast();
        b.static_begin = Some(begin);
        b.static_compile = Some(compile);
        b.container_host = &vt;
        b.static_leaf = Some(leaf);
        b.static_end = Some(end);
        let mut c = CBuilder::new(&b);
        c.static_begin();
        TICKS.set(0);
        c.static_compile();
        assert_eq!(
            rec.events,
            [
                "begin BoxTreeParams { min_leaf_objects: 200, min_side_length: 3.0, \
                 max_side_length: 30.0, max_intersection_amount: 0.03, max_volume_calc_objects: 400, \
                 min_force_intersection_relative_size: 0.8 }",
                "compile",
                "leaf 1",
                "leaf 3",
                "leaf 0",
                "end"
            ]
        );
        assert_eq!(
            engine_log_taken(),
            [
                "    Compilation: 4 ms\n",
                "    Combining: 15 ms\n",
                "     Sorting: 1 ms\n",
                "     Meshes: 2 ms\n",
                "     Bodies: 3 ms\n"
            ]
            .map(|l| (LogKind::Log, l.as_bytes().to_vec()))
        );
    }
}
