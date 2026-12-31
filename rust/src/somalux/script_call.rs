use super::s5_input_ffi::Io;
use super::s5c_game::with_ops;
use super::updater;
use crate::somascript::s2_as::{self, Engine, Frame, Func, Soma, str_bytes};
use crate::types::{Vector2f, Vector3f};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, c_void};
use std::rc::Rc;

const SCRIPT_OF: i32 = 21;

const TYPES: [&str; 7] = [
    "cLuxMap",
    "iLuxEntity",
    "cLuxProp",
    "cLuxArea",
    "cLuxAgent",
    "cLuxCritter",
    "cLuxLiquidArea",
];

const FINISHED: i32 = 0;
const EXCEPTION: i32 = 3;

struct StdString(Box<[u64; 4]>);

impl StdString {
    fn new(b: &[u8]) -> Self {
        let mut mem = Box::new([0u64; 4]);
        unsafe { s2_as::ohpl_as2_str_ctor(mem.as_mut_ptr().cast(), b.as_ptr(), b.len()) };
        Self(mem)
    }

    fn ptr(&self) -> *mut c_void {
        self.0.as_ptr().cast_mut().cast()
    }
}

impl Drop for StdString {
    fn drop(&mut self) {
        unsafe { s2_as::ohpl_as2_str_dtor(self.ptr()) };
    }
}

enum Value {
    Byte(u8),
    Dword(u32),
    Float(f32),
    Str(StdString),
    Vec3(Box<Vector3f>),
    Vec2(Box<Vector2f>),
}

#[derive(Default, Clone)]
struct Prepared {
    obj: usize,
    func: usize,
    args: Vec<(u32, Rc<Value>)>,
    number: u32,
    float: f32,
    text: Vec<u8>,
}

thread_local! {
    static PREPARED: RefCell<HashMap<usize, Prepared>> = RefCell::default();
}

fn slot<R>(this: *mut c_void, f: impl FnOnce(&mut Prepared) -> R) -> R {
    PREPARED.with(|p| f(p.borrow_mut().entry(this as usize).or_default()))
}

fn script_of(this: *mut c_void, is_map: bool) -> *mut c_void {
    with_ops(|o| {
        let mut io = Io::new();
        io.i[0] = SCRIPT_OF;
        io.i[1] = is_map.into();
        io.p[1] = this;
        o.go(updater::OP, io).1.p[0]
    })
    .unwrap_or(std::ptr::null_mut())
}

fn find_method(obj: *mut c_void, decl: &[u8]) -> Option<Func> {
    let ty = unsafe { s2_as::object_type_of(obj) }?;
    match decl.iter().position(|&c| c == b'$') {
        Some(at) => {
            let mut global = decl.to_vec();
            global.remove(at);
            ty.module_function(&global)
        }
        None => ty.method(decl).or_else(|| ty.method_by_name(decl)),
    }
}

fn prepare(f: &Frame, is_map: bool) {
    let obj = script_of(f.this, is_map);
    let func = if obj.is_null() {
        None
    } else {
        find_method(obj, f.str_arg(0))
    };
    slot(f.this, |p| {
        *p = Prepared {
            obj: obj as usize,
            func: func.map_or(0, |x| x.0 as usize),
            ..Prepared::default()
        }
    });
    f.ret(func.is_some());
}

fn set_arg(f: &Frame, value: Value) {
    let index = f.arg::<i32>(0) as u32;
    slot(f.this, |p| p.args.push((index, Rc::new(value))));
}

struct Outcome {
    number: Option<u32>,
    float: Option<f32>,
    text: Option<Vec<u8>>,
}

fn report(ctx: *mut c_void, func: Func) {
    let mut section = std::ptr::null();
    let mut column = 0;
    let (what, line) = unsafe {
        let line = s2_as::ohpl_as_ctx_exception_line(ctx, &mut column, &mut section);
        (s2_as::ohpl_as_ctx_exception_string(ctx), line)
    };
    let text = |p: *const std::ffi::c_char| {
        if p.is_null() {
            "?".into()
        } else {
            unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
        }
    };
    let message = format!(
        "SOMA script exception in {}: '{}' at {}:{line}",
        String::from_utf8_lossy(&func.decl(true, false, false)),
        text(what),
        text(section),
    );
    with_ops(|o| updater::log_error(o, message.as_bytes()));
}

fn run(engine: *mut c_void, call: &Prepared) -> Option<Outcome> {
    let func = Func(call.func as *mut c_void);
    let mut out = Outcome {
        number: None,
        float: None,
        text: None,
    };
    unsafe {
        let ctx = s2_as::ohpl_as3_request_ctx(engine);
        s2_as::ohpl_as_ctx_prepare(ctx, func.0);
        if func.object_type().is_some() {
            s2_as::ohpl_as_ctx_set_object(ctx, call.obj as *mut c_void);
        }
        for (i, value) in &call.args {
            match &**value {
                Value::Byte(v) => s2_as::ohpl_as2_ctx_set_arg_byte(ctx, *i, *v),
                Value::Dword(v) => s2_as::ohpl_as_ctx_set_arg_dword(ctx, *i, *v),
                Value::Float(v) => s2_as::ohpl_as_ctx_set_arg_float(ctx, *i, *v),
                Value::Str(v) => s2_as::ohpl_as_ctx_set_arg_object(ctx, *i, v.ptr()),
                Value::Vec3(v) => {
                    s2_as::ohpl_as_ctx_set_arg_object(ctx, *i, (&raw const **v).cast_mut().cast())
                }
                Value::Vec2(v) => {
                    s2_as::ohpl_as_ctx_set_arg_object(ctx, *i, (&raw const **v).cast_mut().cast())
                }
            };
        }
        let ok = s2_as::ohpl_as_ctx_execute(ctx) == FINISHED;
        if ok {
            match func.return_type().0 {
                s2_as::TYPEID_FLOAT => out.float = Some(s2_as::ohpl_as_ctx_ret_float(ctx)),
                s2_as::TYPEID_BOOL | s2_as::TYPEID_INT8 | s2_as::TYPEID_UINT8 => {
                    out.number = Some(s2_as::ohpl_as3_ctx_ret_byte(ctx).into())
                }
                s2_as::TYPEID_INT32 | s2_as::TYPEID_UINT32 => {
                    out.number = Some(s2_as::ohpl_as_ctx_ret_dword(ctx))
                }
                id if id > s2_as::TYPEID_DOUBLE => {
                    let object = s2_as::ohpl_as_ctx_ret_object(ctx);
                    if !object.is_null() {
                        out.text = Some(str_bytes(object).to_vec());
                    }
                }
                _ => {}
            }
        } else if s2_as::ohpl_as_ctx_state(ctx) == EXCEPTION {
            report(ctx, func);
        }
        s2_as::ohpl_as3_return_ctx(engine, ctx);
        ok.then_some(out)
    }
}

fn execute(f: &Frame, engine: *mut c_void) {
    let call = slot(f.this, |p| p.clone());
    let outcome = (call.func != 0).then(|| run(engine, &call)).flatten();
    f.ret(outcome.is_some());
    if let Some(out) = outcome {
        slot(f.this, |p| {
            p.number = out.number.unwrap_or(p.number);
            p.float = out.float.unwrap_or(p.float);
            if let Some(text) = out.text {
                p.text = text;
            }
        });
    }
}

fn register_type(s: &Soma, ty: &'static str) {
    let engine = s.0.0 as usize;
    let is_map = ty == "cLuxMap";
    let m = |decl: &str, f: Box<dyn Fn(&Frame)>| s.method_new(ty, decl, f);
    m(
        "bool ScriptPrepare(const tString&in asMethod)",
        Box::new(move |f| prepare(f, is_map)),
    );
    m(
        "bool ScriptPrepareFast(const tString&in asMethod, int alId)",
        Box::new(move |f| prepare(f, is_map)),
    );
    m(
        "bool ScriptExecute()",
        Box::new(move |f| execute(f, engine as *mut c_void)),
    );
    m(
        "bool ScriptMethodExists(const tString&in asMethod)",
        Box::new(move |f| {
            let obj = script_of(f.this, is_map);
            let found = !obj.is_null()
                && unsafe { s2_as::object_type_of(obj) }
                    .is_some_and(|t| t.has_method(f.str_arg(0)));
            f.ret(found);
        }),
    );
    m(
        "void SetArgBool(int alArgNum, bool abVal)",
        Box::new(|f| set_arg(f, Value::Byte(f.arg(1)))),
    );
    m(
        "void SetArgInt(int alArg, int alX)",
        Box::new(|f| set_arg(f, Value::Dword(f.arg(1)))),
    );
    m(
        "void SetArgFloat(int alArg, float afX)",
        Box::new(|f| set_arg(f, Value::Float(f.arg(1)))),
    );
    m(
        "void SetArgString(int alArg, const tString &in asStr)",
        Box::new(|f| set_arg(f, Value::Str(StdString::new(f.str_arg(1))))),
    );
    m(
        "void SetArgVector3f(int alArg, const cVector3f &in avX)",
        Box::new(|f| set_arg(f, Value::Vec3(Box::new(*f.rf(1))))),
    );
    m(
        "void SetArgVector2f(int alArg, const cVector2f &in avX)",
        Box::new(|f| set_arg(f, Value::Vec2(Box::new(*f.rf(1))))),
    );
    m(
        "bool GetReturnBool()",
        Box::new(|f| f.ret(slot(f.this, |p| p.number) != 0)),
    );
    m(
        "int GetReturnInt()",
        Box::new(|f| f.ret(slot(f.this, |p| p.number) as i32)),
    );
    m(
        "float GetReturnFloat()",
        Box::new(|f| f.ret(slot(f.this, |p| p.float))),
    );
    m(
        "tString GetReturnString()",
        Box::new(|f| f.ret_string(&slot(f.this, |p| p.text.clone()))),
    );
}

pub fn register(engine: Engine) {
    let s = Soma(engine);
    s.func(
        "void cLux_DeloadMap(const tString&in asTransferArea)",
        |f| {
            with_ops(|o| updater::deload(o, f.str_arg(0)));
        },
    );
    for ty in TYPES {
        register_type(&s, ty);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_slx_register_script_calls(engine: *mut c_void) {
    register(Engine(engine));
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_slx_entity_is_class(
    class: *const u8,
    class_n: usize,
    name: *const u8,
    name_n: usize,
    script: *mut c_void,
) -> bool {
    let (class, name) = unsafe {
        (
            std::slice::from_raw_parts(class, class_n),
            std::slice::from_raw_parts(name, name_n),
        )
    };
    class_matches(class, name, || script_class(script))
}

fn script_class(script: *mut c_void) -> Option<Vec<u8>> {
    if script.is_null() {
        return None;
    }
    unsafe { s2_as::object_type_of(script) }.map(|t| t.name())
}

fn class_matches(
    class: &[u8],
    name: &[u8],
    script_class: impl FnOnce() -> Option<Vec<u8>>,
) -> bool {
    class.is_empty() || class == name || script_class().is_some_and(|c| c == class)
}

#[cfg(test)]
mod tests {
    use super::class_matches;

    #[test]
    fn class_filter_matches_empty_entity_class_or_script_class() {
        let script = || Some(b"cScrArea".to_vec());
        assert!(class_matches(b"", b"cLuxArea", || None));
        assert!(class_matches(b"cLuxArea", b"cLuxArea", || None));
        assert!(class_matches(b"cScrArea", b"cLuxArea", script));
        assert!(!class_matches(b"cScrProp", b"cLuxArea", script));
    }
}
