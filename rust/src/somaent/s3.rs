//! S3: script object-id registry (`SomaObjectID`/`SomaObjectFromID`) and the per-body liquid plan.

use super::geom::liquid_body_under;
use std::collections::BTreeMap;

const FOREIGN: u8 = 0xfe;
const JOINT: &[u8] = b"iPhysicsJoint";

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct OhplS3Id {
    pub a: u8,
    pub b: i32,
    pub c: i32,
}

#[derive(Clone, Default)]
struct Entry {
    obj: usize,
    ty: Vec<u8>,
    creation: i32,
}

/// Object queries only the C++ side can answer.
pub trait IdHost {
    fn alive(&mut self, obj: usize, ty: &[u8], creation: i32) -> bool;
    fn creation_id(&mut self, obj: usize) -> i32;
    /// `CastEntity3D(obj, ty)`, as a pointer (0 when not that class).
    fn cast_entity(&mut self, obj: usize, ty: &[u8]) -> usize;
    fn cast_joint(&mut self, obj: usize, ty: &[u8]) -> usize;
}

fn is_entity3d(ty: &[u8]) -> bool {
    !ty.starts_with(JOINT) && ty != b"iCharacterBody"
}

pub struct Ids {
    by_obj: BTreeMap<usize, OhplS3Id>,
    by_id: BTreeMap<i32, Entry>,
    next: i32,
}

impl Ids {
    pub fn new(seed: i32) -> Self {
        Self {
            by_obj: BTreeMap::new(),
            by_id: BTreeMap::new(),
            next: seed,
        }
    }

    pub fn clear(&mut self) {
        self.by_obj.clear();
        self.by_id.clear();
    }

    pub fn register_bodies(&mut self, bodies: &[usize]) {
        let mut l = 0i32;
        for &b in bodies {
            l = l.wrapping_sub(1);
            let id = OhplS3Id {
                a: FOREIGN,
                b: l,
                c: 0,
            };
            self.by_obj.insert(b, id);
            self.by_id.insert(
                id.b,
                Entry {
                    obj: b,
                    ty: b"iPhysicsBody".to_vec(),
                    creation: 0,
                },
            );
        }
    }

    pub fn object_id(&mut self, h: &mut dyn IdHost, obj: usize, ty: &[u8]) -> OhplS3Id {
        if obj == 0 {
            return OhplS3Id::default();
        }
        if let Some(&id) = self.by_obj.get(&obj) {
            // operator[] on a missing key inserts a default entry
            let e = self.by_id.entry(id.b).or_default().clone();
            let e3d = is_entity3d(ty);
            if h.alive(e.obj, &e.ty, e.creation)
                && is_entity3d(&e.ty) == e3d
                && (e.ty == ty || !e3d || h.cast_entity(obj, &e.ty) != 0)
            {
                return id;
            }
            self.by_id.remove(&id.b);
        }
        let id = OhplS3Id {
            a: FOREIGN,
            b: self.next,
            c: 0,
        };
        self.next = self.next.wrapping_add(1);
        let creation = if ty == b"cSoundEntity" {
            h.creation_id(obj)
        } else {
            0
        };
        self.by_obj.insert(obj, id);
        self.by_id.insert(
            id.b,
            Entry {
                obj,
                ty: ty.to_vec(),
                creation,
            },
        );
        id
    }

    pub fn object_from_id(&mut self, h: &mut dyn IdHost, id: OhplS3Id, ty: &[u8]) -> usize {
        if id.a != FOREIGN {
            return 0;
        }
        let Some(e) = self.by_id.get(&id.b).cloned() else {
            return 0;
        };
        if !h.alive(e.obj, &e.ty, e.creation) {
            return 0;
        }
        if e.ty == ty {
            return e.obj;
        }
        if is_entity3d(&e.ty) && is_entity3d(ty) {
            if e.ty != b"iEntity3D" && e.ty != b"iLight" {
                let ok = ty == b"iEntity3D" || (ty == b"iLight" && e.ty.starts_with(b"cLight"));
                return if ok { e.obj } else { 0 };
            }
            return h.cast_entity(e.obj, ty);
        }
        if ty == JOINT && e.ty.starts_with(JOINT) {
            return e.obj;
        }
        if ty.starts_with(JOINT) && e.ty == JOINT {
            return h.cast_joint(e.obj, ty);
        }
        0
    }
}

// ---- liquid body plan (`LiquidBuoyancy` per-body decisions) ----

pub const NONE: i8 = -1;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct OhplS3LiquidBodyIn {
    pub collide: bool,
    pub active: bool,
    pub has_mass: bool,
    pub is_character: bool,
    pub inside: bool,
    pub no_gravity_underwater: bool,
    pub buoyancy_active: bool,
    pub owner_interacted: bool,
    pub waves_near: bool,
    pub surface_moved: bool,
    pub body_max_y: f32,
    pub center_y: f32,
    pub ext_y: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OhplS3LiquidBodyPlan {
    pub skip: bool,
    pub exit_callback: bool,
    pub buoyancy_off: bool,
    pub init_buoyancy: bool,
    pub wave_surface: bool,
    pub reset_surface: bool,
    /// -1 leave, 0/1 set.
    pub underwater: i8,
    pub gravity: i8,
    /// 0 leaves the speed caps.
    pub max_speed: f32,
}

pub fn liquid_body_plan(i: &OhplS3LiquidBodyIn) -> OhplS3LiquidBodyPlan {
    let mut p = OhplS3LiquidBodyPlan {
        skip: false,
        exit_callback: false,
        buoyancy_off: false,
        init_buoyancy: false,
        wave_surface: false,
        reset_surface: false,
        underwater: NONE,
        gravity: NONE,
        max_speed: 0.0,
    };
    if !i.collide || !i.active || !i.has_mass || i.is_character {
        p.skip = true;
        return p;
    }
    if !i.inside {
        p.exit_callback = i.buoyancy_active;
        p.buoyancy_off = true;
        if i.no_gravity_underwater {
            p.underwater = 0;
            if !i.owner_interacted {
                p.gravity = 1;
            }
            p.max_speed = 20.0;
        }
        return p;
    }
    if i.no_gravity_underwater {
        let under = liquid_body_under(i.body_max_y, i.center_y, i.ext_y);
        if !i.owner_interacted {
            p.gravity = i8::from(!under);
        }
        p.underwater = i8::from(under);
        p.max_speed = if under { 1.0 } else { 20.0 };
    }
    p.init_buoyancy = !i.buoyancy_active;
    if i.waves_near {
        p.wave_surface = true;
    } else {
        p.reset_surface = i.surface_moved;
    }
    p
}

// ---- C ABI (mirrored in soma/src/game/RustSomaEntS3.h) ----

/// # Safety
/// Pointers valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_s3_liquid_body_plan(
    i: *const OhplS3LiquidBodyIn,
    out: *mut OhplS3LiquidBodyPlan,
) {
    // SAFETY: caller contract.
    if let (Some(i), Some(o)) = (unsafe { i.as_ref() }, unsafe { out.as_mut() }) {
        *o = liquid_body_plan(i);
    }
}
