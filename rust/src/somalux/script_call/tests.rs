use super::super::s5c_game::TEST_OPS;
use super::*;
use crate::somascript::s2_as::testreg::{BUILT, REG};
use std::ffi::{c_char, c_int};

type P = *mut c_void;

struct Method {
    decl: &'static str,
    returns: i32,
    member: bool,
}

#[derive(Default)]
struct Vm {
    methods: Vec<&'static Method>,
    globals: Vec<&'static Method>,
    log: Vec<String>,
    state: i32,
    returned: u32,
    object: usize,
}

thread_local! {
    static VM: RefCell<Vm> = RefCell::default();
}

fn note(line: String) -> c_int {
    VM.with_borrow_mut(|vm| vm.log.push(line));
    0
}

fn log() -> Vec<String> {
    VM.with_borrow_mut(|vm| std::mem::take(&mut vm.log))
}

fn lookup(list: &[&'static Method], key: *const c_char, by_name: bool) -> P {
    let key = unsafe { CStr::from_ptr(key) }.to_str().unwrap();
    list.iter()
        .find(|m| {
            if by_name {
                m.decl
                    .split(['(', ' '])
                    .nth(1)
                    .is_some_and(|name| name == key)
            } else {
                m.decl == key
            }
        })
        .map_or(std::ptr::null_mut(), |m| std::ptr::from_ref(*m) as P)
}

fn method(f: P) -> &'static Method {
    unsafe { &*f.cast::<Method>() }
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as2_type_method_by_decl(_: P, d: *const c_char) -> P {
    VM.with_borrow(|vm| lookup(&vm.methods, d, false))
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as2_type_method_by_name(_: P, n: *const c_char) -> P {
    VM.with_borrow(|vm| lookup(&vm.methods, n, true))
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as2_type_module_func(_: P, d: *const c_char) -> P {
    VM.with_borrow(|vm| lookup(&vm.globals, d, false))
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as2_func_object_type(f: P) -> P {
    usize::from(method(f).member) as P
}

#[unsafe(no_mangle)]
unsafe extern "C" fn ohpl_as2_func_return(f: P, flags: *mut u32) -> c_int {
    unsafe { *flags = 0 };
    method(f).returns
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as2_func_decl(_: P, _: c_int, _: c_int, _: c_int) -> *const c_char {
    c"void cScr::Boom()".as_ptr()
}

#[unsafe(no_mangle)]
unsafe extern "C" fn ohpl_as_str_len(s: *const c_void) -> usize {
    unsafe { &*s.cast::<&[u8]>() }.len()
}

#[unsafe(no_mangle)]
unsafe extern "C" fn ohpl_as_str_data(s: *const c_void) -> *const c_char {
    unsafe { &*s.cast::<&[u8]>() }.as_ptr().cast()
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as2_str_dtor(_: P) {}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as3_request_ctx(_: P) -> P {
    1 as P
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as3_return_ctx(_: P, _: P) {}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as_ctx_prepare(_: P, f: P) -> c_int {
    note(format!("prepare {}", method(f).decl))
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as_ctx_set_object(_: P, o: P) -> c_int {
    let expected = VM.with_borrow(|vm| vm.object);
    note(format!("object {}", o as usize == expected))
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as2_ctx_set_arg_byte(_: P, i: u32, v: u8) -> c_int {
    note(format!("byte {i} {v}"))
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as_ctx_set_arg_dword(_: P, i: u32, v: u32) -> c_int {
    note(format!("dword {i} {v}"))
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as_ctx_set_arg_float(_: P, i: u32, v: f32) -> c_int {
    note(format!("float {i} {v}"))
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as_ctx_set_arg_object(_: P, i: u32, v: P) -> c_int {
    let text = BUILT.with_borrow(|b| b.iter().find(|s| s.0 == v as usize).map(|s| s.1.clone()));
    match text {
        Some(t) => note(format!("string {i} {}", String::from_utf8_lossy(&t))),
        None => {
            let first = unsafe { *v.cast::<f32>() };
            note(format!("vector {i} {first}"))
        }
    }
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as_ctx_execute(_: P) -> c_int {
    VM.with_borrow(|vm| vm.state)
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as_ctx_state(_: P) -> c_int {
    VM.with_borrow(|vm| vm.state)
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as_ctx_ret_dword(_: P) -> u32 {
    VM.with_borrow(|vm| vm.returned)
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as3_ctx_ret_byte(_: P) -> u8 {
    VM.with_borrow(|vm| vm.returned) as u8
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as_ctx_ret_float(_: P) -> f32 {
    VM.with_borrow(|vm| f32::from_bits(vm.returned))
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as_ctx_ret_object(_: P) -> P {
    static TEXT: &[u8] = b"door";
    std::ptr::from_ref(&TEXT).cast_mut().cast()
}

#[unsafe(no_mangle)]
extern "C" fn ohpl_as_ctx_exception_string(_: P) -> *const c_char {
    c"Null pointer access".as_ptr()
}

#[unsafe(no_mangle)]
unsafe extern "C" fn ohpl_as_ctx_exception_line(
    _: P,
    column: *mut c_int,
    section: *mut *const c_char,
) -> c_int {
    unsafe { (*column, *section) = (1, c"map.hps".as_ptr()) };
    7
}

struct Host {
    script: usize,
    errors: RefCell<Vec<Vec<u8>>>,
}

impl crate::somalux::s5c_game::Ops for Host {
    fn go(&self, op: u32, mut io: Io) -> (i32, Io) {
        if op == updater::OP && io.i[0] == SCRIPT_OF {
            io.p[0] = self.script as P;
        } else if op == updater::OP && io.i[0] == updater::sub::LOG {
            let line = unsafe { std::slice::from_raw_parts(io.s, io.n) };
            self.errors.borrow_mut().push(line.to_vec());
        }
        (0, io)
    }
}

struct Script {
    host: Rc<Host>,
    _object: Box<usize>,
    this: usize,
}

impl Script {
    fn new(this: usize, methods: &[&'static Method], globals: &[&'static Method]) -> Self {
        let object = Box::new(1usize);
        let script = std::ptr::from_ref(&*object) as usize;
        VM.with_borrow_mut(|vm| {
            *vm = Vm {
                methods: methods.to_vec(),
                globals: globals.to_vec(),
                object: script,
                ..Vm::default()
            }
        });
        let host = Rc::new(Host {
            script,
            errors: RefCell::default(),
        });
        TEST_OPS.with(|t| *t.borrow_mut() = Some(host.clone()));
        REG.with_borrow_mut(Vec::clear);
        register(Engine(std::ptr::null_mut()));
        Self {
            host,
            _object: object,
            this,
        }
    }

    fn call(&self, name: &str, args: &[P]) -> u64 {
        let mut ret = 0u64;
        let mut f = Frame::mock(self.this as P, (&raw mut ret).cast());
        for (i, &a) in args.iter().enumerate() {
            f.set_slot(i, a);
        }
        REG.with_borrow(|r| {
            let (_, _, native) = r
                .iter()
                .find(|e| {
                    e.0.as_deref() == Some(b"cLuxProp")
                        && String::from_utf8_lossy(&e.1).contains(&format!(" {name}("))
                })
                .unwrap();
            native(&f);
        });
        ret
    }

    fn call_named(&self, name: &str, text: &str) -> bool {
        let text: &[u8] = text.as_bytes();
        let mut ptr = std::ptr::from_ref(&text);
        self.call(name, &[(&raw mut ptr).cast()]) & 0xff != 0
    }
}

fn slot<T>(v: &mut T) -> P {
    std::ptr::from_mut(v).cast()
}

const BOOL: i32 = s2_as::TYPEID_BOOL;
const INT: i32 = s2_as::TYPEID_INT32;
const FLOAT: i32 = s2_as::TYPEID_FLOAT;
const OBJECT: i32 = s2_as::TYPEID_DOUBLE + 1;

static SUM: Method = Method {
    decl: "int Sum(int, float)",
    returns: INT,
    member: true,
};
static RATIO: Method = Method {
    decl: "float Ratio()",
    returns: FLOAT,
    member: true,
};
static OPEN: Method = Method {
    decl: "bool IsOpen()",
    returns: BOOL,
    member: true,
};
static NAME: Method = Method {
    decl: "tString Name()",
    returns: OBJECT,
    member: true,
};
static HELPER: Method = Method {
    decl: "void Helper()",
    returns: 0,
    member: false,
};

#[test]
fn arguments_reach_the_context_and_each_return_type_is_read_back() {
    let s = Script::new(0x100, &[&SUM, &RATIO, &OPEN, &NAME], &[]);
    assert!(s.call_named("ScriptPrepare", "Sum"));
    let (mut at, mut yes) = ([0i32, 1, 2, 3, 4], true);
    let (mut int, mut float) = (-2i32, 1.5f32);
    let text: &[u8] = b"key";
    let mut text_ptr = std::ptr::from_ref(&text);
    let v3 = Vector3f {
        x: 3.0,
        y: 0.0,
        z: 0.0,
    };
    let v2 = Vector2f { x: 4.0, y: 0.0 };
    let (mut v3_ptr, mut v2_ptr) = (&raw const v3, &raw const v2);
    s.call("SetArgBool", &[slot(&mut at[0]), slot(&mut yes)]);
    s.call("SetArgInt", &[slot(&mut at[1]), slot(&mut int)]);
    s.call("SetArgFloat", &[slot(&mut at[2]), slot(&mut float)]);
    s.call("SetArgString", &[slot(&mut at[3]), slot(&mut text_ptr)]);
    s.call("SetArgVector3f", &[slot(&mut at[4]), slot(&mut v3_ptr)]);
    s.call("SetArgVector2f", &[slot(&mut at[0]), slot(&mut v2_ptr)]);
    VM.with_borrow_mut(|vm| vm.returned = 42);
    assert_eq!(s.call("ScriptExecute", &[]) & 0xff, 1);
    assert_eq!(
        log(),
        [
            "prepare int Sum(int, float)",
            "object true",
            "byte 0 1",
            "dword 1 4294967294",
            "float 2 1.5",
            "string 3 key",
            "vector 4 3",
            "vector 0 4",
        ]
    );
    assert_eq!(s.call("GetReturnInt", &[]) as u32, 42);

    assert!(s.call_named("ScriptPrepare", "Ratio"));
    VM.with_borrow_mut(|vm| vm.returned = 0.25f32.to_bits());
    s.call("ScriptExecute", &[]);
    assert_eq!(f32::from_bits(s.call("GetReturnFloat", &[]) as u32), 0.25);
    assert_eq!(log(), ["prepare float Ratio()", "object true"]);

    assert!(s.call_named("ScriptPrepare", "IsOpen"));
    VM.with_borrow_mut(|vm| vm.returned = 1);
    s.call("ScriptExecute", &[]);
    assert_eq!(s.call("GetReturnBool", &[]) & 0xff, 1);

    assert!(s.call_named("ScriptPrepare", "Name"));
    s.call("ScriptExecute", &[]);
    BUILT.with_borrow_mut(Vec::clear);
    s.call("GetReturnString", &[]);
    assert_eq!(BUILT.with_borrow(|b| b[0].1.clone()), b"door");
}

#[test]
fn dollar_names_a_module_function_that_runs_without_an_object() {
    let s = Script::new(0x200, &[&SUM], &[&HELPER]);
    assert!(!s.call_named("ScriptPrepare", "void Helper()"));
    assert!(s.call_named("ScriptPrepare", "void $Helper()"));
    s.call("ScriptExecute", &[]);
    assert_eq!(log(), ["prepare void Helper()"]);
}

#[test]
fn a_missing_method_does_not_execute_and_exists_needs_the_declaration() {
    let s = Script::new(0x300, &[&SUM], &[]);
    assert!(s.call_named("ScriptMethodExists", "int Sum(int, float)"));
    assert!(!s.call_named("ScriptMethodExists", "Sum"));
    assert!(!s.call_named("ScriptPrepare", "Gone"));
    assert_eq!(s.call("ScriptExecute", &[]) & 0xff, 0);
    assert!(log().is_empty());
}

#[test]
fn a_script_exception_fails_the_call_and_is_logged() {
    let s = Script::new(0x400, &[&SUM], &[]);
    assert!(s.call_named("ScriptPrepare", "Sum"));
    VM.with_borrow_mut(|vm| vm.state = EXCEPTION);
    assert_eq!(s.call("ScriptExecute", &[]) & 0xff, 0);
    assert_eq!(
        *s.host.errors.borrow(),
        [
            b"SOMA script exception in void cScr::Boom(): 'Null pointer access' at map.hps:7"
                .to_vec()
        ]
    );
}

#[test]
fn class_filter_matches_empty_entity_class_or_script_class() {
    let script = || Some(b"cScrArea".to_vec());
    assert!(class_matches(b"", b"cLuxArea", || None));
    assert!(class_matches(b"cLuxArea", b"cLuxArea", || None));
    assert!(class_matches(b"cScrArea", b"cLuxArea", script));
    assert!(!class_matches(b"cScrProp", b"cLuxArea", script));
}
