use super::layout::{cLuxEffectHandler_SoundMul_SaveData, cLuxInsanityHandler_SaveData};
use super::records::*;
use crate::system::serialize::Obj;
use std::cell::RefCell;
use std::collections::HashMap;

#[allow(clippy::vec_box)]
#[derive(Default)]
struct Fake {
    texts: RefCell<HashMap<usize, Vec<u8>>>,
    conts: RefCell<HashMap<usize, Vec<Box<[u64; 6]>>>>,
}

impl Rec for Fake {
    fn text(&self, s: Obj) -> Vec<u8> {
        self.texts
            .borrow()
            .get(&(s as usize))
            .cloned()
            .unwrap_or_default()
    }
    fn set_text(&self, s: Obj, v: &[u8]) {
        self.texts.borrow_mut().insert(s as usize, v.to_vec());
    }
    fn items(&self, cont: Obj) -> Vec<Obj> {
        let mut c = self.conts.borrow_mut();
        let v = c.entry(cont as usize).or_default();
        v.iter_mut().map(|e| e.as_mut_ptr().cast()).collect()
    }
    fn push(&self, cont: Obj, _: &[u8], fill: &mut dyn FnMut(Obj)) {
        let mut e = Box::new([0_u64; 6]);
        fill(e.as_mut_ptr().cast());
        let mut c = self.conts.borrow_mut();
        c.entry(cont as usize).or_default().push(e);
    }
}

fn zeroed<T>() -> T {
    unsafe { std::mem::zeroed() }
}

fn names(v: &[&str]) -> Vec<Vec<u8>> {
    v.iter().map(|s| s.as_bytes().to_vec()).collect()
}

#[test]
fn insanity_round_trips_events_and_sets() {
    let (f, mut s) = (Fake::default(), zeroed::<cLuxInsanityHandler_SaveData>());
    let v = Insanity {
        new_count: 2.5,
        used: vec![true, false, true],
        sets: names(&["Bugs", "Steps"]),
    };
    insanity_from(&f, &mut s, &v);
    assert_eq!(insanity_of(&f, &mut s), v);
}

#[test]
fn sound_mul_copies_active_entries_and_marks_missing_ones_inactive() {
    let mut s = zeroed::<cLuxEffectHandler_SoundMul_SaveData>();
    s.mfVal = 7.0;
    ohpl_sv_sound_mul_from(&mut s, None);
    assert_eq!((s.mbActive, s.mfVal), (0, 7.0));
    let e = GsEntry {
        val: 0.5,
        dest: 1.0,
        speed: 0.25,
        types: 6,
        destroy_at_dest: true,
    };
    ohpl_sv_sound_mul_from(&mut s, Some(&e));
    assert_eq!(s.mbActive, 1);
    let mut back = GsEntry::default();
    ohpl_sv_sound_mul_to(&s, &mut back);
    assert_eq!(back, e);
}
