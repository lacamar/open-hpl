use super::Matrixf;
use crate::somascript::cfmt::fmt_prec_f;

const BUF: usize = 1024;

pub fn matrix_to_char(m: &Matrixf) -> Vec<u8> {
    m.m.iter()
        .map(|row| {
            let cells = row.map(|c| fmt_prec_f(3, c, BUF)).join(&b", "[..]);
            [&b"["[..], &cells, b"]"].concat()
        })
        .collect::<Vec<_>>()
        .join(&b" "[..])
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_math_matrix_to_char(
    m: *const Matrixf,
    out: *mut u8,
    cap: usize,
) -> usize {
    let s = matrix_to_char(unsafe { &*m });
    let dst = unsafe { crate::ffi::slice_mut(out, cap) };
    dst.iter_mut().zip(&s).map(|(d, c)| *d = *c).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::{c_char, c_int};

    unsafe extern "C" {
        fn snprintf(buf: *mut c_char, n: usize, fmt: *const c_char, ...) -> c_int;
    }

    fn cpp_matrix_to_char(m: &Matrixf) -> Vec<u8> {
        let mut buf = [0u8; BUF];
        let v: Vec<f64> = m.m.as_flattened().iter().copied().map(f64::from).collect();
        let n = unsafe {
            snprintf(
                buf.as_mut_ptr().cast(),
                BUF,
                c"[%.3f, %.3f, %.3f, %.3f] [%.3f, %.3f, %.3f, %.3f] [%.3f, %.3f, %.3f, %.3f] [%.3f, %.3f, %.3f, %.3f]".as_ptr(),
                v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7],
                v[8], v[9], v[10], v[11], v[12], v[13], v[14], v[15],
            )
        };
        buf[..usize::try_from(n).unwrap().min(BUF - 1)].to_vec()
    }

    fn corpus() -> impl Iterator<Item = Matrixf> {
        let specials = [
            0.0,
            -0.0,
            1.0,
            -0.0005,
            0.0005,
            1e-40,
            f32::MAX,
            f32::MIN,
            f32::INFINITY,
            f32::NAN,
        ];
        let fixed = specials.into_iter().map(|c| Matrixf { m: [[c; 4]; 4] });
        let mut s = 0x2545_f491_4f6c_dd1du64;
        let mut next = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let bits = s as u32;
            if s & 1 == 0 {
                f32::from_bits(bits)
            } else {
                (bits % 200_000) as f32 / 7.0 - 14_000.0
            }
        };
        fixed.chain((0..20_000).map(move |_| Matrixf {
            m: std::array::from_fn(|_| std::array::from_fn(|_| next())),
        }))
    }

    #[test]
    fn matches_cpp_sprintf() {
        let mut compared = 0;
        for m in corpus() {
            assert_eq!(matrix_to_char(&m), cpp_matrix_to_char(&m), "{:?}", m.m);
            compared += 1;
        }
        assert_eq!(compared, 20_010);
    }

    #[test]
    fn ffi_writes_bytes() {
        let m = Matrixf {
            m: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        };
        let mut out = [0u8; BUF];
        let n = unsafe { ohpl_math_matrix_to_char(&m, out.as_mut_ptr(), out.len()) };
        assert_eq!(
            &out[..n],
            &b"[1.000, 0.000, 0.000, 0.000] [0.000, 1.000, 0.000, 0.000] [0.000, 0.000, 1.000, 0.000] [0.000, 0.000, 0.000, 1.000]"[..]
        );
    }
}
