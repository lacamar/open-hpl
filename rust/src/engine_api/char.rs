use crate::physics::char_conn::CharExt;
use crate::physics::character::CharState;
use crate::types::Vector3f;

const STATE_OFFSET: usize = 8;
const EXT_OFFSET: usize = 16;

#[derive(Clone, Copy)]
pub struct Char(usize);

impl Char {
    pub unsafe fn from_body(body: usize) -> Option<Char> {
        (body != 0).then_some(Char(body))
    }

    fn s(self) -> *mut CharState {
        unsafe { *((self.0 + STATE_OFFSET) as *const *mut CharState) }
    }

    fn e(self) -> *mut CharExt {
        unsafe { *((self.0 + EXT_OFFSET) as *const *mut CharExt) }
    }

    pub fn position(self) -> Vector3f {
        unsafe { (*self.s()).position }
    }

    pub fn last_position(self) -> Vector3f {
        unsafe { (*self.s()).last_position }
    }

    pub fn forward(self) -> Vector3f {
        unsafe { (*self.s()).forward }
    }

    pub fn yaw(self) -> f32 {
        unsafe { (*self.s()).yaw }
    }

    pub fn add_yaw(self, angle: f32) {
        unsafe { (*self.s()).yaw += angle };
    }

    pub fn move_delay(self) -> f32 {
        unsafe { (*self.s()).move_delay_count }
    }

    pub fn set_move_delay(self, seconds: f32) {
        unsafe { (*self.s()).move_delay_count = seconds };
    }

    pub fn stop_movement(self) {
        self.set_force_velocity(Vector3f {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        });
        let s = unsafe { &mut *self.s() };
        s.current_move_acc = [0.0; 2];
        s.moving = [false; 2];
        s.move_acc = [0.0; 2];
        s.move_speed = [0.0; 2];
    }

    pub fn forward_speed(self) -> f32 {
        let [forward, _] = unsafe { (*self.s()).move_speed };
        forward
    }

    pub fn move_forward(self, mul: f32) {
        let s = unsafe { &mut *self.s() };
        if s.move_delay_count > 0.0 {
            return;
        }
        s.current_move_acc[0] += mul;
        s.moving[0] = true;
    }

    pub fn set_forward_acc(self, acc: f32, deacc: f32) {
        let s = unsafe { &mut *self.s() };
        s.move_acc[0] = acc;
        s.move_deacc[0] = deacc;
    }

    pub fn size(self) -> Vector3f {
        unsafe { (*self.s()).size }
    }

    pub fn feet_position(self) -> Vector3f {
        let (p, s) = (self.position(), self.size());
        Vector3f {
            x: p.x - 0.0,
            y: p.y - s.y / 2.0,
            z: p.z - 0.0,
        }
    }

    pub fn mass(self) -> f32 {
        unsafe { (*self.s()).mass }
    }

    pub fn force_velocity(self) -> Vector3f {
        unsafe { (*self.s()).velocity }
    }

    pub fn set_force_velocity(self, v: Vector3f) {
        unsafe { (*self.s()).velocity = v };
    }

    pub fn add_force(self, f: Vector3f) {
        unsafe {
            let s = self.s();
            (*s).force.x += f.x;
            (*s).force.y += f.y;
            (*s).force.z += f.z;
        }
    }

    pub fn velocity(self, dt: f32) -> Vector3f {
        if dt <= 0.0 {
            return Vector3f::default();
        }
        let (p, l) = unsafe { ((*self.s()).position, (*self.s()).last_position) };
        Vector3f {
            x: (p.x - l.x) / dt,
            y: (p.y - l.y) / dt,
            z: (p.z - l.z) / dt,
        }
    }

    pub fn is_on_ground(self) -> bool {
        unsafe { (*self.s()).on_ground_count > 0 }
    }

    pub fn moved_last_update(self) -> bool {
        unsafe { (*self.s()).active && (*self.s()).moved_last_update }
    }

    pub fn custom_gravity(self) -> Option<Vector3f> {
        unsafe {
            (*self.s())
                .custom_gravity_active
                .then_some((*self.s()).custom_gravity)
        }
    }

    pub fn climbing(self) -> bool {
        unsafe { (*self.s()).climbing }
    }

    pub fn set_max_move_speed(self, dir: usize, positive: f32, negative: f32) {
        unsafe {
            let s = self.s();
            if let Some(v) = (*s).max_pos_move_speed.get_mut(dir) {
                *v = positive;
            }
            if let Some(v) = (*s).max_neg_move_speed.get_mut(dir) {
                *v = negative;
            }
        }
    }

    pub fn set_move_acc(self, dir: usize, acc: f32, deacc: f32, opposite_mul: f32) {
        unsafe {
            let s = self.s();
            if let Some(v) = (*s).move_acc.get_mut(dir) {
                *v = acc;
            }
            if let Some(v) = (*s).move_deacc.get_mut(dir) {
                *v = deacc;
            }
            if let Some(v) = (*s).move_opposite_dir_acc_mul.get_mut(dir) {
                *v = opposite_mul;
            }
        }
    }

    pub fn set_callback(self, callback: usize) {
        unsafe { (*self.e()).callback = callback };
    }
}
