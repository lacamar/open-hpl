use crate::somascript::cfmt::{fmt_f, fmt_g};

const BUF: usize = 512;

pub fn to_string(rgba: [f32; 4]) -> Vec<u8> {
    rgba.map(|c| fmt_f(c, BUF)).join(&b" : "[..])
}

pub fn to_file_string(rgba: [f32; 4]) -> Vec<u8> {
    rgba.map(|c| fmt_g(c, BUF)).join(&b" "[..])
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_color_format(
    rgba: *const f32,
    file: bool,
    out: *mut u8,
    cap: usize,
) -> usize {
    let v = unsafe { rgba.cast::<[f32; 4]>().read_unaligned() };
    let s = if file {
        to_file_string(v)
    } else {
        to_string(v)
    };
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

    fn cpp_format(file: bool, v: [f32; 4]) -> Vec<u8> {
        let mut buf = [0u8; BUF];
        let fmt = if file {
            c"%g %g %g %g"
        } else {
            c"%f : %f : %f : %f"
        };
        let [r, g, b, a] = v.map(f64::from);
        let n = unsafe { snprintf(buf.as_mut_ptr().cast(), BUF, fmt.as_ptr(), r, g, b, a) };
        buf[..usize::try_from(n).unwrap().min(BUF - 1)].to_vec()
    }

    fn corpus() -> impl Iterator<Item = [f32; 4]> {
        let specials = [
            0.0,
            -0.0,
            1.0,
            0.5,
            1e-40,
            f32::MAX,
            f32::MIN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NAN,
        ];
        let mut s = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let bits = s as u32;
            if s & 1 == 0 {
                f32::from_bits(bits)
            } else {
                (bits % 4096) as f32 / 255.0
            }
        };
        let fixed = specials.into_iter().map(|c| [c, 1.0 - c, c * 0.25, c]);
        fixed.chain((0..100_000).map(move |_| [next(), next(), next(), next()]))
    }

    #[test]
    fn matches_cpp_sprintf() {
        let mut compared = 0;
        for v in corpus() {
            assert_eq!(to_string(v), cpp_format(false, v), "{v:?}");
            assert_eq!(to_file_string(v), cpp_format(true, v), "{v:?}");
            compared += 2;
        }
        assert_eq!(compared, 200_020);
    }

    #[test]
    fn ffi_writes_bytes() {
        let v = [1.0f32, 0.5, 0.25, 1.0];
        let mut out = [0u8; BUF];
        let n = unsafe { ohpl_color_format(v.as_ptr(), true, out.as_mut_ptr(), out.len()) };
        assert_eq!(&out[..n], b"1 0.5 0.25 1");
        let n = unsafe { ohpl_color_format(v.as_ptr(), false, out.as_mut_ptr(), out.len()) };
        assert_eq!(&out[..n], b"1.000000 : 0.500000 : 0.250000 : 1.000000");
    }
}
