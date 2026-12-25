use super::ent::Ent;
use crate::scene::animstate::AnimCore;
use crate::scene::meshent::{Me, MeshEnt, ohpl_me_stop};

#[derive(Clone, Copy)]
pub struct Mesh(*mut MeshEnt);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimState {
    pub time: f32,
    pub weight: f32,
    pub speed: f32,
    pub fade: f32,
    pub active: bool,
    pub looping: bool,
    pub paused: bool,
}

impl AnimState {
    fn read(c: &AnimCore) -> AnimState {
        AnimState {
            time: c.time_pos,
            weight: c.weight,
            speed: c.speed,
            fade: c.fade_step,
            active: c.active,
            looping: c.looping,
            paused: c.paused,
        }
    }

    fn write(&self, c: &mut AnimCore) {
        c.set_active(self.active);
        c.looping = self.looping;
        c.paused = self.paused;
        c.set_time_position(self.time);
        c.weight = self.weight;
        c.speed = self.speed;
        c.speed_dest = self.speed;
        c.fade_step = self.fade;
    }
}

#[cfg(test)]
pub(crate) fn write_for_test(s: &AnimState, c: &mut AnimCore) {
    s.write(c);
}

#[cfg(test)]
pub(crate) fn read_for_test(c: &AnimCore) -> AnimState {
    AnimState::read(c)
}

impl Mesh {
    pub unsafe fn from_entity(entity: usize) -> Option<Mesh> {
        if entity == 0 {
            return None;
        }
        let ext = unsafe { Ent::from_entity(entity) }.ext() as *mut MeshEnt;
        (!ext.is_null()).then_some(Mesh(ext))
    }

    fn me<'a>(self) -> &'a MeshEnt {
        unsafe { &*self.0 }
    }

    pub fn stop(self) {
        unsafe { ohpl_me_stop(self.0) };
    }

    pub fn freeze_pose_of(self, source: Mesh) {
        Me(self.0).freeze_pose_of(Me(source.0));
    }

    pub fn anim_count(self) -> usize {
        self.me().anim_count()
    }

    pub fn anim_name<'a>(self, i: usize) -> &'a [u8] {
        self.me().anim_name(i)
    }

    pub fn anim_index(self, name: &[u8]) -> Option<usize> {
        self.me().anim_find(name)
    }

    pub fn anim(self, i: usize) -> Option<AnimState> {
        let core = self.me().anim_core(i)?;
        Some(AnimState::read(unsafe { &*core }))
    }

    pub fn set_anim(self, i: usize, s: &AnimState) -> bool {
        let Some(core) = self.me().anim_core(i) else {
            return false;
        };
        s.write(unsafe { &mut *core });
        true
    }
}
