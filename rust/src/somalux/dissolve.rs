use super::map_loop::{map_op, op};
use super::s5_input_ffi::Io;
use super::s5c_game::Ops;
use super::s9_map::with_map;
use crate::engine_api::mesh::Mesh;
use crate::luxmap::map::{dissolve_speed, dissolve_step};
use std::ffi::c_void;

const INSTANT_SPEED: f32 = 1000.0;

pub(super) struct Dissolve {
    mesh: usize,
    alpha: f32,
    speed: f32,
}

fn mesh_op(o: &dyn Ops, sub: i32, map: usize, mesh: usize, alpha: f32, suffix: &[u8]) -> usize {
    let mut io = Io::new();
    io.p[..2].copy_from_slice(&[map as *mut c_void, mesh as *mut c_void]);
    io.i[0] = sub;
    io.f[0] = alpha;
    io.s = suffix.as_ptr();
    io.n = suffix.len();
    o.go(op::MAP, io).1.p[1] as usize
}

pub(super) fn add(o: &dyn Ops, map: usize, mesh: usize, time: f32) {
    if mesh == 0 {
        return;
    }
    let clone = mesh_op(o, map_op::MESH_CLONE, map, mesh, 0.0, b"_Dissolve");
    if let (Some(new), Some(old)) = unsafe { (Mesh::from_entity(clone), Mesh::from_entity(mesh)) } {
        new.stop();
        new.freeze_pose_of(old);
    }
    push(map, clone, time);
}

pub(super) fn push(map: usize, mesh: usize, time: f32) {
    let speed = if time > 0.0 {
        dissolve_speed(time)
    } else {
        INSTANT_SPEED
    };
    with_map(map, |m| {
        m.dissolves.push(Dissolve {
            mesh,
            alpha: 1.0,
            speed,
        })
    });
}

pub(super) fn update(o: &dyn Ops, map: usize, dt: f32) {
    let faded: Vec<(usize, f32)> = with_map(map, |m| {
        for d in &mut m.dissolves {
            d.alpha = dissolve_step(d.alpha, d.speed, dt).0;
        }
        let faded = m.dissolves.iter().map(|d| (d.mesh, d.alpha)).collect();
        m.dissolves.retain(|d| d.alpha > 0.0);
        faded
    });
    for (mesh, alpha) in faded {
        mesh_op(o, map_op::MESH_COVERAGE, map, mesh, alpha, b"");
        if alpha > 0.0 {
            continue;
        }
        mesh_op(o, map_op::MESH_DESTROY, map, mesh, 0.0, b"");
    }
}

#[cfg(test)]
#[path = "dissolve_tests.rs"]
mod tests;
