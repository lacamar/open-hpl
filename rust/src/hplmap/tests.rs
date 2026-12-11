use super::*;
use crate::xml::{DOC, Doc, Kind, NodeId};

struct Dom(Doc);

impl Dom {
    fn new(xml: &str) -> Self {
        let mut doc = Doc::new();
        doc.parse(xml.as_bytes());
        assert!(!doc.error(), "test xml must parse");
        Self(doc)
    }
}

impl Xml for Dom {
    type Node = NodeId;

    fn first_child(&self, node: NodeId, name: &[u8]) -> Option<NodeId> {
        self.0.first_child_element(node, Some(name))
    }

    fn children(&self, node: NodeId) -> Vec<NodeId> {
        self.0
            .children(node)
            .filter(|&c| self.0.node(c).kind == Kind::Element)
            .collect()
    }

    fn attr(&self, node: NodeId, name: &[u8]) -> Option<&[u8]> {
        self.0.attribute(node, name)
    }

    fn value(&self, node: NodeId) -> &[u8] {
        &self.0.node(node).value
    }
}

type MeshRecord = (Vec<u8>, Vec<(i32, Vec<u8>)>, Vec<u32>);

#[derive(Default)]
struct Recorder {
    events: Vec<String>,
    links: Vec<LightBillboard>,
    cache_meshes: Vec<MeshRecord>,
}

fn text(s: &[u8]) -> String {
    String::from_utf8_lossy(s).into_owned()
}

impl Builder<NodeId> for Recorder {
    fn log(&mut self, msg: &[u8]) {
        self.events.push(format!("log {}", text(msg)));
    }
    fn warning(&mut self, msg: &[u8]) {
        self.events.push(format!("warning {}", text(msg)));
    }
    fn error(&mut self, msg: &[u8]) {
        self.events.push(format!("error {}", text(msg)));
    }
    fn phase(&mut self, phase: Phase, begin: bool) {
        self.events.push(format!("phase {phase:?} {begin}"));
    }
    fn set_fog(&mut self, fog: Fog) {
        self.events.push(format!("fog {fog:?}"));
    }
    fn set_skybox(&mut self, active: bool, color: Color, texture: &[u8]) {
        self.events
            .push(format!("skybox {active} {color:?} {}", text(texture)));
    }
    fn static_begin(&mut self) {
        self.events.push("static_begin".into());
    }
    fn static_object(&mut self, o: &StaticObject) {
        self.events.push(format!(
            "object {} {} {:?} {} {} {}",
            text(o.name),
            text(o.file),
            o.at,
            o.collides,
            o.cast_shadows,
            o.id
        ));
    }
    fn static_plane(&mut self, p: &Plane) {
        self.events.push(format!(
            "plane {} {} {:?} {:?}",
            text(p.name),
            text(p.material),
            p.start_corner,
            p.uv
        ));
    }
    fn static_decal(&mut self, d: &Decal<NodeId>) {
        self.events.push(format!(
            "decal {} {} {} {:?}",
            text(d.name),
            text(d.material),
            d.id,
            d.mesh
        ));
    }
    fn static_loading_done(&mut self) {
        self.events.push("loading_done".into());
    }
    fn static_combo(&mut self, group_id: i32, ids: &[i32]) {
        self.events.push(format!("combo {group_id} {ids:?}"));
    }
    fn static_compile(&mut self) {
        self.events.push("compile".into());
    }
    fn set_fastload_material(&mut self, on: bool) {
        self.events.push(format!("fastload {on}"));
    }
    fn entity(&mut self, e: &Entity<NodeId>, skip_non_static: bool) {
        self.events.push(format!(
            "entity {} {} {} {} {:?} {skip_non_static} {:?}",
            text(e.name),
            e.id,
            e.active,
            text(e.file),
            e.user_vars,
            e.transform.m[1]
        ));
    }
    fn area_creates_static(&mut self, area_type: &[u8]) -> Option<bool> {
        (area_type != b"Unknown").then_some(area_type == b"Static")
    }
    fn area(&mut self, a: &Entity<NodeId>) {
        self.events.push(format!(
            "area {} {} {}",
            text(a.name),
            text(a.file),
            a.user_vars.is_some()
        ));
    }
    fn node(&mut self, kind: NodeKind, _node: NodeId) -> Option<LightBillboard> {
        self.events.push(format!("node {kind:?}"));
        if kind == NodeKind::Billboard {
            self.links.pop()
        } else {
            None
        }
    }
    fn attach_billboard(&mut self, l: &LightBillboard) -> BillboardLink {
        self.events
            .push(format!("attach {} {}", text(&l.light), l.billboard_id));
        match (l.light.as_slice(), l.billboard_id) {
            (b"gone", _) => BillboardLink::NoLight,
            (_, 99) => BillboardLink::NoBillboard,
            _ => BillboardLink::Attached,
        }
    }
    fn cache_header(&mut self, s: CacheSummary) {
        self.events.push(format!("header {s:?}"));
    }
    fn cache_mesh_body(&mut self, b: &CacheBody, buffer: *mut BinaryBuffer) {
        // SAFETY: the buffer outlives `read_cache`, which is the only caller.
        let blob = unsafe { &mut *buffer }.get_i32();
        self.events.push(format!(
            "body {} {} blob={blob}",
            text(b.name),
            text(b.material)
        ));
    }
    fn cache_shape_body(&mut self, b: &ShapeBody) {
        self.events.push(format!(
            "shapes {} {} {}",
            text(b.material),
            b.colliders.len(),
            b.char_collider
        ));
    }
    fn cache_mesh(&mut self, m: &CacheMesh) {
        self.events.push(format!("mesh {}", text(m.name)));
        self.cache_meshes.push((
            m.name.to_vec(),
            m.arrays.iter().map(|a| (a.kind, a.data.to_vec())).collect(),
            m.indices.to_vec(),
        ));
    }
}

fn parse(xml: &str, flags: u32, cache_loaded: bool) -> (Parsed, Vec<String>) {
    parse_into(xml, flags, cache_loaded, Recorder::default())
}

fn parse_into(
    xml: &str,
    flags: u32,
    cache_loaded: bool,
    mut rec: Recorder,
) -> (Parsed, Vec<String>) {
    let dom = Dom::new(xml);
    let options = Options {
        flags,
        log_cache: false,
        file: b"x.map",
    };
    let parsed = parse_map(&dom, DOC, &mut rec, &options, cache_loaded);
    (parsed, rec.events)
}

const MAP: &str = r#"<MapData FogActive="true" FogColor="0.5 0.5 0.5 1" SkyBoxTexture="sky">
<MapContents>
<FileIndex_StaticObjects NumOfFiles="2"><F Id="0" Path="a.dae"/><F Id="1" Path="b.dae"/></FileIndex_StaticObjects>
<FileIndex_Decals NumOfFiles="1"><F Id="0" Path="decal.mat"/></FileIndex_Decals>
<FileIndex_Entities NumOfFiles="1"><F Id="0" Path="e.ent"/></FileIndex_Entities>
<StaticObjects>
<Obj Name="o0" FileIndex="1" WorldPos="1 2 3" Scale="2 2 2" ID="4"/>
<Obj Name="o1" Filename="direct.dae" MeshFilename="ignored.dae" Collides="false"/>
<Obj Name="bad" FileIndex="9"/>
<Obj Name="far" Filename="f.dae" WorldPos="20000 0 0"/>
</StaticObjects>
<Primitives>
<Plane Name="p" Material="m.mat" StartCorner="0 0 0" EndCorner="1 0 1" Corner2UV="1 0"/>
<Box Name="b"/>
</Primitives>
<Decals>
<Decal Name="d0" MaterialIndex="0"><DecalMesh/></Decal>
<Decal Name="d1" MaterialIndex="5"/>
</Decals>
<StaticObjectCombos><Combo ID="7" ObjIds="1, 2 3"/></StaticObjectCombos>
<Entities>
<Entity Name="e0" FileIndex="0" ID="3"><UserVariables/></Entity>
<Area Name="a0" AreaType="Script"/>
<PointLight Name="l"/>
<Light/>
<Billboard/>
<Weird/>
</Entities>
</MapContents>
</MapData>"#;

#[test]
fn parses_a_whole_map_in_original_order() {
    let (parsed, events) = parse(MAP, 0, false);
    assert_eq!(parsed, Parsed::Ok);
    let kinds: Vec<&str> = events
        .iter()
        .map(|e| e.split(' ').next().unwrap())
        .collect();
    assert_eq!(
        kinds,
        [
            "fog",
            "skybox",
            "phase",
            "static_begin",
            "phase",
            "object",
            "object",
            "error",
            "warning",
            "phase",
            "phase",
            "plane",
            "phase",
            "phase",
            "decal",
            "error",
            "phase",
            "loading_done",
            "phase",
            "combo",
            "phase",
            "compile",
            "phase",
            "phase",
            "entity",
            "area",
            "node",
            "error",
            "node",
            "error",
            "phase"
        ]
    );
    assert!(events[5].starts_with("object o0 b.dae"));
    assert!(events[6].contains("direct.dae"));
    assert!(events[7].contains("File index: 9 does is out of bounds!"));
    assert!(
        events[8].contains(
            "The object far has an invalid position: (20000.000000 : 0.000000 : 0.000000)!"
        )
    );
    assert!(events.iter().any(|e| e == "combo 7 [1, 2, 3]"));
    assert!(
        events
            .iter()
            .any(|e| e.contains("Unknown entity type 'Weird'"))
    );
}

#[test]
fn flags_and_cache_skip_stages() {
    let (_, events) = parse(MAP, FLAG_NO_ENTITIES, true);
    assert!(
        events
            .iter()
            .all(|e| !e.starts_with("static_begin") && !e.starts_with("entity"))
    );

    let (_, events) = parse(MAP, FLAG_NO_GAME_ENTITIES | FLAG_NO_LIGHTS, false);
    assert!(
        events
            .iter()
            .all(|e| !e.starts_with("entity ") && !e.starts_with("area"))
    );
    assert_eq!(events.iter().filter(|e| e.starts_with("node")).count(), 1);

    let (_, events) = parse(MAP, FLAG_FAST_STATIC_LOAD, false);
    assert!(events.iter().all(|e| !e.starts_with("decal")));
    let begin = events.iter().position(|e| e == "static_begin").unwrap();
    assert_eq!(events[begin + 1], "fastload true");
}

#[test]
fn missing_nodes_are_reported() {
    assert_eq!(parse("<Other/>", 0, false).0, Parsed::Abort);
    assert_eq!(parse("<MapData/>", 0, false).0, Parsed::NoContents);
    assert_eq!(
        parse("<MapData><MapContents/></MapData>", 0, false).0,
        Parsed::Abort
    );
    let negative =
        "<MapData><MapContents><FileIndex_Decals NumOfFiles=\"-1\"/></MapContents></MapData>";
    assert_eq!(parse(negative, 0, false).0, Parsed::Abort);
    let ok = "<MapData><MapContents><StaticObjects/><Entities/></MapContents></MapData>";
    assert_eq!(parse(ok, 0, false).0, Parsed::Ok);
}

#[test]
fn entities_link_billboards_inside_fastload() {
    let xml = r#"<MapData><MapContents><Entities>
<Billboard/><PointLight Name="lamp"/><Billboard/><Billboard/>
</Entities></MapContents></MapData>"#;
    let run = |flags| {
        let links = [("lamp", 99), ("gone", 2), ("lamp", 1)].map(|(l, id)| LightBillboard {
            billboard_id: id,
            light: l.into(),
        });
        let rec = Recorder {
            links: links.into(),
            ..Recorder::default()
        };
        parse_into(xml, flags, true, rec)
    };
    let (parsed, events) = run(FLAG_FAST_ENTITY_LOAD);
    assert_eq!(parsed, Parsed::Ok);
    let start = events.iter().position(|e| e == "fastload true").unwrap();
    assert_eq!(
        events[start..],
        [
            "fastload true",
            "node Billboard",
            "node Light",
            "node Billboard",
            "node Billboard",
            "attach lamp 1",
            "attach gone 2",
            "warning Light with name 'gone' does not exist!",
            "attach lamp 99",
            "warning Billboard with id '99' does not exist!",
            "fastload false",
            "phase Entities false",
        ]
    );

    let (_, events) = run(0);
    assert!(events.iter().all(|e| !e.starts_with("fastload")));
    assert_eq!(events.iter().filter(|e| e.starts_with("attach")).count(), 3);

    let (parsed, events) = parse(
        "<MapData><MapContents/></MapData>",
        FLAG_FAST_ENTITY_LOAD,
        true,
    );
    assert_eq!(parsed, Parsed::Abort);
    assert_eq!(events.last().map(String::as_str), Some("fastload true"));
}

#[test]
fn attribute_defaults_match_the_original() {
    let (_, events) = parse(
        r#"<MapData FogColor="1 2" SkyBoxActive="TRUE"><MapContents><StaticObjects/><Entities/></MapContents></MapData>"#,
        0,
        true,
    );
    assert!(events[0].contains("active: false") && events[0].contains("falloff_exp: 1.0"));
    assert!(events[0].contains("r: 1.0, g: 1.0, b: 1.0, a: 1.0"));
    assert!(events[1].starts_with("skybox true"));
}

struct Source {
    buffer: *mut BinaryBuffer,
    meshes: Vec<(Vec<CacheArray<'static>>, Vec<u32>)>,
    next: usize,
    errors: Vec<String>,
}

static POSITIONS: [f32; 4] = [0.0, 1.0, -2.5, 4.0];
static NORMALS: [f32; 6] = [0.0, 1.0, -1.0, 0.0, 0.25, 1.0];

fn bytes_of(f: &'static [f32]) -> &'static [u8] {
    // SAFETY: f32 has no padding and the slice is 'static.
    unsafe { std::slice::from_raw_parts(f.as_ptr().cast(), std::mem::size_of_val(f)) }
}

impl CacheSource for Source {
    fn error(&mut self, msg: &[u8]) {
        self.errors.push(text(msg));
    }
    fn counts(&mut self) -> CacheSummary {
        CacheSummary {
            mesh_bodies: 1,
            shape_bodies: 1,
            mesh_entities: self.meshes.len() as i32,
        }
    }
    fn next_body(&mut self) -> BodyOut<'_> {
        BodyOut {
            name: b"body",
            material: b"mat",
            blocks_light: true,
            char_collider: false,
        }
    }
    fn write_body_shape(&mut self) {
        // SAFETY: the buffer is live for the whole write.
        let b = unsafe { &mut *self.buffer };
        b.add_i32(99);
    }
    fn next_shape_body(&mut self) -> ShapeBody<'_> {
        ShapeBody {
            material: b"smat",
            transform: Matrixf::default(),
            char_collider: true,
            blocks_light: false,
            colliders: &[],
        }
    }
    fn next_mesh(&mut self) -> MeshOut<'_> {
        let (arrays, indices) = &self.meshes[self.next];
        self.next += 1;
        MeshOut {
            name: b"mesh",
            material: b"",
            cast_shadows: true,
            vertex_num: 2,
            arrays,
            indices,
        }
    }
}

fn written() -> (BinaryBuffer, Vec<String>) {
    let array = |kind, format, elem_num, data: &'static [u8]| CacheArray {
        kind,
        format,
        prog_var: -1,
        elem_num,
        compression: 0,
        count: 2 * elem_num as usize,
        data,
    };
    let mut buffer = BinaryBuffer::new();
    let mut source = Source {
        buffer: &raw mut buffer,
        meshes: vec![(
            vec![
                array(1, 0, 2, bytes_of(&POSITIONS)),
                array(0, 0, 3, bytes_of(&NORMALS)),
            ],
            vec![0, 1, 2],
        )],
        next: 0,
        errors: Vec::new(),
    };
    // SAFETY: `buffer` is live and only reached through `source` during the call.
    unsafe { write_cache(&raw mut buffer, &mut source) };
    let errors = source.errors;
    (buffer, errors)
}

#[test]
fn cache_round_trips_and_patches_the_total_size() {
    let (mut buffer, errors) = written();
    assert!(errors.is_empty());
    let size = buffer.size();
    buffer.set_pos(0);
    assert_eq!(buffer.get_i32() as u32, 0xF441_451F);
    assert_eq!(buffer.get_i32(), 14);
    assert_eq!(buffer.get_i32() as usize, size);
    buffer.set_pos(0);

    let mut rec = Recorder::default();
    let options = Options {
        flags: 0,
        log_cache: false,
        file: b"f.map",
    };
    // SAFETY: `buffer` is live and not otherwise borrowed.
    assert!(unsafe { read_cache(&raw mut buffer, &mut rec, &options) });
    assert_eq!(
        rec.events,
        [
            "header CacheSummary { mesh_bodies: 1, shape_bodies: 1, mesh_entities: 1 }",
            "body body mat blob=99",
            "shapes smat 0 true",
            "mesh mesh"
        ]
    );
    let (_, arrays, indices) = &rec.cache_meshes[0];
    assert_eq!(indices, &[0, 1, 2]);
    assert_eq!(arrays[0], (1, bytes_of(&POSITIONS).to_vec()));
    // Normals are stored as signed bytes (`n * 127`) and come back through the platform `char`.
    let normals: Vec<f32> = arrays[1]
        .1
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_ne_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    assert_eq!(normals, [0.0, 1.0, -1.0, 0.0, 32.0 / 127.0, 1.0]);
}

#[test]
fn cache_rejects_bad_headers() {
    let reject = |edit: &dyn Fn(&mut Vec<u8>), expect: &str| {
        let (mut buffer, _) = written();
        // SAFETY: the pointer and size describe the buffer's live contents.
        let mut bytes =
            unsafe { std::slice::from_raw_parts(buffer.data_ptr(), buffer.size()) }.to_vec();
        edit(&mut bytes);
        buffer.assign(&bytes);
        let mut rec = Recorder::default();
        let options = Options {
            flags: 0,
            log_cache: false,
            file: b"f.map",
        };
        // SAFETY: `buffer` is live and not otherwise borrowed.
        assert!(!unsafe { read_cache(&raw mut buffer, &mut rec, &options) });
        assert_eq!(rec.events.len(), 1, "{:?}", rec.events);
        assert!(rec.events[0].contains(expect), "{:?}", rec.events);
    };
    reject(
        &|b| b[0] ^= 1,
        "magic number (F441451E instead of F441451F)",
    );
    reject(&|b| b[4] = 13, "Is 13, newest is 14");
    reject(&|b| b.push(0), "is truncated or corrupt");
    reject(&|b| b[15] = 0x7f, "invalid counts");
}

#[test]
fn fast_float_conversions_round_like_the_original() {
    assert_eq!(cache::fast_pos_and_neg(63.5), 64);
    assert_eq!(cache::fast_pos_and_neg(-63.5), -64);
    assert_eq!(cache::fast_positive(254.9), 255);
}

#[test]
fn cache_rejects_compressed_non_float_arrays() {
    let (mut buffer, _) = written();
    // SAFETY: the pointer and size describe the buffer's live contents.
    let mut bytes =
        unsafe { std::slice::from_raw_parts(buffer.data_ptr(), buffer.size()) }.to_vec();
    // Normals: kind 0, format 0, prog var, elem_num 3, compression 2.
    let at = bytes
        .windows(12)
        .position(|w| w == [255, 255, 255, 255, 3, 0, 0, 0, 2, 0, 0, 0])
        .expect("normals array header");
    bytes[at - 2] = 2;
    buffer.assign(&bytes);
    let mut rec = Recorder::default();
    let options = Options {
        flags: 0,
        log_cache: false,
        file: b"f.map",
    };
    // SAFETY: `buffer` is live and not otherwise borrowed.
    unsafe { read_cache(&raw mut buffer, &mut rec, &options) };
    assert!(rec.cache_meshes.is_empty());
    assert!(
        rec.events
            .iter()
            .any(|e| e.contains("Compressed vertex array is not float")),
        "{:?}",
        rec.events
    );
}

#[test]
fn entities_get_transforms_and_skip_dynamic_areas() {
    let xml = r#"<MapData><MapContents><Entities>
<Entity Name="e" Filename="e.ent" WorldPos="1 2 3" Rotation="0.5 0 0"/>
<Area Name="u" AreaType="Unknown"/><Area Name="s" AreaType="Static"/><Area Name="d" AreaType="Script"/>
</Entities></MapContents></MapData>"#;
    let rot = crate::math::matrix_rotate(crate::math::v3(0.5, 0.0, 0.0), 0).m[1];
    let entity = |skip: bool| {
        format!(
            "entity e 0 true e.ent None {skip} {:?}",
            [rot[0], rot[1], rot[2], 2.0]
        )
    };
    let entities = |events: Vec<String>| -> Vec<String> {
        events
            .into_iter()
            .filter(|e| e.starts_with("entity") || e.starts_with("area"))
            .collect()
    };
    assert_eq!(
        entities(parse(xml, 0, true).1),
        [
            entity(false),
            "area s Static false".into(),
            "area d Script false".into()
        ]
    );
    assert_eq!(
        entities(parse(xml, FLAG_NO_DYNAMIC_GAME_ENTITIES, true).1),
        [entity(true), "area s Static false".into()]
    );
}
