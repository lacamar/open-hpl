use super::ent::Ent;
use crate::scene::ls_light::{ohpl_ls_light_set_diffuse, ohpl_ls_light_set_radius};
use crate::scene::sl::{LightPod, ohpl_sl_light_fade_to};
use crate::types::Color;

#[derive(Clone, Copy)]
pub struct Light(*mut LightPod);

impl Light {
    pub unsafe fn from_ent(e: Ent) -> Light {
        Light(e.ext() as *mut LightPod)
    }

    pub unsafe fn from_entity(entity: usize) -> Light {
        unsafe { Light::from_ent(Ent::from_entity(entity)) }
    }

    fn pod<'a>(self) -> &'a mut LightPod {
        unsafe { &mut *self.0 }
    }

    pub fn diffuse(self) -> Color {
        self.pod().diffuse
    }

    pub fn default_diffuse(self) -> Color {
        self.pod().default_diffuse
    }

    pub fn radius(self) -> f32 {
        self.pod().radius
    }

    pub fn flicker_active(self) -> bool {
        self.pod().anim.flickering
    }

    pub fn set_flicker_active(self, on: bool) {
        self.pod().anim.flickering = on;
    }

    pub fn set_diffuse(self, c: Color) {
        unsafe { ohpl_ls_light_set_diffuse(self.0, &c) };
    }

    pub fn set_radius(self, r: f32) {
        unsafe { ohpl_ls_light_set_radius(self.0, r) };
    }

    pub fn fade_to(self, c: Color, radius: f32, time: f32) {
        unsafe { ohpl_sl_light_fade_to(self.0, &c, radius, time) };
    }
}
