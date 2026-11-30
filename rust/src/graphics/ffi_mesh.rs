//! C ABI for `graphics/`, mirrored in `HPL2/core/include/graphics/RustMesh.h`.

use super::meshgen::{self, MeshData, PlaneError};
use crate::types::{Vector2f, Vector3f};

/// Array views the C++ side reads (it declares only these fields); the arrays are owned by the
/// trailing `data` and freed with `ohpl_meshgen_free`.
#[repr(C)]
pub struct OhplMeshData {
    positions: *const Vector3f,
    normals: *const Vector3f,
    texcoords: *const Vector3f,
    vertex_count: u32,
    indices: *const u32,
    index_count: u32,
    data: MeshData,
}

fn leak(data: MeshData) -> *mut OhplMeshData {
    let mut m = Box::new(OhplMeshData {
        positions: std::ptr::null(),
        normals: std::ptr::null(),
        texcoords: std::ptr::null(),
        vertex_count: data.positions.len() as u32,
        indices: std::ptr::null(),
        index_count: data.indices.len() as u32,
        data,
    });
    m.positions = m.data.positions.as_ptr();
    m.normals = m.data.normals.as_ptr();
    m.texcoords = m.data.texcoords.as_ptr();
    m.indices = m.data.indices.as_ptr();
    Box::into_raw(m)
}

fn slice_of<'a, T>(p: *const T, n: usize) -> &'a [T] {
    unsafe { crate::ffi::slice(p, n) }
}

/// # Safety
/// `size` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_meshgen_box(size: *const Vector3f) -> *mut OhplMeshData {
    // SAFETY: caller contract.
    leak(meshgen::box_mesh(unsafe { *size }))
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_meshgen_sky_box(size: f32) -> *mut OhplMeshData {
    leak(meshgen::sky_box(size))
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_meshgen_sphere(
    radius: f32,
    sections: i32,
    slices: i32,
) -> *mut OhplMeshData {
    leak(meshgen::sphere(radius, sections, slices))
}

/// # Safety
/// `size` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_meshgen_cylinder(
    size: *const Vector2f,
    sections: i32,
) -> *mut OhplMeshData {
    // SAFETY: caller contract.
    leak(meshgen::cylinder(unsafe { *size }, sections))
}

/// # Safety
/// `size` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_meshgen_capsule(
    size: *const Vector2f,
    sections: i32,
    slices: i32,
) -> *mut OhplMeshData {
    // SAFETY: caller contract.
    leak(meshgen::capsule(unsafe { *size }, sections, slices))
}

/// # Safety
/// `size` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_meshgen_cone(
    size: *const Vector2f,
    sections: i32,
) -> *mut OhplMeshData {
    // SAFETY: caller contract.
    leak(meshgen::cone(unsafe { *size }, sections))
}

/// Returns 0 and a mesh in `out`, 1 for coincident corners, 2 for non-coplanar corners.
///
/// # Safety
/// `c1`, `c2` valid; `uv` points to 4 `Vector2f`; `out` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_meshgen_plane(
    c1: *const Vector3f,
    c2: *const Vector3f,
    uv: *const Vector2f,
    out: *mut *mut OhplMeshData,
) -> i32 {
    // SAFETY: caller contract.
    let (c1, c2, uv) = unsafe { (*c1, *c2, slice_of(uv, 4)) };
    let mut corners = [Vector2f::default(); 4];
    for (d, s) in corners.iter_mut().zip(uv) {
        *d = *s;
    }
    match meshgen::plane(c1, c2, corners) {
        Ok(m) => {
            // SAFETY: caller contract.
            unsafe { *out = leak(m) };
            0
        }
        Err(PlaneError::Coincident) => 1,
        Err(PlaneError::NotCoplanar) => 2,
    }
}

const ELEMENT_NORMAL: i32 = 0;
const ELEMENT_POSITION: i32 = 1;
const ELEMENT_COLOR0: i32 = 2;
const ELEMENT_TEXTURE0: i32 = 5;

pub(crate) fn fill_vertex_buffer(vb: u64, data: &MeshData, normals: bool) {
    use crate::backend::gl_res::vbdata_ffi::{
        ohpl_vb_add_color, ohpl_vb_add_index, ohpl_vb_add_vec3,
    };
    let normal = |i: usize| data.normals.get(i).copied().unwrap_or_default();
    for (i, (p, t)) in data.positions.iter().zip(&data.texcoords).enumerate() {
        ohpl_vb_add_vec3(vb, ELEMENT_POSITION, p.x, p.y, p.z);
        if normals {
            let n = normal(i);
            ohpl_vb_add_vec3(vb, ELEMENT_NORMAL, n.x, n.y, n.z);
        }
        ohpl_vb_add_color(vb, ELEMENT_COLOR0, 1.0, 1.0, 1.0, 1.0);
        ohpl_vb_add_vec3(vb, ELEMENT_TEXTURE0, t.x, t.y, t.z);
    }
    data.indices.iter().for_each(|&i| ohpl_vb_add_index(vb, i));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_meshgen_fill_free(vb: u64, m: *mut OhplMeshData, normals: bool) {
    if !m.is_null() {
        let m = unsafe { Box::from_raw(m) };
        fill_vertex_buffer(vb, &m.data, normals);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_meshgen_wireframe_into(dst: u64, src: u64) {
    use crate::backend::gl_res::vbdata_ffi::{
        ohpl_vb_index_num, ohpl_vb_indices, ohpl_vb_resize_indices,
    };
    let count = ohpl_vb_index_num(src) as usize;
    let lines = meshgen::wireframe_indices(slice_of(ohpl_vb_indices(src), count));
    ohpl_vb_resize_indices(dst, (count * 4) as i32);
    let out = ohpl_vb_indices(dst);
    if !out.is_null() {
        let n = lines.len().min(count * 4);
        unsafe { std::ptr::copy_nonoverlapping(lines.as_ptr(), out, n) };
    }
}
