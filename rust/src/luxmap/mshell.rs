use super::mhandler::{H, hop};
use super::mhost::{S, op};
use super::mmap::log;
use crate::types::Vector3f;

const ENEMY_SOUNDS: &[u8] = b"sounds/EnemySounds.dat";

pub mod draw {
    pub const PHYSICS_STATE: i32 = 0;
    pub const DEBUG_SOLID: i32 = 1;
    pub const ACTORS_SOLID: i32 = 2;
    pub const TRANSLUCENT: i32 = 3;
}

impl H {
    pub fn load_hearables(self) {
        let a = self.h(hop::HEARABLES, |a| a.s[0] = S::of(ENEMY_SOUNDS));
        if a.i[0] == 0 {
            let msg = [
                b"Couldn't load XML file '".as_slice(),
                ENEMY_SOUNDS,
                b"'!\n",
            ]
            .concat();
            self.h(op::LOG, |a| {
                a.i[0] = log::ERROR;
                a.s[0] = S::of(&msg);
            });
            return;
        }
        let names = a.ret_bytes(0);
        let mut names: Vec<Vec<u8>> = names.split(|&b| b == 0).map(<[u8]>::to_vec).collect();
        names.pop();
        self.st().hearable.extend(names);
    }

    pub fn sound_entity_started(self, entity: usize) {
        let a = self.h(hop::SOUND_INFO, |a| a.p[0] = entity);
        let [x, y, z] = [a.f[2], a.f[3], a.f[4]];
        self.sound_started(&a.ret_bytes(0), a.f[0], a.f[1], Vector3f { x, y, z });
    }

    pub fn draw(self, functions: usize, translucent: bool) {
        let pass = |kind: i32| {
            self.h(hop::DRAW, |a| (a.i[0], a.p[0]) = (kind, functions));
        };
        if translucent {
            pass(draw::TRANSLUCENT);
            return;
        }
        if self.st().physics_world != 0 {
            pass(draw::PHYSICS_STATE);
        }
        pass(draw::DEBUG_SOLID);
        self.render_solid(functions);
        pass(draw::ACTORS_SOLID);
    }

    pub fn user_config(self, save: bool) {
        let show = save && self.show_commentary();
        let a = self.h(hop::CONFIG, |a| {
            (a.i[0], a.i[1]) = (i32::from(save), i32::from(show));
            a.s = [S::of(b"Game"), S::of(b"ShowCommentary")];
        });
        if !save {
            self.set_show_raw(a.i[0] != 0);
        }
    }
}
