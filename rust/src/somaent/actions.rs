use super::driver::{Arg, Text};
use super::logic;
use super::natives::{core_at, ent_at, host};
use crate::somalux::s5c_game::ohpl_s5c_game_interact_distance;
use std::ffi::c_void;

fn script_call(ent: *mut c_void, decl: &str, args: &[Arg], ret: *mut bool) {
    let decl = Text::new(decl.as_bytes());
    unsafe { (host().call_entity)(ent, decl, args.as_ptr(), args.len(), ret) };
}

pub(super) fn max_interact_distance(ent: *mut c_void) -> f32 {
    let c = core_at(ent);
    logic::max_interact_distance(
        c.mfMaxInteractDistance,
        ohpl_s5c_game_interact_distance(c.meType),
    )
}

pub(crate) fn update_fades(ent: *mut c_void, dt: f32) {
    let mut e = ent_at(ent);
    e.update_effect_color(dt);
    e.update_liquid(dt);
}

pub(super) fn can_interact(ent: *mut c_void, kind: i32, body: *mut c_void) -> bool {
    let mut ret = false;
    script_call(
        ent,
        "bool CanInteract(int alType, iPhysicsBody@ apBody)",
        &[Arg::int(kind), Arg::address(body)],
        &mut ret,
    );
    ret
}

#[allow(clippy::missing_safety_doc)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ohpl_se_can_interact(
    ent: *mut c_void,
    kind: i32,
    body: *mut c_void,
) -> bool {
    can_interact(ent, kind, body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::somaent::driver::tests::take;
    use crate::somaent::fake::FakeEnt;

    #[test]
    fn can_interact_returns_the_script_answer() {
        let mut e = FakeEnt::new();
        let body = 9 as *mut c_void;
        assert!(!can_interact(e.ptr(), 3, body));
        e.can_interact = true;
        assert!(can_interact(e.ptr(), 3, body));
        let want = "call bool CanInteract(int alType, iPhysicsBody@ apBody) 3 @9";
        assert_eq!(take(), [want; 2]);
    }

    #[test]
    fn script_call_passes_every_argument_kind_without_a_return_slot() {
        let mut e = FakeEnt::new();
        let args = [Arg::float(0.5), Arg::string(b"door")];
        script_call(e.ptr(), "void F(float, S)", &args, std::ptr::null_mut());
        assert_eq!(take(), ["call void F(float, S) 0.5 'door'"]);
    }

    #[test]
    fn own_interact_distance_wins_over_the_default() {
        let mut e = FakeEnt::new();
        e.core.mfMaxInteractDistance = 1.25;
        assert_eq!(max_interact_distance(e.ptr()), 1.25);
        e.core.mfMaxInteractDistance = 0.0;
        assert_eq!(max_interact_distance(e.ptr()), 2.0);
    }
}
