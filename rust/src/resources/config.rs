//! Opaque config file for `OHPL_IMPL=rust`: XML document plus file and CRC-container I/O.

use crate::binary_buffer::BinaryBuffer;
use crate::somascript::cfmt::fmt_f;
use crate::xml::{Doc, config_get, config_set};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

const CRC_KEY: u32 = 0x16AF_2C1D;
const FLOAT_TEXT_CAP: usize = 64;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Ok = 0,
    Open = 1,
    Crc = 2,
    Parse = 3,
}

#[derive(Default)]
pub struct Config {
    doc: Doc,
}

fn os(path: &[u8]) -> &OsStr {
    OsStr::from_bytes(path)
}

impl Config {
    pub fn load(&mut self, file: &[u8], use_crc: bool) -> Status {
        let Ok(data) = std::fs::read(os(file)) else {
            return Status::Open;
        };
        if !use_crc {
            return if self.doc.load(&data, true) {
                Status::Ok
            } else {
                Status::Parse
            };
        }
        if data.is_empty() {
            return Status::Open;
        }
        let mut buf = BinaryBuffer::new();
        buf.assign(&data);
        if !buf.check_internal_crc(CRC_KEY, -1) {
            return Status::Crc;
        }
        self.doc.parse(data.get(buf.pos()..).unwrap_or_default());
        if self.doc.error() {
            Status::Parse
        } else {
            Status::Ok
        }
    }

    pub fn save(&self, file: &[u8], use_crc: bool) -> Status {
        let out = if use_crc {
            let mut text = self.doc.print_stream();
            text.push(0);
            let mut buf = BinaryBuffer::new();
            buf.crc_begin();
            buf.add_data(&text);
            buf.crc_end(CRC_KEY);
            let mut bytes = vec![0; buf.size()];
            buf.set_pos(0);
            buf.get_data(&mut bytes);
            bytes
        } else {
            self.doc.print_file()
        };
        match std::fs::write(os(file), out) {
            Ok(()) => Status::Ok,
            Err(_) => Status::Open,
        }
    }

    pub fn set(&mut self, level: &[u8], name: &[u8], value: &[u8]) {
        config_set(&mut self.doc, level, name, value);
    }

    pub fn get(&self, level: &[u8], name: &[u8]) -> Option<&[u8]> {
        config_get(&self.doc, level, name)
    }

    pub fn set_int(&mut self, level: &[u8], name: &[u8], value: i32) {
        self.set(level, name, value.to_string().as_bytes());
    }

    pub fn set_float(&mut self, level: &[u8], name: &[u8], value: f32) {
        self.set(level, name, &fmt_f(value, FLOAT_TEXT_CAP));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::{c_char, c_int};

    unsafe extern "C" {
        fn snprintf(buf: *mut c_char, n: usize, fmt: *const c_char, ...) -> c_int;
    }

    fn cpp_int_text(v: i32) -> Vec<u8> {
        let mut buf = [0u8; 40];
        let n = unsafe { snprintf(buf.as_mut_ptr().cast(), buf.len(), c"%d".as_ptr(), v) };
        buf[..usize::try_from(n).unwrap()].to_vec()
    }

    fn cpp_float_text(v: f32) -> Vec<u8> {
        let mut buf = [0u8; FLOAT_TEXT_CAP];
        let n = unsafe {
            snprintf(
                buf.as_mut_ptr().cast(),
                buf.len(),
                c"%f".as_ptr(),
                f64::from(v),
            )
        };
        buf[..usize::try_from(n).unwrap()].to_vec()
    }

    fn xorshift(mut s: u64) -> impl Iterator<Item = u64> {
        std::iter::repeat_with(move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        })
    }

    #[test]
    fn set_int_matches_cpp_sprintf() {
        let mut cfg = Config::default();
        let ints = [0, 1, -1, i32::MAX, i32::MIN].into_iter().chain(
            xorshift(0x9e37_79b9_7f4a_7c15)
                .map(|s| s as i32)
                .take(10_000),
        );
        let compared = ints
            .map(|v| {
                cfg.set_int(b"L", b"N", v);
                assert_eq!(cfg.get(b"L", b"N"), Some(&cpp_int_text(v)[..]), "{v}");
            })
            .count();
        assert_eq!(compared, 10_005);
    }

    #[test]
    fn set_float_matches_cpp_sprintf() {
        let mut cfg = Config::default();
        let floats = [
            0.0,
            -0.0,
            1.5,
            -0.0000005,
            1e-40,
            f32::MAX,
            f32::MIN,
            f32::INFINITY,
        ]
        .into_iter()
        .chain(xorshift(0x2545_f491_4f6c_dd1d).take(10_000).map(|s| {
            if s & 1 == 0 {
                f32::from_bits(s as u32 & !0x7f80_0000 | (s as u32 % 0xfe) << 23)
            } else {
                (s as u32 % 2_000_000) as f32 / 7.0 - 140_000.0
            }
        }));
        let compared = floats
            .map(|v| {
                cfg.set_float(b"L", b"N", v);
                assert_eq!(cfg.get(b"L", b"N"), Some(&cpp_float_text(v)[..]), "{v}");
            })
            .count();
        assert_eq!(compared, 10_008);
    }
}
