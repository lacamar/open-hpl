//! `cResourceVarsObject` (H2 pass 2): the name/value map and its typed accessors.

use crate::physics::cxx::{CxxStr, cxx, ptr_member};
use crate::string;
use crate::string_ffi::{Sink, emit, units};
use crate::types::{Color, Vector2f, Vector3f};
use std::collections::BTreeMap;
use std::ffi::c_void;

#[derive(Default, Clone)]
pub struct Vars(BTreeMap<Vec<u8>, Vec<u8>>);

fn terminated(v: &[u8]) -> Vec<u8> {
    let mut t = v.to_vec();
    t.push(0);
    t
}

/// `"%f : %f"` with the colons turned into spaces, as `AddVarVector2f/3f/Color` store them.
fn joined(parts: &[f32]) -> Vec<u8> {
    let shown: Vec<Vec<u8>> = parts
        .iter()
        .map(|&x| string::float_to_string(x, 6, false))
        .collect();
    let text = shown.join(b" : ".as_slice());
    string::replace_char_to(&text, b":", b" ")
}

impl Vars {
    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn set(&mut self, name: &[u8], value: &[u8]) {
        self.0.insert(name.to_vec(), value.to_vec());
    }

    /// `std::map::insert`: an existing name keeps its value.
    pub fn insert(&mut self, name: &[u8], value: &[u8]) {
        self.0
            .entry(name.to_vec())
            .or_insert_with(|| value.to_vec());
    }

    pub fn get(&self, name: &[u8]) -> Option<&[u8]> {
        self.0.get(name).map(Vec::as_slice)
    }

    pub fn add_bool(&mut self, name: &[u8], v: bool) {
        self.set(name, if v { b"true" } else { b"false" });
    }

    pub fn add_int(&mut self, name: &[u8], v: i32) {
        self.set(name, &string::int_to_string(v, 0));
    }

    pub fn add_float(&mut self, name: &[u8], v: f32) {
        self.set(name, &string::float_to_string(v, -1, true));
    }

    pub fn add_floats(&mut self, name: &[u8], v: &[f32]) {
        self.set(name, &joined(v));
    }

    pub fn get_bool(&self, name: &[u8], default: bool) -> bool {
        self.get(name).map_or(default, string::to_bool)
    }

    pub fn get_int(&self, name: &[u8], default: i32) -> i32 {
        self.get(name)
            .map_or(default, |v| string::token_to_int(&terminated(v)))
    }

    pub fn get_float(&self, name: &[u8], default: f32) -> f32 {
        self.get(name)
            .map_or(default, |v| string::token_to_float(&terminated(v)))
    }

    /// True when the variable holds exactly `out.len()` numbers; `out` is untouched otherwise.
    pub fn get_floats(&self, name: &[u8], out: &mut [f32]) -> bool {
        self.get(name).is_some_and(|v| string::floats_exact(v, out))
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_h2_vars_new() -> *mut Vars {
    Box::into_raw(Box::default())
}

/// # Safety
/// `v` comes from `ohpl_h2_vars_new` or `ohpl_h2_vars_clone` and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h2_vars_free(v: *mut Vars) {
    // SAFETY: caller contract.
    drop(unsafe { Box::from_raw(v) });
}

/// # Safety
/// `v` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h2_vars_clone(v: *const Vars) -> *mut Vars {
    // SAFETY: caller contract.
    Box::into_raw(Box::new(unsafe { &*v }.clone()))
}

/// # Safety
/// `v` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h2_vars_clear(v: *mut Vars) {
    // SAFETY: caller contract.
    unsafe { &mut *v }.clear();
}

/// # Safety
/// `v` live; pointers valid for their lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h2_vars_insert(
    v: *mut Vars,
    n: *const u8,
    nn: usize,
    val: *const u8,
    vn: usize,
) {
    // SAFETY: caller contract.
    unsafe { (&mut *v).insert(units(n, nn), units(val, vn)) }
}

/// # Safety
/// `v` live; pointers valid for their lengths; `sink` accepts `ctx`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_h2_vars_get(
    v: *const Vars,
    n: *const u8,
    nn: usize,
    sink: Sink<u8>,
    ctx: *mut c_void,
) -> bool {
    // SAFETY: caller contract.
    unsafe {
        (&*v).get(units(n, nn)).is_some_and(|s| {
            emit(sink, ctx, s);
            true
        })
    }
}

const VARS_OFFSET: usize = 0;

unsafe fn vars<'a>(this: *const u8) -> &'a mut Vars {
    unsafe { ptr_member(this, VARS_OFFSET) }
}

unsafe fn name<'a>(n: *const CxxStr) -> &'a [u8] {
    unsafe { CxxStr::bytes(n) }
}

fn floats_or<const N: usize>(v: &Vars, n: &[u8], default: [f32; N]) -> [f32; N] {
    let mut out = [0.0; N];
    if v.get_floats(n, &mut out) {
        out
    } else {
        default
    }
}

cxx! { vars;
    "_ZN3hpl19cResourceVarsObject15SetUserVariableERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_" set_user_variable[this, v](n: *const CxxStr, x: *const CxxStr) => v.set(name(n), CxxStr::bytes(x));
    "_ZN3hpl19cResourceVarsObject12AddVarStringERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_" add_var_string[this, v](n: *const CxxStr, x: *const CxxStr) => v.set(name(n), CxxStr::bytes(x));
    "_ZN3hpl19cResourceVarsObject10AddVarBoolERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEb" add_var_bool[this, v](n: *const CxxStr, x: bool) => v.add_bool(name(n), x);
    "_ZN3hpl19cResourceVarsObject9AddVarIntERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEi" add_var_int[this, v](n: *const CxxStr, x: i32) => v.add_int(name(n), x);
    "_ZN3hpl19cResourceVarsObject11AddVarFloatERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEf" add_var_float[this, v](n: *const CxxStr, x: f32) => v.add_float(name(n), x);
    "_ZN3hpl19cResourceVarsObject14AddVarVector2fERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKNS_8cVector2IfEE" add_var_vector2f[this, v](n: *const CxxStr, x: *const Vector2f) => v.add_floats(name(n), &[(*x).x, (*x).y]);
    "_ZN3hpl19cResourceVarsObject14AddVarVector3fERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKNS_8cVector3IfEE" add_var_vector3f[this, v](n: *const CxxStr, x: *const Vector3f) => v.add_floats(name(n), &[(*x).x, (*x).y, (*x).z]);
    "_ZN3hpl19cResourceVarsObject11AddVarColorERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKNS_6cColorE" add_var_color[this, v](n: *const CxxStr, x: *const Color) => v.add_floats(name(n), &[(*x).r, (*x).g, (*x).b, (*x).a]);
    "_ZN3hpl19cResourceVarsObject10GetVarBoolERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEb" get_var_bool[this, v](n: *const CxxStr, d: bool) -> bool => v.get_bool(name(n), d);
    "_ZN3hpl19cResourceVarsObject9GetVarIntERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEi" get_var_int[this, v](n: *const CxxStr, d: i32) -> i32 => v.get_int(name(n), d);
    "_ZN3hpl19cResourceVarsObject11GetVarFloatERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEf" get_var_float[this, v](n: *const CxxStr, d: f32) -> f32 => v.get_float(name(n), d);
    "_ZN3hpl19cResourceVarsObject11GetVarColorERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKNS_6cColorE" get_var_color[this, v](n: *const CxxStr, d: *const Color) -> Color => {
        let d = *d;
        let [r, g, b, a] = floats_or(v, name(n), [d.r, d.g, d.b, d.a]);
        Color { r, g, b, a }
    };
}

unsafe extern "C" fn get_var_vector2f(
    this: *const u8,
    n: *const CxxStr,
    d: *const Vector2f,
    out: *mut Vector2f,
) -> *mut Vector2f {
    unsafe {
        let [x, y] = floats_or(vars(this), name(n), [(*d).x, (*d).y]);
        out.write(Vector2f { x, y });
    }
    out
}

unsafe extern "C" fn get_var_vector3f(
    this: *const u8,
    n: *const CxxStr,
    d: *const Vector3f,
    out: *mut Vector3f,
) -> *mut Vector3f {
    unsafe {
        let [x, y, z] = floats_or(vars(this), name(n), [(*d).x, (*d).y, (*d).z]);
        out.write(Vector3f { x, y, z });
    }
    out
}

macro_rules! sret {
    ($($sym:literal => $imp:ident as $shim:ident;)*) => {$(
        #[cfg(target_arch = "aarch64")]
        #[unsafe(naked)]
        #[unsafe(export_name = $sym)]
        unsafe extern "C" fn $shim() {
            std::arch::naked_asm!("mov x3, x8", "b {imp}", imp = sym $imp)
        }

        #[cfg(not(target_arch = "aarch64"))]
        #[unsafe(export_name = $sym)]
        unsafe extern "C" fn $shim(out: *mut u8, this: *const u8, n: *const CxxStr, d: *const u8) -> *mut u8 {
            unsafe { $imp(this, n, d.cast(), out.cast()).cast() }
        }
    )*};
}

sret! {
    "_ZN3hpl19cResourceVarsObject14GetVarVector2fERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKNS_8cVector2IfEE" => get_var_vector2f as get_var_vector2f_sret;
    "_ZN3hpl19cResourceVarsObject14GetVarVector3fERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKNS_8cVector3IfEE" => get_var_vector3f as get_var_vector3f_sret;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_round_trip() {
        let mut v = Vars::default();
        v.add_bool(b"b", true);
        v.add_int(b"i", -7);
        v.add_float(b"f", 1.5);
        v.add_floats(b"v", &[1.0, 2.5]);
        v.set(b"s", b"x y");
        assert!(v.get_bool(b"b", false));
        assert_eq!(v.get_int(b"i", 0), -7);
        assert_eq!(v.get_float(b"f", 0.0), 1.5);
        assert_eq!(v.get(b"v"), Some(&b"1.000000   2.500000"[..]));
        let mut out = [0.0; 2];
        assert!(v.get_floats(b"v", &mut out));
        assert_eq!(out, [1.0, 2.5]);
        assert!(!v.get_floats(b"s", &mut [0.0; 3]));
        assert_eq!(v.get_int(b"missing", 9), 9);
        assert!(!v.get_bool(b"i", true));
    }

    #[test]
    fn floats_or_falls_back_on_count_mismatch() {
        let mut v = Vars::default();
        v.add_floats(b"c", &[0.25, 0.5, 0.75, 1.0]);
        v.add_floats(b"v", &[1.0, 2.0, 3.0]);
        assert_eq!(floats_or(&v, b"c", [1.0; 4]), [0.25, 0.5, 0.75, 1.0]);
        assert_eq!(floats_or(&v, b"v", [7.0, 8.0]), [7.0, 8.0]);
        assert_eq!(floats_or(&v, b"v", [0.0; 3]), [1.0, 2.0, 3.0]);
        assert_eq!(floats_or(&v, b"missing", [4.0, 5.0, 6.0]), [4.0, 5.0, 6.0]);
    }
}
