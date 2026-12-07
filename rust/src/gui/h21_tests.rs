use super::g2_popup::{self as g2, G2Popup};
use super::h21_ffi::{TEST_HOST, TEST_SLOT, ohpl_h21_log_start, ohpl_h21_log_write};
use super::h21_log::{Ids, fmt_cmd};
use super::h21_popup::{self as pop, Cmd, Host, Hx, Popup, Ret};
use super::set::Msg;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

struct Mock {
    lines: Vec<String>,
    ffi: bool,
    st: RefCell<St>,
}

struct St {
    pos: usize,
    ids: Ids,
    popups: HashMap<usize, Rc<Popup>>,
    g2s: HashMap<usize, *mut G2Popup>,
    raws: HashMap<usize, usize>,
    freed: HashMap<usize, usize>,
    strs: Vec<Box<[u32]>>,
}

fn parse_hex(s: &str) -> Vec<u32> {
    s.split(',')
        .filter(|x| !x.is_empty())
        .map(|x| u32::from_str_radix(x, 16).unwrap_or(0))
        .collect()
}

fn kv<'a>(line: &'a str, key: &str) -> &'a str {
    line.split(' ')
        .find_map(|t| t.strip_prefix(key).and_then(|r| r.strip_prefix('=')))
        .unwrap_or("")
}

fn num(line: &str, key: &str) -> usize {
    kv(line, key).parse().unwrap_or(0)
}

impl Mock {
    fn line(&self) -> String {
        let pos = self.st.borrow().pos;
        self.lines.get(pos).cloned().unwrap_or_default()
    }

    fn advance(&self) {
        self.st.borrow_mut().pos += 1;
    }

    fn raw(&self, k: usize) -> usize {
        if !self.ffi || k == 0 {
            return k;
        }
        *self.st.borrow_mut().raws.entry(k).or_insert(k << 4 | 1)
    }

    fn id(&self, k: usize) -> usize {
        let raw = self.raw(k);
        let got = self.st.borrow_mut().ids.id(raw);
        assert_eq!(got, k, "id order diverged");
        raw
    }

    fn arg(&self, line: &str, key: &str) -> usize {
        self.raw(num(line, key))
    }

    fn g2(&self, line: &str) -> *mut G2Popup {
        *self.st.borrow().g2s.get(&num(line, "p")).expect("popup")
    }

    fn ids_of(&self, line: &str, keys: &[&str]) {
        for t in line.split(' ') {
            for k in keys {
                if let Some(v) = t.strip_prefix(k).and_then(|r| r.strip_prefix('=')) {
                    for x in v.split(',') {
                        self.id(x.parse().unwrap_or(0));
                    }
                }
            }
        }
    }

    fn popup(&self, k: usize) -> Rc<Popup> {
        self.st.borrow().popups.get(&k).cloned().expect("popup")
    }

    fn parse_ret(&self, line: &str) -> Ret {
        let mut r = Ret::default();
        for t in line.split(' ').skip(1) {
            if let Some(v) = t.strip_prefix("w=") {
                r.w = self.id(v.parse().unwrap_or(0));
            } else if let Some(v) = t.strip_prefix("i=") {
                r.i = v.parse().unwrap_or(0);
            } else if let Some(v) = t.strip_prefix("f=") {
                for (k, x) in v.split(',').enumerate() {
                    if let Some(d) = r.f.get_mut(k) {
                        *d = f32::from_bits(u32::from_str_radix(x, 16).unwrap_or(0));
                    }
                }
            } else if let Some(v) = t.strip_prefix("s=") {
                for (k, x) in v.split(';').enumerate() {
                    if x == "-" {
                        continue;
                    }
                    let b: Box<[u32]> = parse_hex(x).into_boxed_slice();
                    if let (Some(p), Some(n)) = (r.s.get_mut(k), r.n.get_mut(k)) {
                        *p = b.as_ptr();
                        *n = b.len();
                    }
                    self.st.borrow_mut().strs.push(b);
                }
            }
        }
        r
    }

    fn expect_result(&self, got: &str) {
        let line = self.line();
        assert_eq!(line, format!("= {got}"), "entry result");
        self.advance();
    }

    /// Runs the entry point at the cursor, with its nested host traffic.
    fn entry(&self) {
        let line = self.line();
        self.advance();
        let name = line.split(' ').nth(1).unwrap_or("").to_owned();
        self.ids_of(&line, &["target", "dest", "cb", "w", "p"]);
        let h = Hx(self);
        let cb = || {
            let v: Vec<usize> = kv(&line, "cb")
                .split(',')
                .map(|x| self.raw(x.parse().unwrap_or(0)))
                .collect();
            [
                v.first().copied().unwrap_or(0),
                v.get(1).copied().unwrap_or(0),
            ]
        };
        if self.ffi {
            return unsafe { self.entry_ffi(&name, &line, cb()) };
        }
        match name.as_str() {
            "msgbox_new" => {
                let p = pop::msgbox_new(
                    &h,
                    &parse_hex(kv(&line, "l")),
                    &parse_hex(kv(&line, "t")),
                    &parse_hex(kv(&line, "b1")),
                    &parse_hex(kv(&line, "b2")),
                    cb(),
                );
                self.new_result(p);
            }
            "color_new" => {
                let p = pop::color_new(&h, num(&line, "dest"), cb());
                self.new_result(p);
            }
            "fp_new" => {
                let kind = kv(&line, "kind").parse().unwrap_or(0);
                let p = pop::fp_new(
                    &h,
                    kind,
                    &parse_hex(kv(&line, "path")),
                    &parse_hex(kv(&line, "name")),
                    cb(),
                );
                self.new_result(p);
            }
            "kb_new" => {
                let p = pop::kb_new(&h, num(&line, "target"));
                self.new_result(p);
            }
            "event" => {
                let p = self.popup(num(&line, "p"));
                let d = Msg::with_val(kv(&line, "val").parse().unwrap_or(0));
                let r = p.event(
                    &h,
                    kv(&line, "tag").parse().unwrap_or(0),
                    num(&line, "w"),
                    &d,
                );
                self.expect_result(&format!("ret={}", u8::from(r)));
            }
            "destroy" => {
                let k = num(&line, "p");
                self.popup(k).destroy(&h);
                self.st.borrow_mut().popups.remove(&k);
                self.expect_result("ok");
            }
            "set_destroy_callback" => {
                let c = cb();
                self.popup(num(&line, "p")).set_destroy_callback(c[0], c[1]);
                self.expect_result("ok");
            }
            "set_next_focus" => {
                self.popup(num(&line, "p")).set_next_focus(num(&line, "w"));
                self.expect_result("ok");
            }
            "set_kill_on_escape" => {
                self.popup(num(&line, "p"))
                    .set_kill_on_escape(&h, num(&line, "x") != 0);
                self.expect_result("ok");
            }
            "kill_on_escape" => {
                let r = self.popup(num(&line, "p")).kill_on_escape(&h);
                self.expect_result(&format!("ret={}", u8::from(r)));
            }
            "fp_init" => {
                self.popup(num(&line, "p")).fp_init(&h);
                self.expect_result("ok");
            }
            "fp_set_save_dest" => {
                self.popup(num(&line, "p"))
                    .fp_set_save_dest(&h, &parse_hex(kv(&line, "name")));
                self.expect_result("ok");
            }
            "fp_on_add_filter" => {
                self.popup(num(&line, "p")).fp_on_add_filter(&h);
                self.expect_result("ok");
            }
            "fp_on_navigate" => {
                self.popup(num(&line, "p")).fp_on_navigate(&h);
                self.expect_result("ok");
            }
            other => panic!("unknown entry {other}"),
        }
    }

    unsafe fn entry_ffi(&self, name: &str, line: &str, cb: [usize; 2]) {
        let hexs = |k: &str| parse_hex(kv(line, k));
        let ret = |r: bool| self.expect_result(&format!("ret={}", u8::from(r)));
        let (l, t, a, b) = (hexs("l"), hexs("t"), hexs("b1"), hexs("b2"));
        let (path, file) = (hexs("path"), hexs("name"));
        if name.ends_with("_new") {
            self.reuse_freed_slot();
        }
        unsafe {
            let p = || self.g2(line);
            match name {
                "msgbox_new" => {
                    return self.new_ffi(g2::ohpl_g2_popup_msgbox(
                        0,
                        0,
                        l.as_ptr(),
                        l.len(),
                        t.as_ptr(),
                        t.len(),
                        a.as_ptr(),
                        a.len(),
                        b.as_ptr(),
                        b.len(),
                        cb[0],
                        cb[1],
                    ));
                }
                "color_new" => {
                    let dest = self.arg(line, "dest");
                    return self.new_ffi(g2::ohpl_g2_popup_color(0, 0, dest, cb[0], cb[1]));
                }
                "fp_new" => {
                    let kind = kv(line, "kind").parse().unwrap_or(0);
                    return self.new_ffi(g2::ohpl_g2_popup_filepicker(
                        0,
                        0,
                        kind,
                        path.as_ptr(),
                        path.len(),
                        file.as_ptr(),
                        file.len(),
                        false,
                        cb[0],
                        cb[1],
                    ));
                }
                "kb_new" => {
                    return self.new_ffi(g2::ohpl_g2_popup_kb(0, 0, self.arg(line, "target")));
                }
                "event" => {
                    let b = g2::ohpl_g2_popup_binding(p(), kv(line, "tag").parse().unwrap_or(0));
                    let d = Msg::with_val(kv(line, "val").parse().unwrap_or(0));
                    return ret(g2::ohpl_g2_popup_dispatch(b, self.arg(line, "w"), &d));
                }
                "kill_on_escape" => return ret(g2::ohpl_g2_popup_kill_on_escape(p())),
                "destroy" => {
                    let k = p();
                    let id = num(line, "p");
                    let mut st = self.st.borrow_mut();
                    st.g2s.remove(&id);
                    if let Some(&slot) = st.raws.get(&id) {
                        st.freed.insert(id, slot);
                    }
                    drop(st);
                    g2::ohpl_g2_popup_free(k);
                }
                "set_destroy_callback" => g2::ohpl_g2_popup_add_destroy_cb(p(), cb[0], cb[1]),
                "set_next_focus" => g2::ohpl_g2_popup_set_next_focus(p(), self.arg(line, "w")),
                "set_kill_on_escape" => {
                    g2::ohpl_g2_popup_set_kill_on_escape(p(), num(line, "x") != 0);
                }
                "fp_init" => g2::ohpl_g2_popup_fp_init(p()),
                "fp_set_save_dest" => g2::ohpl_g2_popup_fp_save_dest(
                    p(),
                    std::ptr::null_mut(),
                    file.as_ptr(),
                    file.len(),
                ),
                "fp_on_add_filter" => g2::ohpl_g2_popup_on_add_filter(p()),
                "fp_on_navigate" => g2::ohpl_g2_popup_on_navigate(p()),
                other => panic!("unknown entry {other}"),
            }
        }
        self.expect_result("ok");
    }

    unsafe fn new_ffi(&self, p: *mut G2Popup) {
        let k = self.result_id();
        let st = unsafe { g2::state(p) } as usize;
        self.st.borrow_mut().raws.insert(k, st);
        self.id(k);
        self.st.borrow_mut().g2s.insert(k, p);
    }

    fn reuse_freed_slot(&self) {
        let k = self.lines[self.st.borrow().pos..]
            .iter()
            .find_map(|l| l.strip_prefix("= p="))
            .and_then(|r| r.parse().ok())
            .expect("p id");
        if let Some(slot) = self.st.borrow_mut().freed.remove(&k) {
            TEST_SLOT.with(|s| s.set(Some(slot as *mut Popup)));
        }
    }

    fn result_id(&self) -> usize {
        let line = self.line();
        self.advance();
        line.strip_prefix("= p=")
            .and_then(|r| r.parse().ok())
            .expect("p id")
    }

    fn new_result(&self, p: Popup) {
        let k = self.result_id();
        self.id(k);
        self.st.borrow_mut().popups.insert(k, Rc::new(p));
    }
}

impl Host for Mock {
    fn exec(&self, c: &Cmd) -> Ret {
        let want = self.line();
        let got = fmt_cmd(c, &mut self.st.borrow_mut().ids);
        assert_eq!(got, want, "command {}", self.st.borrow().pos);
        self.advance();
        while self.line().starts_with("ev ") {
            self.entry();
        }
        let line = self.line();
        assert!(line.starts_with("< "), "expected a return, got {line}");
        self.advance();
        self.parse_ret(&line)
    }
}

fn mock(text: &str, ffi: bool) -> Mock {
    Mock {
        lines: text.lines().map(str::to_owned).collect(),
        ffi,
        st: RefCell::new(St {
            pos: 0,
            ids: Ids::default(),
            popups: HashMap::new(),
            g2s: HashMap::new(),
            raws: HashMap::new(),
            freed: HashMap::new(),
            strs: Vec::new(),
        }),
    }
}

fn run(mock: &Mock) -> usize {
    let mut entries = 0;
    while !mock.line().is_empty() {
        assert!(mock.line().starts_with("ev "), "stray line {}", mock.line());
        mock.entry();
        entries += 1;
    }
    entries
}

fn replay(path: &Path) -> usize {
    run(&mock(
        &std::fs::read_to_string(path).expect("cassette"),
        false,
    ))
}

fn replay_ffi(path: &Path) -> (usize, String) {
    let text = std::fs::read_to_string(path).expect("cassette");
    let m = mock(&text, true);
    let host: &dyn Host = &m;
    TEST_HOST.with(|h| h.set(Some(std::ptr::from_ref(host))));
    ohpl_h21_log_start();
    let entries = run(&m);
    TEST_HOST.with(|h| h.set(None));
    let out = std::env::temp_dir().join(format!(
        "ohpl-h21-{}-{}",
        std::process::id(),
        path.file_name().and_then(|n| n.to_str()).unwrap_or("")
    ));
    let c = std::ffi::CString::new(out.to_str().expect("utf-8 path")).expect("path");
    assert!(unsafe { ohpl_h21_log_write(c.as_ptr()) }, "log write");
    let log = std::fs::read_to_string(&out).expect("log");
    let _ = std::fs::remove_file(&out);
    (entries, log)
}

fn cassettes() -> Vec<std::path::PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/H21");
    let mut v: Vec<_> = std::fs::read_dir(dir)
        .expect("golden dir")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("cassette_"))
        })
        .collect();
    v.sort();
    v
}

#[test]
fn cassettes_replay() {
    let all = cassettes();
    assert!(all.len() >= 5, "missing cassettes");
    let entries: usize = all.iter().map(|p| replay(p)).sum();
    assert!(entries > 100, "only {entries} entry points replayed");
}

const ALONE_ENV: &str = "OHPL_H21_ALONE";

#[test]
#[ignore = "open-hpl-v1no: popup ids follow heap address reuse, flaky under parallel load"]
fn cassettes_replay_through_g2_popup() {
    if std::env::var_os(ALONE_ENV).is_some() {
        return replay_all_through_g2_popup();
    }
    let name = "gui::h21_tests::cassettes_replay_through_g2_popup";
    for tunables in ["", "glibc.malloc.tcache_count=0"] {
        let out = std::process::Command::new(std::env::current_exe().expect("test binary"))
            .args(["--exact", name, "--test-threads=1", "--nocapture"])
            .env(ALONE_ENV, "1")
            .env("GLIBC_TUNABLES", tunables)
            .output()
            .expect("spawn test binary");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success() && stdout.contains("1 passed"),
            "GLIBC_TUNABLES={tunables}: {stdout}{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

fn replay_all_through_g2_popup() {
    let all = cassettes();
    assert!(all.len() >= 5, "missing cassettes");
    let mut entries = 0;
    for p in &all {
        let (n, log) = replay_ffi(p);
        let want = std::fs::read_to_string(p).expect("cassette");
        assert_eq!(log, want, "h21_ffi log of {}", p.display());
        entries += n;
    }
    assert!(entries > 100, "only {entries} entry points replayed");
}

#[test]
fn abi_layout() {
    assert_eq!(std::mem::size_of::<Cmd>(), 136);
    assert_eq!(std::mem::size_of::<Ret>(), 80);
    assert_eq!(std::mem::align_of::<Cmd>(), 8);
}
