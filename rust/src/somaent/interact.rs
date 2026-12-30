use super::driver::Arg;
use super::ent_core::Id;
use super::logic::interact_connection_input;
use super::natives::{core_at, host};
use crate::somalux::scriptable::easing;
use crate::somascript::s2_as::Soma;
use std::ffi::c_void;

#[derive(Clone)]
pub(super) struct Link {
    name: Vec<u8>,
    prop: Id,
    invert: bool,
    easing: i32,
}

fn links<'a>(ent: *mut c_void) -> &'a mut Vec<Link> {
    unsafe { &mut (*(host().names)(ent)).links }
}

fn add(ent: *mut c_void, name: &[u8], prop: *mut c_void, invert: bool, easing: i32) {
    if prop.is_null() {
        return;
    }
    links(ent).push(Link {
        name: name.to_vec(),
        prop: core_at(prop).mID,
        invert,
        easing,
    });
}

fn remove(ent: *mut c_void, name: &[u8]) {
    links(ent).retain(|l| l.name != name);
}

fn prop_of(ent: *mut c_void, id: Id) -> Option<*mut c_void> {
    let h = host();
    let map = unsafe { (h.map_or_current)(ent) };
    if map == 0 {
        return None;
    }
    let prop = unsafe { &*(h.roster)(map) }.by_id(id);
    (prop != 0).then_some(prop as *mut c_void)
}

fn update_leader(ent: *mut c_void) {
    let own = core_at(ent).mID;
    core_at(ent).mInteractLeaderID = own;
    for link in links(ent).clone() {
        let Some(prop) = prop_of(ent, link.prop) else {
            continue;
        };
        core_at(prop).mInteractLeaderID = own;
        let through = core_at(prop).mID;
        for next in links(prop).clone() {
            if let Some(far) = prop_of(ent, next.prop).filter(|&p| p != ent) {
                core_at(far).mInteractLeaderID = through;
            }
        }
    }
}

fn change_state(ent: *mut c_void, t: f32) {
    let own = core_at(ent).mID;
    for link in links(ent).clone() {
        let state = easing(link.easing, interact_connection_input(t, link.invert));
        let Some(prop) = prop_of(ent, link.prop) else {
            continue;
        };
        let c = core_at(prop);
        c.mfInteractConnectionState = state;
        if c.mInteractLeaderID == Id::default() {
            c.mInteractLeaderID = own;
        }
        if c.mInteractLeaderID == own {
            super::actions::script_call(
                prop,
                "void OnInteractConnectionStateChange(cLuxProp@ apProp, float afT)",
                &[Arg::address(ent), Arg::float(state)],
                std::ptr::null_mut(),
            );
        }
    }
}

pub(super) fn register(s: &Soma) {
    s.method(
        "cLuxProp",
        "void AddInteractConnection(const tString&in asName, cLuxProp@ apProp, bool abInvert, eEasing aEasing=eEasing_Linear)",
        |f| {
            add(f.this, f.str_arg(0), f.handle_arg(1), f.arg(2), f.arg(3));
            f.release_handles();
        },
    );
    s.method("cLuxProp", "int GetInteractConnectionNum()", |f| {
        f.ret(links(f.this).len() as i32)
    });
    s.method(
        "cLuxProp",
        "void RemoveInteractConnection(const tString&in asName)",
        |f| remove(f.this, f.str_arg(0)),
    );
    s.method("cLuxProp", "void RemoveAllInteractConnections()", |f| {
        links(f.this).clear()
    });
    s.method("cLuxProp", "void UpdateInteractConnectionLeader()", |f| {
        update_leader(f.this)
    });
    s.method(
        "cLuxProp",
        "void ChangeInteractConnectionState(float afT)",
        |f| change_state(f.this, f.arg(0)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::somaent::driver::tests::take;
    use crate::somaent::fake::FakeEnt;
    use crate::somalux::roster::Roster;

    fn prop(map: &mut Roster, name: &str, id: i32) -> Box<FakeEnt> {
        let mut e = Box::new(FakeEnt::named(name));
        e.core.mID.b = id;
        e.map = std::ptr::from_mut(map) as usize;
        e.join(map);
        e
    }

    #[test]
    fn leader_drives_its_connections_and_their_neighbours_only() {
        let mut map = Roster::default();
        let mut a = prop(&mut map, "a", 1);
        let mut b = prop(&mut map, "b", 2);
        let mut c = prop(&mut map, "c", 3);
        let mut d = prop(&mut map, "d", 4);
        add(a.ptr(), b"ab", b.ptr(), false, 0);
        add(b.ptr(), b"ba", a.ptr(), false, 0);
        add(b.ptr(), b"bc", c.ptr(), false, 0);
        add(c.ptr(), b"cd", d.ptr(), false, 0);
        update_leader(a.ptr());
        let leaders = [&a, &b, &c, &d].map(|e| e.core.mInteractLeaderID.b);
        assert_eq!(leaders, [1, 1, 2, 0]);
    }

    #[test]
    fn state_reaches_only_props_that_follow_this_leader() {
        let mut map = Roster::default();
        let mut a = prop(&mut map, "a", 1);
        let mut b = prop(&mut map, "b", 2);
        let mut c = prop(&mut map, "c", 3);
        c.core.mInteractLeaderID.b = 9;
        add(a.ptr(), b"ab", b.ptr(), true, 0);
        add(a.ptr(), b"ac", c.ptr(), false, 0);
        take();
        change_state(a.ptr(), 0.25);
        let states = [&b, &c].map(|e| e.core.mfInteractConnectionState);
        assert_eq!(states, [0.75, 0.25]);
        assert_eq!(b.core.mInteractLeaderID.b, 1);
        let call = format!(
            "call void OnInteractConnectionStateChange(cLuxProp@ apProp, float afT) @{} 0.75",
            a.ptr() as usize
        );
        assert_eq!(take(), [call]);
        change_state(a.ptr(), 2.0);
        assert_eq!(b.core.mfInteractConnectionState, 0.0);
    }

    #[test]
    fn state_follows_the_easing_of_its_link() {
        let mut map = Roster::default();
        let mut a = prop(&mut map, "a", 1);
        let mut b = prop(&mut map, "b", 2);
        add(a.ptr(), b"ab", b.ptr(), true, 1);
        change_state(a.ptr(), 0.75);
        assert_eq!(b.core.mfInteractConnectionState, easing(1, 0.25));
        assert_ne!(b.core.mfInteractConnectionState, 0.25);
        take();
    }

    #[test]
    fn connections_are_removed_by_exact_name() {
        let mut map = Roster::default();
        let mut a = prop(&mut map, "a", 1);
        let mut b = prop(&mut map, "b", 2);
        add(a.ptr(), b"x", b.ptr(), false, 0);
        add(a.ptr(), b"xy", b.ptr(), false, 0);
        add(a.ptr(), b"none", std::ptr::null_mut(), false, 0);
        remove(a.ptr(), b"x");
        assert_eq!(links(a.ptr()).len(), 1);
        assert_eq!(links(a.ptr())[0].name, b"xy");
    }
}
