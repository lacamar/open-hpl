use super::config::{Config, Status};
use crate::backend::sdl::fs::file_exists;
use crate::hplmap::abi::{LogKind, engine_log};
use crate::physics::cxx::{CxxStr, cxx, ptr_member, val_member};
use crate::somascript::to_16_char;
use crate::string;
use crate::system::ser_file::narrow;
use crate::types::{Color, Vector2f, Vector2l, Vector3f, Vector3l};
use crate::xml::c_str;
use std::ffi::{CString, c_char};

const MS_FILE: usize = 0;
const CONFIG: usize = 32;
const USE_CRC: usize = 40;

unsafe extern "C" {
    #[link_name = "_ZNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEC1EPKcmRKS3_"]
    fn string_construct(s: *mut CxxStr, p: *const u8, n: usize, alloc: *const u8);
    #[link_name = "_ZNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEC1EPKwmRKS3_"]
    fn wstring_construct(s: *mut u8, p: *const u32, n: usize, alloc: *const u8);
    #[link_name = "_ZNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEED1Ev"]
    fn wstring_destroy(s: *mut CxxStr);
}

type ReadHook =
    Option<unsafe extern "C" fn(*const u8, *const CxxStr, *const CxxStr, *const c_char)>;

#[unsafe(export_name = "_ZN3hpl16gpConfigReadHookB5cxx11E")]
static mut READ_HOOK: ReadHook = None;

unsafe fn config<'a>(this: *const u8) -> &'a mut Config {
    unsafe { ptr_member(this, CONFIG) }
}

unsafe fn location<'a>(this: *const u8) -> &'a [u32] {
    unsafe { CxxStr::wide(this.add(MS_FILE).cast()) }
}

#[unsafe(export_name = "_ZN3hpl11cConfigFileC1ERKNSt7__cxx1112basic_stringIwSt11char_traitsIwESaIwEEES8_")]
unsafe extern "C" fn construct(this: *mut u8, file: *const CxxStr, alt: *const CxxStr) {
    unsafe {
        let (file, alt) = (CxxStr::wide(file), CxxStr::wide(alt));
        let joined = [alt, file].concat();
        let chosen = if !alt.is_empty() && file_exists(&narrow(&joined)) {
            &joined[..]
        } else {
            file
        };
        wstring_construct(this.add(MS_FILE), chosen.as_ptr(), chosen.len(), &0);
        this.add(CONFIG)
            .cast::<*mut Config>()
            .write(Box::into_raw(Box::default()));
        this.add(USE_CRC).cast::<bool>().write(false);
    }
}

#[unsafe(export_name = "_ZN3hpl11cConfigFileD1Ev")]
unsafe extern "C" fn destroy(this: *mut u8) {
    unsafe {
        drop(Box::from_raw(val_member::<*mut Config>(this, CONFIG)));
        wstring_destroy(this.add(MS_FILE).cast());
    }
}

fn report(before: &str, file: &[u32], after: &str) {
    let line = [before.as_bytes(), &narrow(file), after.as_bytes()].concat();
    engine_log(LogKind::Error, &line);
}

unsafe fn load(this: *const u8) -> bool {
    unsafe {
        let (file, crc) = (location(this), val_member::<bool>(this, USE_CRC));
        let kind = if crc { "binary config" } else { "config" };
        match config(this).load(&string::wide_to_utf8(file), crc) {
            Status::Ok => return true,
            Status::Open => report(&format!("Unable to open {kind} file '"), file, "'!\n"),
            Status::Crc => report("CRC check for binary config file '", file, "' failed!\n"),
            Status::Parse if crc => report("Parsing binary config file '", file, "' failed!\n"),
            Status::Parse => {}
        }
        false
    }
}

unsafe fn save(this: *const u8) -> bool {
    unsafe {
        let (file, crc) = (location(this), val_member::<bool>(this, USE_CRC));
        if config(this).save(&string::wide_to_utf8(file), crc) == Status::Ok {
            return true;
        }
        let kind = if crc { "bin " } else { "" };
        report(&format!("Unable to save {kind}config file '"), file, "'!\n");
        false
    }
}

unsafe fn lookup(this: *const u8, level: *const CxxStr, name: *const CxxStr) -> Option<CString> {
    unsafe {
        let value = config(this)
            .get(CxxStr::bytes(level), CxxStr::bytes(name))
            .and_then(|v| CString::new(c_str(v)).ok());
        if let Some(hook) = (&raw const READ_HOOK).read() {
            let text = value.as_ref().map_or(std::ptr::null(), |v| v.as_ptr());
            hook(this.add(MS_FILE), level, name, text);
        }
        value
    }
}

unsafe fn floats_or<const N: usize>(
    this: *const u8,
    level: *const CxxStr,
    name: *const CxxStr,
    default: [f32; N],
) -> [f32; N] {
    let mut out = [0.0; N];
    match unsafe { lookup(this, level, name) } {
        Some(v) if string::floats_exact(v.as_bytes(), &mut out) => out,
        _ => default,
    }
}

unsafe fn ints_or<const N: usize>(
    this: *const u8,
    level: *const CxxStr,
    name: *const CxxStr,
    default: [i32; N],
) -> [i32; N] {
    let mut out = [0; N];
    match unsafe { lookup(this, level, name) } {
        Some(v) if string::ints_exact(v.as_bytes(), &mut out) => out,
        _ => default,
    }
}

unsafe fn text_or(
    this: *const u8,
    level: *const CxxStr,
    name: *const CxxStr,
    default: &[u8],
) -> Vec<u8> {
    unsafe { lookup(this, level, name) }.map_or_else(|| default.to_vec(), CString::into_bytes)
}

unsafe extern "C" fn get_string(
    this: *const u8,
    level: *const CxxStr,
    name: *const CxxStr,
    default: *const CxxStr,
    out: *mut u8,
) {
    unsafe {
        let v = text_or(this, level, name, CxxStr::bytes(default));
        string_construct(out.cast(), v.as_ptr(), v.len(), &0);
    }
}

unsafe extern "C" fn get_string_w(
    this: *const u8,
    level: *const CxxStr,
    name: *const CxxStr,
    default: *const CxxStr,
    out: *mut u8,
) {
    unsafe {
        let v = to_16_char(&text_or(this, level, name, &narrow(CxxStr::wide(default))));
        wstring_construct(out, v.as_ptr(), v.len(), &0);
    }
}

macro_rules! vector_getters {
    ($($name:ident($parse:ident) -> $t:ident { $($f:ident),+ };)*) => {$(
        unsafe extern "C" fn $name(
            this: *const u8,
            level: *const CxxStr,
            name: *const CxxStr,
            default: *const $t,
            out: *mut $t,
        ) {
            unsafe {
                let d = *default;
                let [$($f),+] = $parse(this, level, name, [$(d.$f),+]);
                out.write($t { $($f),+ });
            }
        }
    )*};
}

vector_getters! {
    get_vector2f(floats_or) -> Vector2f { x, y };
    get_vector3f(floats_or) -> Vector3f { x, y, z };
    get_vector2l(ints_or) -> Vector2l { x, y };
    get_vector3l(ints_or) -> Vector3l { x, y, z };
}

macro_rules! returns_by_memory {
    ($($sym:literal => $imp:ident as $shim:ident;)*) => {$(
        #[cfg(target_arch = "aarch64")]
        #[unsafe(naked)]
        #[unsafe(export_name = $sym)]
        unsafe extern "C" fn $shim() {
            std::arch::naked_asm!("mov x4, x8", "b {imp}", imp = sym $imp)
        }

        #[cfg(not(target_arch = "aarch64"))]
        #[unsafe(export_name = $sym)]
        unsafe extern "C" fn $shim(
            out: *mut u8,
            this: *const u8,
            level: *const CxxStr,
            name: *const CxxStr,
            default: *const u8,
        ) -> *mut u8 {
            unsafe { $imp(this, level, name, default.cast(), out.cast()) };
            out
        }
    )*};
}

returns_by_memory! {
    "_ZN3hpl11cConfigFile9GetStringERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_S8_" => get_string as get_string_shim;
    "_ZN3hpl11cConfigFile10GetStringWERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_RKNS2_IwS3_IwESaIwEEE" => get_string_w as get_string_w_shim;
    "_ZN3hpl11cConfigFile11GetVector2fERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_RKNS_8cVector2IfEE" => get_vector2f as get_vector2f_shim;
    "_ZN3hpl11cConfigFile11GetVector3fERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_RKNS_8cVector3IfEE" => get_vector3f as get_vector3f_shim;
    "_ZN3hpl11cConfigFile11GetVector2lERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_RKNS_8cVector2IiEE" => get_vector2l as get_vector2l_shim;
    "_ZN3hpl11cConfigFile11GetVector3lERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_RKNS_8cVector3IiEE" => get_vector3l as get_vector3l_shim;
}

unsafe fn values<'a, T>(v: *const T, n: usize) -> &'a [T] {
    unsafe { std::slice::from_raw_parts(v, n) }
}

cxx! { config;
    "_ZN3hpl11cConfigFile4LoadEv" config_load[this, _c]() -> bool => load(this);
    "_ZN3hpl11cConfigFile4SaveEv" config_save[this, _c]() -> bool => save(this);
    "_ZN3hpl11cConfigFile9SetStringERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_S8_" config_set_string[this, c](l: *const CxxStr, n: *const CxxStr, v: *const CxxStr) => c.set(CxxStr::bytes(l), CxxStr::bytes(n), CxxStr::bytes(v));
    "_ZN3hpl11cConfigFile6SetIntERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_i" config_set_int[this, c](l: *const CxxStr, n: *const CxxStr, v: i32) => c.set_int(CxxStr::bytes(l), CxxStr::bytes(n), v);
    "_ZN3hpl11cConfigFile8SetFloatERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_f" config_set_float[this, c](l: *const CxxStr, n: *const CxxStr, v: f32) => c.set_float(CxxStr::bytes(l), CxxStr::bytes(n), v);
    "_ZN3hpl11cConfigFile7SetBoolERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_b" config_set_bool[this, c](l: *const CxxStr, n: *const CxxStr, v: bool) => c.set_bool(CxxStr::bytes(l), CxxStr::bytes(n), v);
    "_ZN3hpl11cConfigFile11SetVector2fERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_RKNS_8cVector2IfEE" config_set_vector2f[this, c](l: *const CxxStr, n: *const CxxStr, v: *const f32) => c.set_floats(CxxStr::bytes(l), CxxStr::bytes(n), values(v, 2));
    "_ZN3hpl11cConfigFile11SetVector3fERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_RKNS_8cVector3IfEE" config_set_vector3f[this, c](l: *const CxxStr, n: *const CxxStr, v: *const f32) => c.set_floats(CxxStr::bytes(l), CxxStr::bytes(n), values(v, 3));
    "_ZN3hpl11cConfigFile11SetVector2lERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_RKNS_8cVector2IiEE" config_set_vector2l[this, c](l: *const CxxStr, n: *const CxxStr, v: *const i32) => c.set_ints(CxxStr::bytes(l), CxxStr::bytes(n), values(v, 2));
    "_ZN3hpl11cConfigFile11SetVector3lERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_RKNS_8cVector3IiEE" config_set_vector3l[this, c](l: *const CxxStr, n: *const CxxStr, v: *const i32) => c.set_ints(CxxStr::bytes(l), CxxStr::bytes(n), values(v, 3));
    "_ZN3hpl11cConfigFile6GetIntERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_i" config_get_int[this, _c](l: *const CxxStr, n: *const CxxStr, d: i32) -> i32 => lookup(this, l, n).map_or(d, |v| string::to_int(v.as_ptr()));
    "_ZN3hpl11cConfigFile8GetFloatERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_f" config_get_float[this, _c](l: *const CxxStr, n: *const CxxStr, d: f32) -> f32 => lookup(this, l, n).map_or(d, |v| string::to_float(v.as_ptr()));
    "_ZN3hpl11cConfigFile7GetBoolERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_b" config_get_bool[this, _c](l: *const CxxStr, n: *const CxxStr, d: bool) -> bool => lookup(this, l, n).map_or(d, |v| string::to_bool(v.as_bytes()));
    "_ZN3hpl11cConfigFile8GetColorERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES8_RKNS_6cColorE" config_get_color[this, _c](l: *const CxxStr, n: *const CxxStr, d: *const Color) -> Color => {
        let d = *d;
        let [r, g, b, a] = floats_or(this, l, n, [d.r, d.g, d.b, d.a]);
        Color { r, g, b, a }
    };
}
