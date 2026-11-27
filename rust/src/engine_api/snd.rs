use super::ent::Ent;
use crate::sound::own::Entity;
use crate::sound::own_ffi as sf;

#[derive(Clone, Copy)]
pub struct Snd(*mut Entity);

impl Snd {
    pub unsafe fn from_ent(e: Ent) -> Snd {
        Snd(e.ext() as *mut Entity)
    }

    pub fn play(self, play_start: bool) {
        unsafe { sf::ohpl_sndse_play(self.0, play_start) };
    }

    pub fn stop(self, play_end: bool) {
        unsafe { sf::ohpl_sndse_stop(self.0, play_end) };
    }

    pub fn fade_in(self, speed: f32) {
        unsafe { sf::ohpl_sndse_fade_in(self.0, speed) };
    }

    pub fn fade_out(self, speed: f32) {
        unsafe { sf::ohpl_sndse_fade_out(self.0, speed) };
    }
}
