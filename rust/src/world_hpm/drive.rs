use super::abi;
use super::h4_plan::{self as plan, FinishStep};
use crate::ffi::slice;
use crate::types::{Matrixf, Vector3f};
use std::ffi::{CString, c_void};

pub(crate) trait Host {
    fn create_mesh(&mut self, file: abi::Cstr) -> *mut c_void;
    fn sub_mesh_bounds(&mut self, mesh: *mut c_void, sub: i32) -> Option<(Vector3f, Vector3f)>;
    fn detail_entity(&mut self, name: &CString, file: abi::Cstr, mesh: *mut c_void, mtx: &Matrixf);
    fn finish_step(&mut self, step: FinishStep);
}

fn v3([x, y, z]: [f32; 3]) -> Vector3f {
    Vector3f { x, y, z }
}

pub(crate) fn detail_meshes(h: &mut impl Host, d: &abi::DetailMeshes) -> i32 {
    let n = usize::try_from(d.num).unwrap_or(0);
    let (rot, pos, radii) = unsafe {
        (
            slice(d.rotations, n * 4),
            slice(d.positions, n * 3),
            slice(d.radii, d.num_radii),
        )
    };
    let mut mesh_radius = 0.0;
    for (i, (q, p)) in rot
        .as_chunks::<4>()
        .0
        .iter()
        .zip(pos.as_chunks::<3>().0)
        .enumerate()
    {
        let mesh = h.create_mesh(d.file);
        if mesh.is_null() {
            return i as i32;
        }
        if mesh_radius == 0.0 {
            let bounds: Vec<_> = (0..).map_while(|j| h.sub_mesh_bounds(mesh, j)).collect();
            mesh_radius = plan::detail_mesh_radius(&bounds);
        }
        let scale = plan::detail_scale(radii.get(i).copied(), mesh_radius);
        let name = format!("DetailMesh_{}", d.first_index.wrapping_add(i as i32));
        let mtx = plan::detail_matrix(*q, v3(*p), scale);
        h.detail_entity(&CString::new(name).unwrap_or_default(), d.file, mesh, &mtx);
    }
    d.num
}

pub(crate) fn finish(h: &mut impl Host, no_mesh_combine: bool) {
    for step in plan::finish_steps(no_mesh_combine) {
        h.finish_step(step);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Fake(usize, Vec<i32>, Vec<(String, Matrixf)>, Vec<FinishStep>);

    impl Host for Fake {
        fn create_mesh(&mut self, _: abi::Cstr) -> *mut c_void {
            self.0 += 1;
            [std::ptr::dangling_mut(), std::ptr::null_mut()][usize::from(self.0 > 2)]
        }
        fn sub_mesh_bounds(&mut self, _: *mut c_void, sub: i32) -> Option<(Vector3f, Vector3f)> {
            self.1.push(sub);
            (sub < 2).then(|| (v3([-1.0, -2.0, -1.0]), v3([1.0, 2.0, 1.0])))
        }
        fn detail_entity(&mut self, name: &CString, _: abi::Cstr, _: *mut c_void, mtx: &Matrixf) {
            self.2.push((name.to_str().unwrap().to_owned(), *mtx));
        }
        fn finish_step(&mut self, step: FinishStep) {
            self.3.push(step);
        }
    }

    #[test]
    fn host_calls_follow_the_plans() {
        let rot = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
        let pos = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let d = abi::DetailMeshes {
            file: c"m.dae".as_ptr(),
            num: 3,
            first_index: 7,
            positions: pos.as_ptr(),
            rotations: rot.as_ptr(),
            radii: [4.0].as_ptr(),
            num_radii: 1,
        };
        let mut h = Fake::default();
        assert_eq!(detail_meshes(&mut h, &d), 2);
        assert_eq!(h.1, [0, 1, 2]);
        let r = plan::detail_mesh_radius(&[(v3([-1.0, -2.0, -1.0]), v3([1.0, 2.0, 1.0])); 2]);
        let m0 = plan::detail_matrix([1.0, 0.0, 0.0, 0.0], v3([1.0, 2.0, 3.0]), 4.0 / r);
        let m1 = plan::detail_matrix([0.0, 1.0, 0.0, 0.0], v3([4.0, 5.0, 6.0]), 1.0);
        assert_eq!(
            h.2,
            [("DetailMesh_7".into(), m0), ("DetailMesh_8".into(), m1)]
        );
        finish(&mut h, true);
        assert_eq!(h.3, plan::finish_steps(true));
    }
}
