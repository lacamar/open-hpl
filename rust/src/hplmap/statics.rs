use super::abi::Str;
use crate::ffi::{slice, slice_mut};
use crate::scene::boxtree_dyn::{Handle, Host};

#[repr(C)]
pub struct BoxTreeParams {
    pub(super) min_leaf_objects: i32,
    min_side_length: f32,
    pub(super) max_side_length: f32,
    max_intersection_amount: f32,
    max_volume_calc_objects: i32,
    min_force_intersection_relative_size: f32,
}

pub(super) const STATIC_BOX_TREE: BoxTreeParams = BoxTreeParams {
    min_leaf_objects: 200,
    min_side_length: 3.0,
    max_side_length: 30.0,
    max_intersection_amount: 0.03,
    max_volume_calc_objects: 400,
    min_force_intersection_relative_size: 0.8,
};

pub(super) fn visit_leaves(host: &mut impl Host, node: Handle, leaf: &mut impl FnMut(Handle)) {
    let mut children = Vec::new();
    host.children(node, &mut children);
    for child in children {
        visit_leaves(host, child, leaf);
    }
    if host.object_count(node) > 0 {
        leaf(node);
    }
}

#[repr(C)]
pub struct SubMeshIn {
    name: Str,
    has_solid_collider: bool,
    one_sided_reflector: bool,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SubMeshFlags {
    keep: bool,
    collides: bool,
    char_collider: bool,
    combine: bool,
    visible: bool,
}

struct SubMesh<'a> {
    name: &'a [u8],
    has_solid_collider: bool,
    one_sided_reflector: bool,
}

const STATIC: u32 = 0;
const PLANE: u32 = 1;
const COLLIDER: &[u8] = b"_collider";
const CHAR_COLLIDER: &[u8] = b"_charcollider";

fn submesh_flags(source: u32, collides: bool, subs: &[SubMesh]) -> Vec<SubMeshFlags> {
    let has_collider_mesh = collides && subs.iter().any(|s| s.name.starts_with(COLLIDER));
    let visible_only = SubMeshFlags {
        keep: true,
        visible: true,
        ..SubMeshFlags::default()
    };
    subs.iter()
        .map(|s| {
            let combine = !s.one_sided_reflector;
            match source {
                STATIC => {
                    let collider_mesh = s.name.starts_with(COLLIDER);
                    let char_collider = !collider_mesh && s.name.starts_with(CHAR_COLLIDER);
                    let shape_mesh = collider_mesh || char_collider;
                    SubMeshFlags {
                        keep: collides || !shape_mesh,
                        collides: shape_mesh
                            || (collides && !s.has_solid_collider && !has_collider_mesh),
                        char_collider,
                        combine,
                        visible: !shape_mesh,
                    }
                }
                PLANE => SubMeshFlags {
                    collides,
                    combine,
                    ..visible_only
                },
                _ => visible_only,
            }
        })
        .collect()
}

#[unsafe(no_mangle)]
unsafe extern "C" fn ohpl_map_submesh_flags(
    source: u32,
    collides: bool,
    subs: *const SubMeshIn,
    n: usize,
    out: *mut SubMeshFlags,
) {
    let subs: Vec<SubMesh> = unsafe { slice(subs, n) }
        .iter()
        .map(|s| SubMesh {
            name: unsafe { s.name.bytes() },
            has_solid_collider: s.has_solid_collider,
            one_sided_reflector: s.one_sided_reflector,
        })
        .collect();
    unsafe { slice_mut(out, n) }.copy_from_slice(&submesh_flags(source, collides, &subs));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(f: &SubMeshFlags) -> String {
        [
            (f.keep, 'k'),
            (f.collides, 'c'),
            (f.char_collider, 'h'),
            (f.combine, 'b'),
            (f.visible, 'v'),
        ]
        .iter()
        .map(|&(on, c)| if on { c } else { '.' })
        .collect()
    }

    fn run(source: u32, collides: bool, subs: &[(&str, bool, bool)]) -> Vec<String> {
        let names: Vec<SubMeshIn> = subs
            .iter()
            .map(|&(name, solid, reflector)| SubMeshIn {
                name: Str::new(name.as_bytes()),
                has_solid_collider: solid,
                one_sided_reflector: reflector,
            })
            .collect();
        let mut out = vec![SubMeshFlags::default(); subs.len()];
        unsafe {
            ohpl_map_submesh_flags(
                source,
                collides,
                names.as_ptr(),
                subs.len(),
                out.as_mut_ptr(),
            )
        };
        out.iter().map(code).collect()
    }

    #[test]
    fn static_mesh_collides_unless_it_has_solid_collider_shapes() {
        let subs = [
            ("wall", false, false),
            ("door", true, false),
            ("glass", false, true),
        ];
        assert_eq!(run(STATIC, true, &subs), ["kc.bv", "k..bv", "kc..v"]);
    }

    #[test]
    fn static_collider_mesh_disables_other_mesh_colliders() {
        let subs = [
            ("wall", false, false),
            ("_collider_a", true, false),
            ("_charcollider", false, false),
        ];
        assert_eq!(run(STATIC, true, &subs), ["k..bv", "kc.b.", "kchb."]);
    }

    #[test]
    fn static_char_collider_mesh_keeps_mesh_colliders() {
        let subs = [
            ("wall", false, false),
            ("_charcollider_x", false, false),
            ("_coll", false, false),
        ];
        assert_eq!(run(STATIC, true, &subs), ["kc.bv", "kchb.", "kc.bv"]);
    }

    #[test]
    fn static_without_collision_drops_shape_meshes() {
        let subs = [
            ("wall", false, false),
            ("_collider", false, false),
            ("_charcollider", false, false),
            ("_x", true, false),
        ];
        assert_eq!(
            run(STATIC, false, &subs),
            ["k..bv", ".c.b.", ".chb.", "k..bv"]
        );
    }

    #[test]
    fn plane_follows_collides_and_reflector() {
        let subs = [("_collider", true, true), ("p", false, false)];
        assert_eq!(run(PLANE, true, &subs), ["kc..v", "kc.bv"]);
        assert_eq!(run(PLANE, false, &subs), ["k...v", "k..bv"]);
    }

    #[test]
    fn decal_is_visible_only() {
        assert_eq!(run(2, true, &[("_collider", true, false)]), ["k...v"]);
    }
}
