//! `cSomaLuxDialogHandler`: scripted dialogs as a state machine over voice subjects, pauses and
//! response options, driven by the game update.

use super::dump;
use super::host::{CallArg, Str, ops};
use super::voice_handler;
use crate::somasave::codec::{In, Out};
use crate::somascript::s2_as::Soma;
use std::collections::BTreeMap;

const EVENT_SET: i32 = 2;
const EVENT_ADD: i32 = 3;
const EVENT_EQUAL: i32 = 4;
const EVENT_LESS: i32 = 5;
const EVENT_GREATER: i32 = 6;
const EVENT_SCRIPT: i32 = 7;

#[derive(Clone)]
struct Event {
    kind: i32,
    val: i32,
    var: Vec<u8>,
    new_branch: Vec<u8>,
    only_end: bool,
}

#[derive(Clone)]
struct Item {
    subject: Vec<u8>,
    pause: f32,
    callback: Vec<u8>,
    events: Vec<Event>,
}

#[derive(Clone)]
struct Option_ {
    entry: Vec<u8>,
    branch: Vec<u8>,
    id: i32,
    callback: Vec<u8>,
}

#[derive(Clone, Default)]
struct Branch {
    name: Vec<u8>,
    next: Vec<u8>,
    items: Vec<Item>,
    options: Vec<Option_>,
}

#[derive(Clone)]
struct Dialog {
    uid: u64,
    name: Vec<u8>,
    callback: Vec<u8>,
    branches: Vec<Branch>,
    branch: i32,
    item: i32,
    waiting: bool,
    pause_left: f32,
    done: bool,
}

impl Dialog {
    fn new(name: &[u8], callback: Vec<u8>) -> Self {
        Self {
            uid: 0,
            name: name.to_vec(),
            callback,
            branches: Vec::new(),
            branch: -1,
            item: -1,
            waiting: false,
            pause_left: 0.0,
            done: false,
        }
    }

    fn find(&self, name: &[u8]) -> Option<i32> {
        self.branches
            .iter()
            .position(|b| b.name == name)
            .map(|i| i as i32)
    }

    fn cur_branch(&self) -> Option<&Branch> {
        usize::try_from(self.branch)
            .ok()
            .and_then(|i| self.branches.get(i))
    }

    fn cur_item(&self) -> Option<&Item> {
        let i = usize::try_from(self.item).ok()?;
        self.cur_branch()?.items.get(i)
    }
}

#[derive(Default)]
pub struct Dialogs {
    building: Option<Dialog>,
    pending_callback: Vec<u8>,
    active: Vec<Dialog>,
    vars: BTreeMap<Vec<u8>, i32>,
    next_uid: u64,
}

fn d() -> &'static mut Dialogs {
    &mut super::game::game().dialogs
}

fn building() -> &'static mut Dialog {
    d().building
        .get_or_insert_with(|| Dialog::new(b"", Vec::new()))
}

fn voice_present() -> bool {
    voice_handler::present()
}

fn script(decl: &str, args: &[CallArg], want_ret: bool) -> i32 {
    // SAFETY: `decl` and the argument strings are valid for the call.
    ops().map_or(-1, |h| unsafe {
        (h.script_call)(
            decl.as_ptr(),
            decl.len(),
            args.as_ptr(),
            args.len(),
            want_ret,
        )
    })
}

fn str_arg(s: &[u8]) -> CallArg {
    CallArg {
        kind: 0,
        i: 0,
        s: Str {
            p: s.as_ptr(),
            n: s.len(),
        },
    }
}

fn plain_arg(kind: u8, i: i32) -> CallArg {
    CallArg {
        kind,
        i,
        s: Str {
            p: std::ptr::null(),
            n: 0,
        },
    }
}

fn item_callback(func: &[u8], subject: &[u8], start: bool) {
    dump::text(
        b"DI",
        format!(
            "{} {} {}",
            String::from_utf8_lossy(func),
            String::from_utf8_lossy(subject),
            u8::from(start)
        )
        .as_bytes(),
    );
    if func.is_empty() {
        return;
    }
    script(
        &format!(
            "void {}(const tString&in, bool)",
            String::from_utf8_lossy(func)
        ),
        &[str_arg(subject), plain_arg(1, i32::from(start))],
        false,
    );
}

fn with<R>(uid: u64, f: impl FnOnce(&mut Dialog) -> R) -> Option<R> {
    d().active.iter_mut().find(|x| x.uid == uid).map(f)
}

fn on_done(token: u64) {
    with(token, |x| x.waiting = false);
}

fn start_item(uid: u64) {
    let Some(item) = with(uid, |x| x.cur_item().cloned()).flatten() else {
        return;
    };
    item_callback(&item.callback, &item.subject, true);
    if item.pause >= 0.0 {
        with(uid, |x| {
            x.pause_left = item.pause;
            x.waiting = false;
        });
        return;
    }
    play_item(uid);
}

fn play_item(uid: u64) {
    let Some(subject) = with(uid, |x| x.cur_item().map(|i| i.subject.clone())).flatten() else {
        return;
    };
    with(uid, |x| x.waiting = true);
    let ok = voice_present()
        && voice_handler::play(
            &subject,
            -1,
            b"",
            100,
            Some(Box::new(move || on_done(uid))),
            false,
        );
    if !ok {
        with(uid, |x| x.waiting = false);
    }
}

fn finish(uid: u64) {
    let Some((name, callback)) = with(uid, |x| {
        x.done = true;
        (x.name.clone(), x.callback.clone())
    }) else {
        return;
    };
    dump::text(
        b"DF",
        format!(
            "{} {}",
            String::from_utf8_lossy(&name),
            String::from_utf8_lossy(&callback)
        )
        .as_bytes(),
    );
    if !callback.is_empty() {
        script(
            &format!(
                "void {}(const tString&in)",
                String::from_utf8_lossy(&callback)
            ),
            &[str_arg(&name)],
            false,
        );
    }
}

fn end_branch(uid: u64) {
    let Some(b) = with(uid, |x| x.cur_branch().cloned()).flatten() else {
        return;
    };
    let mut next = b.next.clone();
    if let Some(opt) = b.options.first() {
        host_log(&format!(
            "SOMA dialog: auto-selected option '{}'\n",
            String::from_utf8_lossy(&opt.entry)
        ));
        dump::text(
            b"DO",
            format!(
                "{} {} {}",
                String::from_utf8_lossy(&opt.entry),
                String::from_utf8_lossy(&opt.branch),
                opt.id
            )
            .as_bytes(),
        );
        if !opt.callback.is_empty() {
            script(
                &format!(
                    "void {}(const tString&in,const tString&in,int)",
                    String::from_utf8_lossy(&opt.callback)
                ),
                &[str_arg(&b.name), str_arg(&opt.entry), plain_arg(2, opt.id)],
                false,
            );
        }
        next = opt.branch.clone();
    }
    if !next.is_empty()
        && let Some(Some(idx)) = with(uid, |x| x.find(&next))
    {
        with(uid, |x| {
            x.branch = idx;
            x.item = -1;
        });
        return;
    }
    finish(uid);
}

fn host_log(s: &str) {
    super::host::log(s.as_bytes());
}

fn check_event(uid: u64, item: &Item, e: &Event) -> bool {
    let cur = d().vars.get(&e.var).copied().unwrap_or(0);
    match e.kind {
        EVENT_SET => {
            d().vars.insert(e.var.clone(), e.val);
            false
        }
        EVENT_ADD => {
            *d().vars.entry(e.var.clone()).or_insert(0) += e.val;
            false
        }
        EVENT_EQUAL => cur == e.val,
        EVENT_LESS => cur < e.val,
        EVENT_GREATER => cur > e.val,
        EVENT_SCRIPT => {
            if e.var.is_empty() {
                return false;
            }
            let Some(branch) = with(uid, |x| x.cur_branch().map(|b| b.name.clone())).flatten()
            else {
                return false;
            };
            let line = if voice_present() {
                voice_handler::subject_line_count(&item.subject) - 1
            } else {
                -1
            };
            script(
                &format!(
                    "bool {}(const tString&in, const tString&in, int, const tString&in)",
                    String::from_utf8_lossy(&e.var)
                ),
                &[
                    str_arg(&branch),
                    str_arg(&item.subject),
                    plain_arg(2, line),
                    str_arg(&e.new_branch),
                ],
                true,
            ) > 0
        }
        _ => false,
    }
}

fn check_end_events(uid: u64) -> bool {
    let Some(item) = with(uid, |x| x.cur_item().cloned()).flatten() else {
        return false;
    };
    for e in &item.events {
        if !e.only_end || !check_event(uid, &item, e) {
            continue;
        }
        let idx = (!e.new_branch.is_empty())
            .then(|| with(uid, |x| x.find(&e.new_branch)).flatten())
            .flatten();
        match idx {
            Some(i) => {
                with(uid, |x| {
                    x.branch = i;
                    x.item = -1;
                });
            }
            None => finish(uid),
        }
        return true;
    }
    false
}

fn next_item(uid: u64) {
    while with(uid, |x| !x.done).unwrap_or(false) {
        let Some((b, item)) = with(uid, |x| (x.cur_branch().cloned(), x.item)) else {
            return;
        };
        let Some(b) = b else { return };
        if item >= 0
            && let Some(prev) = b.items.get(item as usize)
        {
            item_callback(&prev.callback, &prev.subject, false);
            if check_end_events(uid) {
                continue;
            }
        }
        let started = with(uid, |x| {
            x.item += 1;
            usize::try_from(x.item)
                .ok()
                .is_some_and(|i| i < b.items.len())
        })
        .unwrap_or(false);
        if started {
            start_item(uid);
            return;
        }
        end_branch(uid);
        if with(uid, |x| x.done).unwrap_or(true) {
            return;
        }
    }
}

pub fn update(dt: f32) {
    let uids: Vec<u64> = d().active.iter().map(|x| x.uid).collect();
    for uid in uids {
        let Some((done, pause, waiting)) = with(uid, |x| (x.done, x.pause_left, x.waiting)) else {
            continue;
        };
        if done {
            continue;
        }
        if pause > 0.0 {
            let left = with(uid, |x| {
                x.pause_left -= dt;
                x.pause_left
            })
            .unwrap_or(1.0);
            if left <= 0.0 {
                next_item(uid);
            }
        } else if !waiting {
            next_item(uid);
        }
    }
    d().active.retain(|x| !x.done);
}

pub fn stop_all() {
    for x in &mut d().active {
        x.done = true;
    }
    if voice_present() {
        voice_handler::stop_all();
    }
}

fn write_dialog(o: &mut Out, x: &Dialog) {
    o.u64(x.uid);
    o.str(&x.name);
    o.str(&x.callback);
    o.i32(x.branch);
    o.i32(x.item);
    o.bool(x.waiting);
    o.f32(x.pause_left);
    o.len(x.branches.len());
    for b in &x.branches {
        o.str(&b.name);
        o.str(&b.next);
        o.len(b.items.len());
        for it in &b.items {
            o.str(&it.subject);
            o.f32(it.pause);
            o.str(&it.callback);
            o.len(it.events.len());
            for e in &it.events {
                o.i32(e.kind);
                o.i32(e.val);
                o.str(&e.var);
                o.str(&e.new_branch);
                o.bool(e.only_end);
            }
        }
        o.len(b.options.len());
        for p in &b.options {
            o.str(&p.entry);
            o.str(&p.branch);
            o.i32(p.id);
            o.str(&p.callback);
        }
    }
}

fn read_dialog(i: &mut In) -> Dialog {
    let mut x = Dialog::new(b"", Vec::new());
    x.uid = i.u64();
    x.name = i.str().to_vec();
    x.callback = i.str().to_vec();
    x.branch = i.i32();
    x.item = i.i32();
    x.waiting = i.bool();
    x.pause_left = i.f32();
    for _ in 0..i.u32() {
        if !i.ok {
            break;
        }
        let mut b = Branch {
            name: i.str().to_vec(),
            next: i.str().to_vec(),
            ..Branch::default()
        };
        for _ in 0..i.u32() {
            if !i.ok {
                break;
            }
            let mut it = Item {
                subject: i.str().to_vec(),
                pause: i.f32(),
                callback: i.str().to_vec(),
                events: Vec::new(),
            };
            for _ in 0..i.u32() {
                if !i.ok {
                    break;
                }
                it.events.push(Event {
                    kind: i.i32(),
                    val: i.i32(),
                    var: i.str().to_vec(),
                    new_branch: i.str().to_vec(),
                    only_end: i.bool(),
                });
            }
            b.items.push(it);
        }
        for _ in 0..i.u32() {
            if !i.ok {
                break;
            }
            b.options.push(Option_ {
                entry: i.str().to_vec(),
                branch: i.str().to_vec(),
                id: i.i32(),
                callback: i.str().to_vec(),
            });
        }
        x.branches.push(b);
    }
    x
}

pub fn save_state() -> Vec<u8> {
    let mut o = Out::default();
    o.u64(d().next_uid);
    o.len(d().vars.len());
    for (k, v) in &d().vars {
        o.str(k);
        o.i32(*v);
    }
    let live: Vec<&Dialog> = d().active.iter().filter(|x| !x.done).collect();
    o.len(live.len());
    for x in live {
        write_dialog(&mut o, x);
    }
    o.s
}

pub fn restore_state(data: &[u8]) {
    let mut i = In::new(data);
    d().next_uid = i.u64();
    d().vars.clear();
    for _ in 0..i.u32() {
        if !i.ok {
            return;
        }
        let k = i.str().to_vec();
        d().vars.insert(k, i.i32());
    }
    d().active.clear();
    for _ in 0..i.u32() {
        let x = read_dialog(&mut i);
        if !i.ok {
            return;
        }
        d().active.push(x);
    }
    let waiting: Vec<u64> = d()
        .active
        .iter()
        .filter(|x| x.waiting)
        .map(|x| x.uid)
        .collect();
    for uid in waiting {
        play_item(uid);
    }
}

fn character_active(name: &[u8]) -> bool {
    if !voice_present() {
        return false;
    }
    if voice_handler::scene_involving_character(name) {
        return true;
    }
    d().active.iter().filter(|x| !x.done).any(|x| {
        x.branches
            .iter()
            .flat_map(|b| &b.items)
            .any(|i| !i.subject.is_empty() && voice_handler::subject_involves(&i.subject, name))
    })
}

fn begin(name: &[u8]) {
    let cb = std::mem::take(&mut d().pending_callback);
    d().building = Some(Dialog::new(name, cb));
}

fn end(start: &[u8]) {
    let mut dialog = d()
        .building
        .take()
        .unwrap_or_else(|| Dialog::new(b"", Vec::new()));
    if dialog.branches.is_empty() {
        return;
    }
    dialog.branch = 0;
    if !start.is_empty()
        && let Some(i) = dialog.find(start)
    {
        dialog.branch = i;
    }
    dialog.item = -1;
    d().next_uid += 1;
    dialog.uid = d().next_uid;
    let uid = dialog.uid;
    d().active.push(dialog);
    next_item(uid);
}

fn add_item(item: Item) {
    let b = building();
    if b.branches.is_empty() {
        b.branches.push(Branch::default());
    }
    if let Some(l) = b.branches.last_mut() {
        l.items.push(item);
    }
}

fn add_option(o: Option_) {
    if let Some(l) = building().branches.last_mut() {
        l.options.push(o);
    }
}

fn add_event(e: Event) {
    if let Some(i) = building()
        .branches
        .last_mut()
        .and_then(|b| b.items.last_mut())
    {
        i.events.push(e);
    }
}

pub(super) fn register(s: &Soma) {
    let t = "cLuxDialogHandler";
    s.method(t, "void Begin(const tString &in asName)", |fr| {
        begin(fr.str_arg(0));
    });
    s.method(t, "void End(const tString&in asStartBranch)", |fr| {
        end(fr.str_arg(0));
    });
    s.method(t, "void SetCallbackFunc(const tString&in asFunc)", |fr| {
        d().pending_callback = fr.str_arg(0).to_vec();
    });
    s.method(
        t,
        "void AddBranch(const tString&in asName, const tString&in asNextBranch)",
        |fr| {
            let b = Branch {
                name: fr.str_arg(0).to_vec(),
                next: fr.str_arg(1).to_vec(),
                ..Branch::default()
            };
            building().branches.push(b);
        },
    );
    s.method(
        t,
        "void AddBranchSubject(const tString&in asSubject, const tString&in asCallback)",
        |fr| {
            add_item(Item {
                subject: fr.str_arg(0).to_vec(),
                pause: -1.0,
                callback: fr.str_arg(1).to_vec(),
                events: Vec::new(),
            });
        },
    );
    s.method(
        t,
        "void AddBranchPause(float afTime, const tString&in asCallback)",
        |fr| {
            add_item(Item {
                subject: Vec::new(),
                pause: fr.arg::<f32>(0),
                callback: fr.str_arg(1).to_vec(),
                events: Vec::new(),
            });
        },
    );
    s.method(
        t,
        "void AddResponseOption(const tString &in asEntry, const tString&in asBranch,int alId, const tString&in asCallback)",
        |fr| {
            let o = Option_ {
                entry: fr.str_arg(0).to_vec(),
                branch: fr.str_arg(1).to_vec(),
                id: fr.arg::<i32>(2),
                callback: fr.str_arg(3).to_vec(),
            };
            add_option(o);
        },
    );
    s.method(
        t,
        "void AddBranchEvent(eLuxDialogBranchEvent aType, float afVar, const tString&in asVar, const tString&in asNewBranch, bool abOnlyCheckEndOfSubject)",
        |fr| {
            let e = Event {
                kind: fr.arg::<i32>(0),
                val: fr.arg::<f32>(1).round() as i32,
                var: fr.str_arg(2).to_vec(),
                new_branch: fr.str_arg(3).to_vec(),
                only_end: fr.arg::<bool>(4),
            };
            add_event(e);
        },
    );
    s.method(t, "bool CharacterIsActive(const tString&in asName)", |fr| {
        let n = fr.str_arg(0).to_vec();
        fr.ret::<bool>(character_active(&n));
    });
    s.method(t, "void Stop(const tString &in asName)", |fr| {
        let n = fr.str_arg(0).to_vec();
        for x in d().active.iter_mut().filter(|x| x.name == n) {
            x.done = true;
        }
    });
    s.method(t, "void StopAll()", |_| stop_all());
    s.method(t, "void SetVar(const tString&in asName, int alX)", |fr| {
        let (n, x) = (fr.str_arg(0).to_vec(), fr.arg::<i32>(1));
        d().vars.insert(n, x);
    });
    s.method(t, "void IncVar(const tString&in asName, int alX)", |fr| {
        let (n, x) = (fr.str_arg(0).to_vec(), fr.arg::<i32>(1));
        *d().vars.entry(n).or_insert(0) += x;
    });
    s.method(t, "int GetVar(const tString&in asName)", |fr| {
        let n = fr.str_arg(0).to_vec();
        fr.ret::<i32>(*d().vars.entry(n).or_insert(0));
    });
}

#[cfg(test)]
#[path = "dialog_tests.rs"]
mod tests;
