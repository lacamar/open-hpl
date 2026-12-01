//! Golden values captured from the original gcc/aarch64 C++ build, compared bit-for-bit.

use super::geom::*;
use super::matrix::*;
use super::scalar::*;
use super::tangents::create_tri_tangent_vectors;
use std::f32::consts::TAU;

use super::{Matrixf, Planef, Quaternion, Rect2f, Rect2l, Vector3f, fma, plane_dist, v3};

fn bits(m: &Matrixf) -> [u32; 16] {
    let mut out = [0u32; 16];
    for (o, v) in out.iter_mut().zip(m.m.iter().flatten()) {
        *o = v.to_bits();
    }
    out
}

fn v3_bits(v: Vector3f) -> [u32; 3] {
    [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]
}

fn mat(v: [f32; 16]) -> Matrixf {
    Matrixf {
        m: [
            [v[0], v[1], v[2], v[3]],
            [v[4], v[5], v[6], v[7]],
            [v[8], v[9], v[10], v[11]],
            [v[12], v[13], v[14], v[15]],
        ],
    }
}

fn sample() -> (Matrixf, Matrixf) {
    let a = mat([
        0.3, -1.7, 2.9, 0.5, 1.1, 0.6, -0.4, 7.0, 2.2, 0.9, 1.3, -3.1, 0.0, 0.0, 0.0, 1.0,
    ]);
    (a, matrix_rotate(v3(0.4, -1.3, 2.1), 2))
}

#[test]
fn matrix_ops_match_cpp() {
    let (a, r) = sample();
    assert_eq!(
        bits(&matrix_inverse(&a)),
        [
            0x3eb03b5e, 0x3fba47bc, 0xbea3dd61, 0xc1359f8b, 0xbf328cfd, 0xbfe77f64, 0x3f7fd86f,
            0x4180dae8, 0xbdcc0eda, 0xbf9af9d3, 0x3f1e7442, 0x412719fb, 0x00000000, 0x00000000,
            0x80000000, 0x3f800000
        ]
    );
    assert_eq!(
        bits(&matrix_mul(&a, &r)),
        [
            0x3ff5397f, 0x3fd73443, 0x400d9161, 0x3f000000, 0x3dd6ed3b, 0xbfa7986c, 0x3d8b2b69,
            0x40e00000, 0x3ff9489f, 0xbfd4a8cd, 0x3f631668, 0xc0466666, 0, 0, 0, 0x3f800000
        ]
    );
    assert_eq!(
        bits(&r),
        [
            0x3e4162eb, 0xbf4b899c, 0x3f138cdd, 0, 0x3ed736be, 0xbeee13b1, 0xbf47773e, 0,
            0x3f6332ee, 0x3ec761d7, 0x3e7c4bc5, 0, 0, 0, 0, 0x3f800000
        ]
    );
    assert_eq!(
        bits(&perspective_projection(0.05, 100.0, 1.2, 1.7, false)),
        [
            0x3f5c1d3b, 0, 0, 0, 0, 0x3fbb18d9, 0, 0, 0, 0, 0xbf8020c9, 0xbdcce707, 0, 0,
            0xbf800000, 0
        ]
    );
    assert_eq!(
        v3_bits(matrix_mul_vec(&a, v3(1.5, -2.5, 0.7))),
        [0x40e75c29, 0x40dbd70a, 0xbf91eb84]
    );
    assert_eq!(
        v3_bits(matrix_euler_angle_distance(&a, &r)),
        [0x3f820479, 0xbf8239f5, 0xbed8764d]
    );
}

#[test]
fn quaternion_slerp_matches_cpp() {
    let (_, r) = sample();
    let q0 = matrix_to_quaternion(&matrix_rotate(v3(0.2, 0.3, 0.4), 0));
    let q1 = matrix_to_quaternion(&r);
    let s: Quaternion = quat_slerp(0.37, &q0, &q1, true);
    assert_eq!(
        [
            s.v.x.to_bits(),
            s.v.y.to_bits(),
            s.v.z.to_bits(),
            s.w.to_bits()
        ],
        [0x3e975943, 0x3d42d4c0, 0x3ec48e46, 0x3f5f9ccf]
    );
}

#[test]
#[allow(clippy::approx_constant)]
fn scalar_ops_match_cpp() {
    assert_eq!(wrap(-7.3, 0.0, TAU).to_bits(), 0x40a8861c);
    assert_eq!(round_float_to_decimals(3.14159, 2).to_bits(), 0x4048f5c2);
    assert_eq!(angle_distance(0.2, 6.0, TAU).to_bits(), 0xbef76410);
    assert_eq!(get_flag_bit(12), 1 << 12);
    assert!(is_pow2(4096) && !is_pow2(3));
    assert_eq!(log2_to_int(1024), 10);
}

#[test]
fn sphere_line_matches_cpp() {
    let (hit, r1, r2) = sphere_line(
        v3(0.5, 0.2, 0.1),
        1.3,
        v3(-3.0, 0.1, 0.0),
        v3(4.0, 0.3, 0.2),
    );
    let (t1, p1) = r1.unwrap();
    let (t2, p2) = r2.unwrap();
    assert!(hit);
    assert_eq!((t1.to_bits(), t2.to_bits()), (0x4099b0fe, 0x400cfb99));
    assert_eq!(v3_bits(p1.unwrap()), [0x3fe643a7, 0x3e72cda4, 0x3e0c673c]);
    assert_eq!(v3_bits(p2.unwrap()), [0xbf4c8751, 0x3e26cbf7, 0x3d80cb21]);
}

#[test]
fn aabb_line_matches_cpp() {
    let mut pos = None;
    let (hit, t) = aabb_line_intersection(
        v3(-1.0, -1.0, -1.0),
        v3(1.0, 1.0, 1.0),
        v3(-3.0, 0.2, 0.1),
        v3(3.0, -0.1, 0.3),
        &mut pos,
    );
    assert!(hit);
    assert_eq!(t.to_bits(), 0x3eaaaaab);
    assert_eq!(v3_bits(pos.unwrap()), [0xbf7fffff, 0x3dcccccc, 0x3e2aaaab]);
}

#[test]
fn orthonormalize_matches_cpp() {
    let [d1, d2, d3] =
        orthonormalize_basis(v3(1.0, 0.2, 0.0), v3(0.3, 1.0, 0.1), v3(0.1, 0.2, 1.0));
    assert_eq!(v3_bits(d1), [0x3f7b0756, 0x3e48d2ab, 0]);
    assert_eq!(v3_bits(d2), [0xbe47a6c3, 0x3f799073, 0x3ddce413]);
    assert_eq!(v3_bits(d3), [0x3cad47f3, 0xbdd899f2, 0x3f7e81b1]);
}

#[test]
fn tangents_match_cpp() {
    let vtx = [
        0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.2, 0.0, 1.0, 0.0f32,
    ];
    let tex = [
        0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0f32,
    ];
    let nor = [
        0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0f32,
    ];
    let idx = [0u32, 1, 2, 0, 2, 3];
    let mut dst = [0.0f32; 16];
    // SAFETY: arrays cover 4 vertices and 6 indices.
    unsafe {
        create_tri_tangent_vectors(
            dst.as_mut_ptr(),
            idx.as_ptr(),
            6,
            vtx.as_ptr(),
            3,
            tex.as_ptr(),
            nor.as_ptr(),
            4,
        );
    }
    for v in dst.chunks(4) {
        assert_eq!(
            v.iter().map(|f| f.to_bits()).collect::<Vec<_>>(),
            [0x3f800000, 0, 0, 0x3f800000]
        );
    }
}

#[test]
fn tangents_skip_out_of_range_triangles() {
    let vtx = [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let tex = [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let nor = [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
    for idx in [[0u32, 1, 3], [0, 1, u32::MAX], [0, 1, 0x8000_0000]] {
        let mut dst = [7.0f32; 12];
        // SAFETY: arrays cover 3 vertices; bad indices are skipped before any read.
        unsafe {
            create_tri_tangent_vectors(
                dst.as_mut_ptr(),
                idx.as_ptr(),
                3,
                vtx.as_ptr(),
                3,
                tex.as_ptr(),
                nor.as_ptr(),
                3,
            );
        }
        assert!(dst.iter().all(|f| f.is_finite()), "{idx:?}");
    }
}

#[test]
fn rect_fit_wraps_like_cpp() {
    let a = Rect2l {
        x: 0,
        y: 0,
        w: 4,
        h: 4,
    };
    let b = Rect2l {
        x: i32::MAX - 1,
        y: 0,
        w: 8,
        h: 4,
    };
    assert!(!rect_fit_l(&a, &b));
}

#[test]
fn constants_equal_the_c_literals() {
    use super::{PI, PI2, TWO_PI};
    assert_eq!(
        [PI.to_bits(), PI2.to_bits(), TWO_PI.to_bits()],
        [0x40490fdb, 0x3fc90fdb, 0x40c90fdb]
    );
}

#[test]
fn rand_rectl_empty_range_matches_aarch64_c() {
    // Values from g++ -O2 on aarch64: rand()%0 yields rand().
    super::libm::c_srand(7);
    let r = super::libm::c_rand();
    super::libm::c_srand(7);
    assert_eq!(super::scalar::rand_rectl(5, 4), r.wrapping_add(5));
}

#[test]
fn tangents_ignore_partial_triangle() {
    let vtx = [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let tex = [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let nor = [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
    let run = |count: i32| {
        let idx = [0u32, 1, 2, 0];
        let mut dst = [0.0f32; 12];
        // SAFETY: `idx` holds `count` <= 4 entries; arrays cover 3 vertices.
        unsafe {
            create_tri_tangent_vectors(
                dst.as_mut_ptr(),
                idx.as_ptr(),
                count,
                vtx.as_ptr(),
                3,
                tex.as_ptr(),
                nor.as_ptr(),
                3,
            );
        }
        dst
    };
    assert_eq!(run(4).map(f32::to_bits), run(3).map(f32::to_bits));
}

#[test]
fn vector_helpers() {
    let a = v3(1.0, 2.0, 3.0);
    let b = v3(4.0, 6.0, 3.0);
    assert_eq!(super::add3(a, b), v3(5.0, 8.0, 6.0));
    assert_eq!(super::dist3(a, b), 5.0);
    assert_eq!(super::normalized(v3(0.0, 3.0, 4.0)), v3(0.0, 0.6, 0.8));
    let mut m = super::IDENTITY;
    m.m[0][3] = 7.0;
    m.m[2][3] = 9.0;
    assert_eq!(super::translation(&m), v3(7.0, 0.0, 9.0));
    assert_eq!(super::rotate_x(0.0), super::IDENTITY);
}

#[test]
fn libm_wrappers() {
    assert_eq!(super::powf(2.0, 3.0), 8.0);
    assert_eq!(super::fmodf(7.0, 4.0), 3.0);
}

fn cpp_rect_intersection_l(mut a: Rect2l, mut b: Rect2l) -> bool {
    for r in [&mut a, &mut b] {
        if r.w < 0 {
            r.w = r.w.wrapping_mul(-1);
            r.x = r.x.wrapping_sub(r.w);
        }
        if r.h < 0 {
            r.h = r.h.wrapping_mul(-1);
            r.y = r.y.wrapping_sub(r.h);
        }
    }
    !(a.x > b.x.wrapping_add(b.w.wrapping_sub(1))
        || b.x > a.x.wrapping_add(a.w.wrapping_sub(1))
        || a.y > b.y.wrapping_add(b.h.wrapping_sub(1))
        || b.y > a.y.wrapping_add(a.h.wrapping_sub(1)))
}

fn cpp_rect_intersection_f(mut a: Rect2f, mut b: Rect2f) -> bool {
    for r in [&mut a, &mut b] {
        if r.w < 0.0 {
            r.w *= -1.0;
            r.x -= r.w;
        }
        if r.h < 0.0 {
            r.h *= -1.0;
            r.y -= r.h;
        }
    }
    !(a.x > b.x + b.w || b.x > a.x + a.w || a.y > b.y + b.h || b.y > a.y + a.h)
}

#[test]
fn rect_intersection_matches_cpp() {
    let ints = [i32::MIN, -7, -1, 0, 1, 3, 7, i32::MAX];
    let floats = [f32::NEG_INFINITY, -7.5, -1.0, -0.0, 0.0, 0.5, 3.0, f32::NAN];
    let mut compared = 0;
    for (i, &x) in ints.iter().enumerate() {
        for &y in &ints[i % 3..i % 3 + 2] {
            for &w in &ints {
                for &h in &ints[(i + 1) % 4..(i + 1) % 4 + 3] {
                    let a = Rect2l { x, y, w, h };
                    for &(bx, bw) in &[(0, 3), (-7, -1), (i32::MAX, 1), (1, i32::MIN), (3, 0)] {
                        for &(by, bh) in &[(0, 7), (-1, -7), (i32::MIN, i32::MAX)] {
                            let b = Rect2l {
                                x: bx,
                                y: by,
                                w: bw,
                                h: bh,
                            };
                            assert_eq!(
                                rect_intersection_l(&a, &b),
                                cpp_rect_intersection_l(a, b),
                                "{a:?} {b:?}"
                            );
                            assert_eq!(
                                rect_intersection_l(&b, &a),
                                cpp_rect_intersection_l(b, a),
                                "{b:?} {a:?}"
                            );
                            compared += 2;
                        }
                    }
                }
            }
        }
    }
    for (i, &x) in floats.iter().enumerate() {
        for &w in &floats {
            for &h in &floats[i % 4..i % 4 + 3] {
                let a = Rect2f {
                    x,
                    y: floats[(i + 3) % 8],
                    w,
                    h,
                };
                for &b in &[
                    Rect2f {
                        x: 0.0,
                        y: 0.0,
                        w: 3.0,
                        h: 3.0,
                    },
                    Rect2f {
                        x: -1.0,
                        y: 2.0,
                        w: -2.5,
                        h: -0.5,
                    },
                    Rect2f {
                        x: 3.5,
                        y: -7.5,
                        w: 0.0,
                        h: 7.5,
                    },
                    Rect2f {
                        x: f32::INFINITY,
                        y: 0.5,
                        w: -0.0,
                        h: f32::NAN,
                    },
                ] {
                    assert_eq!(
                        rect_intersection_f(&a, &b),
                        cpp_rect_intersection_f(a, b),
                        "{a:?} {b:?}"
                    );
                    assert_eq!(
                        rect_intersection_f(&b, &a),
                        cpp_rect_intersection_f(b, a),
                        "{b:?} {a:?}"
                    );
                    compared += 2;
                }
            }
        }
    }
    assert_eq!(compared, 8 * 2 * 8 * 3 * 15 * 2 + 8 * 8 * 3 * 4 * 2);
}

fn cpp_sphere_in_planes(center: Vector3f, r: f32, planes: &[Planef]) -> bool {
    for p in planes {
        let dist = plane_dist(p, center);
        if dist < -r {
            return false;
        }
    }
    true
}

#[test]
fn sphere_in_planes_matches_cpp() {
    let vals = [
        f32::NEG_INFINITY,
        -3.5,
        -1.0,
        -0.0,
        0.0,
        0.25,
        2.0,
        f32::INFINITY,
        f32::NAN,
    ];
    let planes: Vec<Planef> = vals
        .iter()
        .enumerate()
        .map(|(i, &d)| Planef {
            a: vals[i % 4 + 3],
            b: vals[(i + 2) % vals.len()],
            c: vals[(i * 5) % vals.len()],
            d,
        })
        .collect();
    let mut compared = 0;
    for &x in &vals {
        for &y in &vals[2..6] {
            for &z in &vals[3..7] {
                let c = v3(x, y, z);
                for &r in &vals {
                    for start in 0..planes.len() {
                        for len in 0..=planes.len() - start {
                            let s = &planes[start..start + len];
                            assert_eq!(
                                sphere_in_planes(c, r, s),
                                cpp_sphere_in_planes(c, r, s),
                                "{c:?} {r} {s:?}"
                            );
                            compared += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(compared, 9 * 4 * 4 * 9 * 54);
    assert!(sphere_in_planes(v3(0.0, 0.0, 0.0), 1.0, &[]));
    assert!(!sphere_in_planes(
        v3(0.0, -2.0, 0.0),
        1.0,
        &[Planef {
            a: 0.0,
            b: 1.0,
            c: 0.0,
            d: 0.0
        }]
    ));
    assert!(sphere_in_planes(
        v3(0.0, -1.0, 0.0),
        1.0,
        &[Planef {
            a: 0.0,
            b: 1.0,
            c: 0.0,
            d: 0.0
        }]
    ));
}

#[expect(clippy::indexing_slicing, reason = "indices are literals below 4")]
fn cpp_matrix_minor(a: &Matrixf, r: [usize; 3], c: [usize; 3]) -> f32 {
    let m = &a.m;
    let [r0, r1, r2] = r;
    let [c0, c1, c2] = c;
    let d0 = fma(m[r1][c1], m[r2][c2], -(m[r2][c1] * m[r1][c2]));
    let d1 = fma(m[r1][c0], m[r2][c2], -(m[r2][c0] * m[r1][c2]));
    let d2 = fma(m[r1][c0], m[r2][c1], -(m[r2][c0] * m[r1][c1]));
    fma(m[r0][c2], d2, fma(m[r0][c0], d0, -(m[r0][c1] * d1)))
}

#[expect(clippy::indexing_slicing, reason = "indices are literals below 4")]
fn cpp_matrix_minor_neg(a: &Matrixf, r: [usize; 3], c: [usize; 3]) -> f32 {
    let m = &a.m;
    let [r0, r1, r2] = r;
    let [c0, c1, c2] = c;
    let d0 = fma(m[r1][c1], m[r2][c2], -(m[r2][c1] * m[r1][c2]));
    let d1 = fma(m[r1][c0], m[r2][c2], -(m[r2][c0] * m[r1][c2]));
    let d2 = fma(m[r1][c0], m[r2][c1], -(m[r2][c0] * m[r1][c1]));
    fma(-m[r0][c2], d2, -fma(m[r0][c0], d0, -(m[r0][c1] * d1)))
}

fn cpp_matrix_inverse(a: &Matrixf) -> Matrixf {
    let mn = |r, c| cpp_matrix_minor(a, r, c);
    let ng = |r, c| cpp_matrix_minor_neg(a, r, c);
    let adj = mat([
        mn([1, 2, 3], [1, 2, 3]),
        ng([0, 2, 3], [1, 2, 3]),
        mn([0, 1, 3], [1, 2, 3]),
        ng([0, 1, 2], [1, 2, 3]),
        ng([1, 2, 3], [0, 2, 3]),
        mn([0, 2, 3], [0, 2, 3]),
        ng([0, 1, 3], [0, 2, 3]),
        mn([0, 1, 2], [0, 2, 3]),
        mn([1, 2, 3], [0, 1, 3]),
        ng([0, 2, 3], [0, 1, 3]),
        mn([0, 1, 3], [0, 1, 3]),
        ng([0, 1, 2], [0, 1, 3]),
        ng([1, 2, 3], [0, 1, 2]),
        mn([0, 2, 3], [0, 1, 2]),
        ng([0, 1, 3], [0, 1, 2]),
        mn([0, 1, 2], [0, 1, 2]),
    ]);
    let m = &a.m;
    let det = fma(
        -m[0][3],
        mn([1, 2, 3], [0, 1, 2]),
        fma(
            m[0][2],
            mn([1, 2, 3], [0, 1, 3]),
            fma(
                m[0][0],
                mn([1, 2, 3], [1, 2, 3]),
                -(m[0][1] * mn([1, 2, 3], [0, 2, 3])),
            ),
        ),
    );
    matrix_mul_scalar(&adj, 1.0f32 / det)
}

#[test]
fn matrix_inverse_ffi_matches_cpp() {
    let mut seed = 0x9e37_79b9u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        match seed % 9 {
            0 => 0.0,
            1 => -0.0,
            2 => 1.0,
            _ => ((seed >> 8) as f32 / 16_777_216.0 - 0.5) * 8.0,
        }
    };
    let mut compared = 0;
    for _ in 0..100_000 {
        let a = mat(std::array::from_fn(|_| next()));
        let mut got = IDENTITY;
        unsafe { super::ffi::ohpl_math_matrix_inverse(&a, &mut got) };
        assert_eq!(bits(&got), bits(&cpp_matrix_inverse(&a)), "{a:?}");
        compared += 1;
    }
    assert_eq!(compared, 100_000);
}

fn cpp_line_triangle_intersection(
    s: Vector3f,
    e: Vector3f,
    p: [Vector3f; 3],
    skip: bool,
) -> Option<f32> {
    let sub = |a: Vector3f, b: Vector3f| v3(a.x - b.x, a.y - b.y, a.z - b.z);
    let cross = |a: Vector3f, b: Vector3f| {
        v3(
            fma(a.y, b.z, -(a.z * b.y)),
            fma(a.z, b.x, -(a.x * b.z)),
            fma(a.x, b.y, -(a.y * b.x)),
        )
    };
    let dot = |a: Vector3f, b: Vector3f| fma(a.z, b.z, fma(a.x, b.x, a.y * b.y));
    let [p0, p1, p2] = p;
    let d = sub(e, s);
    let e1 = sub(p1, p0);
    let e2 = sub(p2, p0);
    if skip && dot(cross(e1, e2), d) < 0.0 {
        return None;
    }
    let dxe = cross(d, e2);
    let edotn = dot(e1, dxe);
    if f64::from(edotn).abs() < f64::from(0.00001f32) {
        return None;
    }
    let f = 1.0f32 / edotn;
    let tts = sub(s, p0);
    let u = f * dot(tts, dxe);
    if u < 0.0 || u > 1.0 {
        return None;
    }
    let q = cross(tts, e1);
    let v = f * dot(d, q);
    if f64::from(v) < 0.0 || f64::from(u + v) > 1.0 {
        return None;
    }
    let t = f * dot(e2, q);
    if t < 0.0 || t > 1.0 {
        return None;
    }
    Some(t)
}

#[test]
fn line_triangle_intersection_ffi_matches_cpp() {
    let mut seed = 0x2545_f491u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        match seed % 11 {
            0 => 0.0,
            1 => -0.0,
            2 => 1.0,
            _ => ((seed >> 8) as f32 / 16_777_216.0 - 0.5) * 4.0,
        }
    };
    let (mut compared, mut hits) = (0, 0);
    for i in 0..100_000 {
        let mut v = || v3(next(), next(), next());
        let (s, e, p) = (v(), v(), [v(), v(), v()]);
        let skip = i % 2 == 0;
        let mut t = f32::NAN;
        let got = unsafe {
            super::ffi::ohpl_math_check_line_triangle_intersection(
                &s, &e, &p[0], &p[1], &p[2], &mut t, skip,
            )
        };
        let want = cpp_line_triangle_intersection(s, e, p, skip);
        assert_eq!(
            got.then_some(t.to_bits()),
            want.map(f32::to_bits),
            "{s:?} {e:?} {p:?} {skip}"
        );
        let null_t = unsafe {
            super::ffi::ohpl_math_check_line_triangle_intersection(
                &s,
                &e,
                &p[0],
                &p[1],
                &p[2],
                std::ptr::null_mut(),
                skip,
            )
        };
        assert_eq!(null_t, got);
        hits += usize::from(got);
        compared += 1;
    }
    assert_eq!(compared, 100_000);
    assert!(hits > 1000, "{hits}");
}

struct CppFlatPolygonHit {
    tri: u32,
    pos: Vector3f,
    triangle: [Vector3f; 3],
}

#[allow(clippy::too_many_arguments)]
fn cpp_point_in_flat_polygon(
    ray_start: Vector3f,
    ray_end: Vector3f,
    point: super::Vector2f,
    viewport: super::Vector2f,
    indices: &[u32],
    vertices: &[f32],
    stride: i32,
    world: &Matrixf,
    view: &Matrixf,
    proj: &Matrixf,
) -> Option<CppFlatPolygonHit> {
    use super::ffi::*;
    let sub = |a: Vector3f, b: Vector3f| v3(a.x - b.x, a.y - b.y, a.z - b.z);
    let cross = |a: Vector3f, b: Vector3f| {
        v3(
            fma(a.y, b.z, -(a.z * b.y)),
            fma(a.z, b.x, -(a.x * b.z)),
            fma(a.x, b.y, -(a.y * b.x)),
        )
    };
    let dot = |a: Vector3f, b: Vector3f| fma(a.z, b.z, fma(a.x, b.x, a.y * b.y));
    let p = super::Vector2f {
        x: (point.x * 2.0) / viewport.x - 1.0,
        y: (point.y * 2.0) / viewport.y - 1.0,
    };
    let mut screen_transform = IDENTITY;
    unsafe { ohpl_math_matrix_mul(proj, view, &mut screen_transform) };
    let mut shortest = 1000.0f32;
    let mut hit = None;
    for i in (0..indices.len()).step_by(3) {
        let mut world_tri = [v3(0.0, 0.0, 0.0); 3];
        let mut screen_tri = world_tri;
        for j in 0..3 {
            let base = (indices[i + j] * stride as u32) as usize;
            let local = v3(vertices[base], vertices[base + 1], vertices[base + 2]);
            unsafe {
                ohpl_math_matrix_mul_vec(world, &local, &mut world_tri[j]);
                ohpl_math_matrix_mul_divide_w(&screen_transform, &world_tri[j], &mut screen_tri[j]);
            }
        }
        let mut n = cross(
            sub(screen_tri[1], screen_tri[0]),
            sub(screen_tri[2], screen_tri[0]),
        );
        let len = dot(n, n).sqrt();
        if f64::from(len) > 1e-08 {
            let inv = 1.0f32 / len;
            n = v3(n.x * inv, n.y * inv, n.z * inv);
        }
        if dot(n, v3(0.0, 0.0, 1.0)) >= -0.0001f32 {
            continue;
        }
        if !unsafe { ohpl_math_check_point_inside_triangle_2d(&p, screen_tri.as_ptr()) } {
            continue;
        }
        let pn = cross(
            sub(world_tri[1], world_tri[0]),
            sub(world_tri[2], world_tri[0]),
        );
        let d = -dot(pn, world_tri[0]);
        let mag = dot(pn, pn).sqrt();
        let plane = Planef {
            a: pn.x / mag,
            b: pn.y / mag,
            c: pn.z / mag,
            d: d / mag,
        };
        let (mut pos, mut t) = (v3(0.0, 0.0, 0.0), 0.0f32);
        if unsafe {
            ohpl_math_check_plane_line_intersection(&plane, &ray_start, &ray_end, &mut pos, &mut t)
        } && t < shortest
        {
            shortest = t;
            hit = Some(CppFlatPolygonHit {
                tri: i as u32,
                pos,
                triangle: world_tri,
            });
        }
    }
    hit
}

#[test]
fn point_in_flat_polygon_ffi_matches_cpp() {
    let mut seed = 0x9e37_79b9u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let (mut compared, mut hits) = (0, 0);
    for _ in 0..100_000 {
        let mut f = |scale: f32| ((next() >> 8) as f32 / 16_777_216.0 - 0.5) * scale;
        let stride = 3 + (f(1.0) > 0.0) as i32;
        let vertices: Vec<f32> = (0..8 * stride).map(|_| f(4.0)).collect();
        let tri_count = 1 + ((f(1.0) + 0.5) * 5.0) as usize;
        let mut world = mat(std::array::from_fn(
            |k| if k % 5 == 0 { 1.0 } else { 0.0 } + f(0.5),
        ));
        world.m[3] = [0.0, 0.0, 0.0, 1.0];
        let view = mat([
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, -5.0, 0.0, 0.0, 0.0, 1.0,
        ]);
        let proj = mat([
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, -1.0, -0.2, 0.0, 0.0, -1.0, 0.0,
        ]);
        let viewport = super::Vector2f {
            x: 800.0 + f(400.0),
            y: 600.0 + f(400.0),
        };
        let point = super::Vector2f {
            x: (f(1.0) + 0.5) * viewport.x,
            y: (f(1.0) + 0.5) * viewport.y,
        };
        let ray_start = v3(f(2.0), f(2.0), 5.0 + f(2.0));
        let ray_end = v3(f(4.0), f(4.0), -5.0 + f(4.0));
        let mut indices: Vec<u32> = (0..tri_count * 3)
            .map(|_| ((f(1.0) + 0.5) * 8.0) as u32 % 8)
            .collect();
        if f(1.0) > 0.3 {
            indices.truncate(3);
        }
        let want = cpp_point_in_flat_polygon(
            ray_start, ray_end, point, viewport, &indices, &vertices, stride, &world, &view, &proj,
        );
        let (mut tri, mut pos, mut triangle) = (
            u32::MAX,
            v3(f32::NAN, 0.0, 0.0),
            [v3(f32::NAN, 0.0, 0.0); 3],
        );
        let call = |tri: *mut u32, pos: *mut Vector3f, triangle: *mut Vector3f| unsafe {
            super::ffi::ohpl_math_check_point_in_flat_polygon(
                &ray_start,
                &ray_end,
                &point,
                &viewport,
                indices.len() as i32,
                indices.as_ptr(),
                vertices.as_ptr(),
                stride,
                &world,
                &view,
                &proj,
                tri,
                pos,
                triangle,
            )
        };
        let got = call(&mut tri, &mut pos, triangle.as_mut_ptr());
        assert_eq!(
            got.then(|| (tri, v3_bits(pos), triangle.map(v3_bits))),
            want.map(|h| (h.tri, v3_bits(h.pos), h.triangle.map(v3_bits))),
            "{indices:?} {vertices:?} {world:?} {point:?} {viewport:?}"
        );
        let null_out = call(
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        assert_eq!(null_out, got);
        hits += usize::from(got);
        compared += 1;
    }
    assert_eq!(compared, 100_000);
    assert!(hits > 1000, "{hits}");
}
