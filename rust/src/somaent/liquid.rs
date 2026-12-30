use super::actions::script_call;
use super::driver::{Arg, Text};
use super::geom::{self, Obb};
use super::interaction::{P, bodies_of, call_map, entities, entity_boxes, map_of, shape_boxes};
use super::names::Names;
use super::natives::{core_at, host};
use super::s3::{OhplS3LiquidBodyIn, liquid_body_plan};
use crate::backend::newton::body::{ohpl_ntb_set_max_angular, ohpl_ntb_set_max_linear};
use crate::engine_api::body::Body;
use crate::math::{Planef, add3, mul3, sub3, translation, v3};
use crate::resources::vars::Vars;
use crate::types::{Color, Matrixf, Vector3f};

pub const TYPE_LIQUID_AREA: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct GridVert {
    pub x: f32,
    pub z: f32,
    pub u: f32,
    pub v: f32,
}

#[repr(C)]
pub struct Fog {
    pub size: Vector3f,
    pub color: Color,
    pub start: f32,
    pub end: f32,
    pub falloff: f32,
    pub brightness: f32,
    pub underwater: bool,
    pub skybox: bool,
}

pub(super) type PushImpact = unsafe extern "C" fn(P, Text, Text);
pub(super) type PushBody = unsafe extern "C" fn(P, usize);

fn vars_of<'a>(ent: P) -> &'a Vars {
    unsafe { crate::resources::vars::vars((host().vars)(ent, true)) }
}

fn name_of(ent: P) -> Vec<u8> {
    let names: &Names = unsafe { &*(host().names)(ent) };
    names.name().to_vec()
}

fn string<'a>(vars: &'a Vars, name: &str, default: &'a str) -> &'a [u8] {
    vars.get(name.as_bytes()).unwrap_or(default.as_bytes())
}

fn float(vars: &Vars, name: &str, default: f32) -> f32 {
    vars.get_float(name.as_bytes(), default)
}

fn flag(vars: &Vars, name: &str) -> bool {
    vars.get_bool(name.as_bytes(), false)
}

pub(super) fn grid(size: (f32, f32), cell: f32, tile: f32) -> (Vec<GridVert>, i32, i32) {
    let cells = |len: f32| {
        if cell > 0.0 {
            (len / cell + 0.99) as i32
        } else {
            1
        }
    };
    let (nx, nz) = (cells(size.0), cells(size.1));
    let step = if cell > 0.0 { (cell, cell) } else { size };
    let mut verts = Vec::new();
    for z in 0..=nz {
        for x in 0..=nx {
            let (px, pz) = (
                (x as f32 * step.0).min(size.0),
                (z as f32 * step.1).min(size.1),
            );
            verts.push(GridVert {
                x: px - size.0 * 0.5,
                z: pz - size.1 * 0.5,
                u: px / tile,
                v: pz / tile,
            });
        }
    }
    (verts, nx, nz)
}

pub(super) fn grid_indices(nx: i32, nz: i32, lower: bool) -> Vec<i32> {
    let mut out = Vec::new();
    for z in 0..nz {
        for x in 0..nx {
            let a = z * (nx + 1) + x;
            let b = a + nx + 1;
            for mut tri in [[a, a + 1, b], [b, a + 1, b + 1]] {
                if lower {
                    tri.reverse();
                }
                out.extend(tri);
            }
        }
    }
    out
}

fn create_mesh(ent: P, vars: &Vars) -> Option<P> {
    let (upper, lower) = (
        string(vars, "UpperMaterial", ""),
        string(vars, "LowerMaterial", ""),
    );
    if upper.is_empty() || lower.is_empty() {
        return None;
    }
    let size = core_at(ent).mvSize;
    let (verts, nx, nz) = grid(
        (size.x, size.z),
        float(vars, "GridSize", 0.0),
        float(vars, "TextureTileSize", 1.0),
    );
    let name = name_of(ent);
    let mut surface = name.clone();
    surface.extend_from_slice(b"_surface");
    let h = host();
    let mesh = unsafe { (h.mesh_new)(Text::new(&surface)) };
    for (sub, material, normal_y) in [("Upper", upper, 1.0), ("Lower", lower, -1.0)] {
        let indices = grid_indices(nx, nz, normal_y < 0.0);
        unsafe {
            (h.mesh_add_grid)(
                mesh,
                Text::new(sub.as_bytes()),
                Text::new(material),
                normal_y,
                verts.as_ptr(),
                verts.len(),
                indices.as_ptr(),
                indices.len(),
            );
        }
    }
    Some(mesh)
}

pub(super) unsafe extern "C" fn create_liquid(ent: P, world: P) {
    let vars = vars_of(ent);
    let h = host();
    let name = name_of(ent);
    let mesh = create_mesh(ent, vars);
    let core = core_at(ent);
    if let Some(mesh) = mesh {
        core.mpLiquidMesh = unsafe { (h.mesh_entity)(world, Text::new(&name), mesh) };
    }
    let mut color = [1.0; 4];
    vars.get_floats(b"FogColor", &mut color);
    let fog = Fog {
        size: core.mvSize,
        color: Color {
            r: color[0],
            g: color[1],
            b: color[2],
            a: color[3],
        },
        start: float(vars, "FogStart", 0.0),
        end: float(vars, "FogEnd", 2.0),
        falloff: float(vars, "FogFalloffExp", 1.0),
        brightness: float(vars, "FogBrightness", 1.0),
        underwater: flag(vars, "FogUnderwater"),
        skybox: flag(vars, "FogSkybox"),
    };
    let mut fog_name = name;
    fog_name.extend_from_slice(b"_FogArea");
    core.mpLiquidFog = unsafe { (h.fog_new)(world, Text::new(&fog_name), &fog) };
    core.m_mtxLiquidPlaced = Matrixf::default();
    unsafe { place_liquid(ent) };
}

pub(super) unsafe extern "C" fn place_liquid(ent: P) {
    let h = host();
    let mut m = Matrixf::default();
    unsafe { (h.get_matrix)(ent, &mut m) };
    let core = core_at(ent);
    if m == core.m_mtxLiquidPlaced {
        return;
    }
    core.m_mtxLiquidPlaced = m;
    let position = add3(translation(&m), v3(0.0, core.mvSize.y * 0.5, 0.0));
    let fog_visible = core.mbActive && flag(vars_of(ent), "UseFog");
    unsafe {
        (h.place_liquid)(
            core.mpLiquidMesh,
            core.mpLiquidFog,
            &geom::rotation(&m),
            &m,
            &position,
            core.mbActive,
            fog_visible,
        );
    }
}

fn own_boxes(ent: P) -> Option<Obb> {
    entity_boxes(ent, true).first().copied()
}

pub(super) extern "C" fn liquid_surface_of_player(map: usize) -> f32 {
    let mut surface = -100000.0f32;
    if map == 0 {
        return surface;
    }
    for (ent, core, _) in entities(map) {
        let core = unsafe { &*core };
        if core.meType != TYPE_LIQUID_AREA || !core.mbPlayerInLiquid {
            continue;
        }
        if let Some(b) = own_boxes(ent as P) {
            surface = surface.max(geom::liquid_surface(&b));
        }
    }
    surface
}

unsafe extern "C" fn push_impact(user: P, particles: Text, sound: Text) {
    let out = unsafe { &mut *user.cast::<(Vec<u8>, Vec<u8>)>() };
    unsafe {
        out.0 = crate::string_ffi::units(particles.p, particles.n).to_vec();
        out.1 = crate::string_ffi::units(sound.p, sound.n).to_vec();
    }
}

fn splash(ent: P, body: Body, velocity: Vector3f, surface_y: f32) {
    let h = host();
    let map = map_of(ent);
    let material = string(vars_of(ent), "PhysicsMaterial", "Default");
    let speed = crate::math::len3(velocity);
    let mut names = (Vec::new(), Vec::new());
    unsafe {
        (h.impact)(
            map,
            Text::new(material),
            speed,
            push_impact,
            (&raw mut names).cast(),
        );
    }
    let mut at = crate::math::IDENTITY;
    let mut pos = body.centre_of_mass_local();
    pos.y = surface_y + 0.01;
    geom::set_translation(&mut at, pos);
    let name = Text::new(b"Splash");
    if !names.0.is_empty() {
        unsafe { (h.play_particles)(map, name, Text::new(&names.0), &at) };
    }
    if !names.1.is_empty() {
        unsafe { (h.play_sound)(map, name, Text::new(&names.1), &at) };
    }
}

fn liquid_player(ent: P, area: &Obb, surface_y: f32, dt: f32) {
    let h = host();
    let (mut centre, mut size) = (Vector3f::default(), Vector3f::default());
    if !unsafe { (h.player_box)(&mut centre, &mut size) } {
        return;
    }
    let half = mul3(size, 0.5);
    let player = geom::aabb_to_obb(sub3(centre, half), add3(centre, half));
    let inside = geom::obb_overlap(area, &player);
    if inside && !core_at(ent).mbPlayerInLiquid {
        let mut velocity = Vector3f::default();
        let body = unsafe { (h.player_motion)(dt, &mut velocity) };
        if body != 0 {
            splash(ent, unsafe { Body::from_entity(body) }, velocity, surface_y);
        }
    }
    core_at(ent).mbPlayerInLiquid = inside;
}

struct Surface<'a> {
    area: &'a Obb,
    ext: Vector3f,
    y: f32,
    moved: bool,
    time: f32,
    camera: Option<Vector3f>,
}

fn owner_interacted(map: usize, body: usize) -> bool {
    entities(map)
        .iter()
        .rev()
        .find(|e| bodies_of(e.0 as P).contains(&body))
        .is_some_and(|e| unsafe { &*e.1 }.mbInteractedWith)
}

fn plane_at(y: f32) -> Planef {
    Planef {
        a: 0.0,
        b: 1.0,
        c: 0.0,
        d: -y,
    }
}

fn liquid_body(ent: P, map: usize, body: usize, s: &Surface) {
    let h = host();
    let handle = unsafe { Body::from_entity(body) };
    let mut input = OhplS3LiquidBodyIn {
        collide: handle.collide(),
        active: handle.active(),
        has_mass: handle.mass() != 0.0,
        is_character: handle.is_character(),
        ..OhplS3LiquidBodyIn::default()
    };
    if liquid_body_plan(&input).skip {
        return;
    }
    let mut shapes = Vec::new();
    let shape = unsafe { (h.body_shape)(body) };
    shape_boxes(shape, &handle.local_matrix(), &mut shapes);
    input.inside = shapes.iter().any(|b| geom::obb_overlap(s.area, b));
    input.no_gravity_underwater = handle.state().no_gravity_underwater;
    if input.no_gravity_underwater {
        input.owner_interacted = owner_interacted(map, body);
        let (mut min, mut max) = (Vector3f::default(), Vector3f::default());
        unsafe { (h.body_bounds)(body, &mut min, &mut max) };
        input.body_max_y = max.y;
        input.center_y = s.area.center.y;
        input.ext_y = s.ext.y;
    }
    input.buoyancy_active = handle.buoyancy_active();
    let vars = vars_of(ent);
    let reach = float(vars, "MaxWaveDistance", 25.0);
    input.waves_near = flag(vars, "HasWaves")
        && s.camera.is_some_and(|c| {
            let d = sub3(handle.local_position(), c);
            crate::math::dot3(d, d) < reach * reach
        });
    input.surface_moved = s.moved;
    let p = liquid_body_plan(&input);
    let arg = [Arg::address(body as P)];
    if p.exit_callback {
        script_call(
            ent,
            "void OnBodyExitLiquid(iPhysicsBody@)",
            &arg,
            std::ptr::null_mut(),
        );
    }
    if p.buoyancy_off {
        handle.set_buoyancy_active(false);
    }
    if p.underwater >= 0 {
        handle.state().is_underwater = p.underwater != 0;
    }
    if p.gravity >= 0 {
        handle.set_gravity(p.gravity != 0);
    }
    if p.max_speed > 0.0 {
        ohpl_ntb_set_max_linear(handle.state().rust, p.max_speed);
        ohpl_ntb_set_max_angular(handle.state().rust, p.max_speed);
    }
    if p.init_buoyancy {
        handle.set_buoyancy_surface(plane_at(s.y));
        handle.set_buoyancy_density(float(vars, "Density", 0.0));
        handle.set_buoyancy_linear_viscosity(float(vars, "LinearViscosity", 0.0));
        handle.set_buoyancy_angular_viscosity(float(vars, "AngularViscosity", 0.0));
        splash(ent, handle, handle.linear_velocity(), s.y);
        handle.set_buoyancy_active(true);
        handle.enable();
        script_call(
            ent,
            "void OnBodyEnterLiquid(iPhysicsBody@)",
            &arg,
            std::ptr::null_mut(),
        );
    }
    if p.wave_surface {
        let c = handle.centre_of_mass_local();
        let height = geom::liquid_wave_height(
            s.y,
            float(vars, "WaveAmp", 0.0),
            float(vars, "WaveFreq", 0.0),
            s.time,
            c.x,
            c.z,
        );
        handle.set_buoyancy_surface(plane_at(height));
        handle.enable();
    } else if p.reset_surface {
        handle.set_buoyancy_surface(plane_at(s.y));
        handle.enable();
    }
}

unsafe extern "C" fn push_body(user: P, body: usize) {
    unsafe { &mut *user.cast::<Vec<usize>>() }.push(body);
}

fn liquid_buoyancy(ent: P, s: &mut Surface) {
    let map = map_of(ent);
    if map == 0 {
        return;
    }
    let (min, max) = (sub3(s.area.center, s.ext), add3(s.area.center, s.ext));
    let mut bodies: Vec<usize> = Vec::new();
    if !unsafe { (host().bodies_in_box)(map, &min, &max, push_body, (&raw mut bodies).cast()) } {
        return;
    }
    for body in bodies {
        liquid_body(ent, map, body, s);
    }
}

pub(super) fn camera() -> Option<(Vector3f, Vector3f)> {
    let (mut pos, mut forward) = (Vector3f::default(), Vector3f::default());
    unsafe { (host().player_camera)(&mut pos, &mut forward) }.then_some((pos, forward))
}

fn camera_liquid_changed(ent: P, inside: bool) {
    let h = host();
    core_at(ent).mbCameraInLiquid = inside;
    unsafe { (h.underwater)(inside) };
    let callback = string(vars_of(ent), "CameraCollideCallback", "");
    let map = map_of(ent);
    if !callback.is_empty() && map != 0 {
        let decl = format!("void {}(int)", String::from_utf8_lossy(callback));
        call_map(map, &decl, &[Arg::int(if inside { 1 } else { -1 })]);
    }
    let method = if inside {
        "void OnCameraEnter()"
    } else {
        "void OnCameraExit()"
    };
    script_call(ent, method, &[], std::ptr::null_mut());
}

pub(super) unsafe extern "C" fn update_liquid(ent: P, dt: f32, step: f32) {
    unsafe { place_liquid(ent) };
    let camera = camera();
    let Some(area) = own_boxes(ent) else {
        return;
    };
    if dt >= step * 0.8 {
        let y = geom::liquid_surface(&area);
        let core = core_at(ent);
        core.mfLiquidTime += dt;
        let mut surface = Surface {
            area: &area,
            ext: geom::liquid_extent(&area),
            y,
            moved: y != core.mfLiquidSurfaceY,
            time: core.mfLiquidTime,
            camera: camera.map(|c| c.0),
        };
        liquid_buoyancy(ent, &mut surface);
        liquid_player(ent, &area, y, dt);
        core_at(ent).mfLiquidSurfaceY = y;
    }
    let inside = camera.is_some_and(|c| geom::point_in_obb(&area, c.0));
    if inside != core_at(ent).mbCameraInLiquid {
        camera_liquid_changed(ent, inside);
    }
}
