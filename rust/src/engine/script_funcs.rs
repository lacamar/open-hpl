use crate::somascript::cfmt::fmt_f;

const BUF: usize = 64;

pub fn float_to_string(x: f32) -> Vec<u8> {
    fmt_f(x, BUF)
}

pub fn int_to_string(x: i32) -> Vec<u8> {
    x.to_string().into_bytes()
}

fn write_out(s: &[u8], out: *mut u8, cap: usize) -> usize {
    let dst = unsafe { crate::ffi::slice_mut(out, cap) };
    dst.iter_mut().zip(s).map(|(d, c)| *d = *c).count()
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_script_float_to_string(x: f32, out: *mut u8, cap: usize) -> usize {
    write_out(&float_to_string(x), out, cap)
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_script_int_to_string(x: i32, out: *mut u8, cap: usize) -> usize {
    write_out(&int_to_string(x), out, cap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::{c_char, c_int};

    unsafe extern "C" {
        fn snprintf(buf: *mut c_char, n: usize, fmt: *const c_char, ...) -> c_int;
    }

    const CPP_BUF: usize = 30;

    fn cpp_float(x: f32) -> Vec<u8> {
        let mut buf = [0u8; 512];
        let n = unsafe {
            snprintf(
                buf.as_mut_ptr().cast(),
                buf.len(),
                c"%f".as_ptr(),
                f64::from(x),
            )
        };
        buf[..usize::try_from(n).unwrap()].to_vec()
    }

    fn cpp_int(x: i32) -> Vec<u8> {
        let mut buf = [0u8; CPP_BUF];
        let n = unsafe { snprintf(buf.as_mut_ptr().cast(), CPP_BUF, c"%d".as_ptr(), x) };
        buf[..usize::try_from(n).unwrap()].to_vec()
    }

    fn rng() -> impl FnMut() -> u32 {
        let mut s = 0x9e37_79b9_7f4a_7c15u64;
        move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s as u32
        }
    }

    #[test]
    fn float_matches_cpp_sprintf() {
        let specials = [
            0.0,
            -0.0,
            1.0,
            -1.5,
            1e-40,
            1e21,
            1e22,
            f32::MAX,
            f32::MIN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NAN,
        ];
        let mut next = rng();
        let random = (0..100_000).map(|i| {
            let bits = next();
            if i % 2 == 0 {
                f32::from_bits(bits)
            } else {
                (bits % 100_000) as f32 / 100.0
            }
        });
        let (mut compared, mut cpp_overflows) = (0, 0);
        for x in specials.into_iter().chain(random) {
            let want = cpp_float(x);
            if want.len() >= CPP_BUF {
                cpp_overflows += 1;
            }
            assert_eq!(float_to_string(x), want, "{x:?}");
            compared += 1;
        }
        assert_eq!(compared, 100_012);
        assert!(cpp_overflows > 0);
    }

    #[test]
    fn int_matches_cpp_sprintf() {
        let mut next = rng();
        let specials = [0, 1, -1, i32::MAX, i32::MIN];
        let random = (0..100_000).map(|_| next() as i32);
        let mut compared = 0;
        for x in specials.into_iter().chain(random) {
            assert_eq!(int_to_string(x), cpp_int(x), "{x}");
            compared += 1;
        }
        assert_eq!(compared, 100_005);
    }

    #[test]
    fn ffi_writes_bytes() {
        let mut out = [0u8; BUF];
        let n = unsafe { ohpl_script_float_to_string(0.5, out.as_mut_ptr(), out.len()) };
        assert_eq!(&out[..n], b"0.500000");
        let n = unsafe { ohpl_script_int_to_string(-42, out.as_mut_ptr(), out.len()) };
        assert_eq!(&out[..n], b"-42");
        let n = unsafe { ohpl_script_float_to_string(f32::MAX, out.as_mut_ptr(), out.len()) };
        assert_eq!(n, 46);
    }
}
