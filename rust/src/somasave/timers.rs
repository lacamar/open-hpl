use super::rec::{Fader as FaderBytes, Slice, Str, Timer as SavedTimer, Timers};
use crate::somalux::s5_scriptable;
use crate::somalux::scriptable::{Fader, Timer};

pub fn fader_bytes(f: &Fader) -> FaderBytes {
    let fields = [
        f.id.to_ne_bytes().as_slice(),
        &f.value.to_ne_bytes(),
        &f.start.to_ne_bytes(),
        &f.goal.to_ne_bytes(),
        &f.speed.to_ne_bytes(),
        &[f.reverse_at_end.into(), f.paused.into()],
    ]
    .concat();
    let mut b = [0; 32];
    b.iter_mut().zip(fields).for_each(|(d, s)| *d = s);
    b
}

fn word<const N: usize>(b: &[u8], o: usize) -> [u8; N] {
    b.get(o..o + N)
        .and_then(|s| s.try_into().ok())
        .unwrap_or([0; N])
}

pub fn fader_from(b: &FaderBytes) -> Fader {
    let flag = |o: usize| b.get(o).is_some_and(|&x| x != 0);
    Fader {
        id: u64::from_ne_bytes(word(b, 0)),
        value: f32::from_ne_bytes(word(b, 8)),
        start: f32::from_ne_bytes(word(b, 12)),
        goal: f32::from_ne_bytes(word(b, 16)),
        speed: f32::from_ne_bytes(word(b, 20)),
        reverse_at_end: flag(24),
        paused: flag(25),
    }
}

#[derive(Default)]
pub struct Scratch {
    saved: Vec<(Timer, Vec<u8>)>,
    timers: Vec<SavedTimer>,
    faders: Vec<FaderBytes>,
}

impl Scratch {
    pub fn gather(&mut self, scriptable: usize) -> Timers {
        let (saved, faders) = s5_scriptable::saved(scriptable);
        self.saved = saved;
        self.timers = self
            .saved
            .iter()
            .map(|(t, f)| SavedTimer {
                func: Str::new(f),
                id: t.id,
                length: t.length,
                time_left: t.time_left,
                repeat: t.repeat,
                paused: t.paused,
            })
            .collect();
        self.faders = faders.iter().map(fader_bytes).collect();
        Timers {
            timers: Slice::new(&self.timers),
            faders: Slice::new(&self.faders),
        }
    }
}

pub fn apply(scriptable: usize, t: &Timers) {
    let timers = t
        .timers
        .get()
        .iter()
        .map(|x| {
            let t = Timer {
                id: x.id,
                length: x.length,
                time_left: x.time_left,
                repeat: x.repeat,
                paused: x.paused,
            };
            (t, x.func.get().to_vec())
        })
        .collect();
    s5_scriptable::restore(
        scriptable,
        timers,
        t.faders.get().iter().map(fader_from).collect(),
    );
}
