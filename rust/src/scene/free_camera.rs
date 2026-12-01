use crate::types::Vector2l;

pub(crate) const KEY_SHIFT: u32 = 1;
pub(crate) const KEY_W: u32 = 2;
pub(crate) const KEY_S: u32 = 4;
pub(crate) const KEY_D: u32 = 8;
pub(crate) const KEY_A: u32 = 16;
pub(crate) const KEY_E: u32 = 32;
pub(crate) const KEY_Q: u32 = 64;

const MOUSE_SENSITIVITY: f32 = 0.003;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FreeCamera {
    first_update: bool,
    last_mouse: Vector2l,
}

impl Default for FreeCamera {
    fn default() -> Self {
        Self {
            first_update: true,
            last_mouse: Vector2l { x: 0, y: 0 },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum CamOp {
    Yaw(f32),
    Pitch(f32),
    Forward(f32),
    Right(f32),
    Up(f32),
}

impl FreeCamera {
    pub(crate) fn update(
        &mut self,
        look: Option<Vector2l>,
        keys: Option<u32>,
        time_step: f32,
        mut apply: impl FnMut(CamOp),
    ) {
        match look {
            Some(pos) => {
                if !self.first_update {
                    apply(CamOp::Yaw(
                        -((pos.x - self.last_mouse.x) as f32) * MOUSE_SENSITIVITY,
                    ));
                    apply(CamOp::Pitch(
                        -((pos.y - self.last_mouse.y) as f32) * MOUSE_SENSITIVITY,
                    ));
                }
                self.last_mouse = pos;
                self.first_update = false;
            }
            None => self.first_update = true,
        }
        let Some(keys) = keys else { return };
        let mut dist = 3.0 * time_step;
        if keys & KEY_SHIFT != 0 {
            dist *= 4.0;
        }
        let moves = [
            (KEY_W, CamOp::Forward(dist)),
            (KEY_S, CamOp::Forward(-dist)),
            (KEY_D, CamOp::Right(dist)),
            (KEY_A, CamOp::Right(-dist)),
            (KEY_E, CamOp::Up(dist)),
            (KEY_Q, CamOp::Up(-dist)),
        ];
        for (key, op) in moves {
            if keys & key != 0 {
                apply(op);
            }
        }
    }
}

unsafe extern "C" {
    #[link_name = "_ZN3hpl7cCamera6AddYawEf"]
    fn camera_add_yaw(camera: *mut u8, a: f32);
    #[link_name = "_ZN3hpl7cCamera8AddPitchEf"]
    fn camera_add_pitch(camera: *mut u8, a: f32);
    #[link_name = "_ZN3hpl7cCamera11MoveForwardEf"]
    fn camera_move_forward(camera: *mut u8, d: f32);
    #[link_name = "_ZN3hpl7cCamera9MoveRightEf"]
    fn camera_move_right(camera: *mut u8, d: f32);
    #[link_name = "_ZN3hpl7cCamera6MoveUpEf"]
    fn camera_move_up(camera: *mut u8, d: f32);
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn ohpl_debug_free_camera_update(
    state: *mut FreeCamera,
    camera: *mut u8,
    look: bool,
    mouse_x: i32,
    mouse_y: i32,
    has_keyboard: bool,
    keys: u32,
    time_step: f32,
) {
    let state = unsafe { &mut *state };
    state.update(
        look.then_some(Vector2l {
            x: mouse_x,
            y: mouse_y,
        }),
        has_keyboard.then_some(keys),
        time_step,
        |op| unsafe {
            match op {
                CamOp::Yaw(a) => camera_add_yaw(camera, a),
                CamOp::Pitch(a) => camera_add_pitch(camera, a),
                CamOp::Forward(d) => camera_move_forward(camera, d),
                CamOp::Right(d) => camera_move_right(camera, d),
                CamOp::Up(d) => camera_move_up(camera, d),
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    struct CppFreeCamera {
        first_update: bool,
        last_mouse: (i32, i32),
    }

    fn cpp_update(
        c: &mut CppFreeCamera,
        mouse: Option<(bool, (i32, i32))>,
        keys: Option<u32>,
        time_step: f32,
    ) -> Vec<CamOp> {
        let mut ops = Vec::new();
        let down = |k: u32| keys.is_some_and(|m| m & k != 0);
        let sensitivity = 0.003f32;
        if let Some((true, pos)) = mouse {
            if !c.first_update {
                ops.push(CamOp::Yaw(-((pos.0 - c.last_mouse.0) as f32) * sensitivity));
                ops.push(CamOp::Pitch(
                    -((pos.1 - c.last_mouse.1) as f32) * sensitivity,
                ));
            }
            c.last_mouse = pos;
            c.first_update = false;
        } else {
            c.first_update = true;
        }
        if keys.is_some() {
            let mut dist = 3.0f32 * time_step;
            if down(KEY_SHIFT) {
                dist *= 4.0;
            }
            if down(KEY_W) {
                ops.push(CamOp::Forward(dist));
            }
            if down(KEY_S) {
                ops.push(CamOp::Forward(-dist));
            }
            if down(KEY_D) {
                ops.push(CamOp::Right(dist));
            }
            if down(KEY_A) {
                ops.push(CamOp::Right(-dist));
            }
            if down(KEY_E) {
                ops.push(CamOp::Up(dist));
            }
            if down(KEY_Q) {
                ops.push(CamOp::Up(-dist));
            }
        }
        ops
    }

    fn bits(ops: &[CamOp]) -> Vec<(u8, u32)> {
        ops.iter()
            .map(|op| match *op {
                CamOp::Yaw(v) => (0, v.to_bits()),
                CamOp::Pitch(v) => (1, v.to_bits()),
                CamOp::Forward(v) => (2, v.to_bits()),
                CamOp::Right(v) => (3, v.to_bits()),
                CamOp::Up(v) => (4, v.to_bits()),
            })
            .collect()
    }

    #[test]
    fn matches_cpp_update_over_corpus() {
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut rust = FreeCamera::default();
        let mut cpp = CppFreeCamera {
            first_update: true,
            last_mouse: (0, 0),
        };
        let mut compared = 0;
        let mut diffs = 0;
        for _ in 0..100_000 {
            let r = next();
            let mouse = match r % 4 {
                0 => None,
                1 => Some((false, (0, 0))),
                _ => Some((true, ((r >> 8) as i16 as i32, (r >> 24) as i16 as i32))),
            };
            let keys = (r >> 40 & 7 != 0).then_some((r >> 48) as u32 & 127);
            let time_step = f32::from_bits((next() as u32 & 0x007f_ffff) | 0x3c00_0000);
            let expected = cpp_update(&mut cpp, mouse, keys, time_step);
            let mut got = Vec::new();
            let look =
                mouse.and_then(|(down, pos)| down.then_some(Vector2l { x: pos.0, y: pos.1 }));
            rust.update(look, keys, time_step, |op| got.push(op));
            compared += 1;
            if bits(&got) != bits(&expected)
                || rust.first_update != cpp.first_update
                || (rust.last_mouse.x, rust.last_mouse.y) != cpp.last_mouse
            {
                diffs += 1;
            }
        }
        eprintln!("free camera updates compared: {compared}, diffs: {diffs}");
        assert_eq!(diffs, 0);
    }

    #[test]
    fn layout_matches_cpp_state() {
        assert_eq!(size_of::<FreeCamera>(), 12);
        assert_eq!(std::mem::offset_of!(FreeCamera, last_mouse), 4);
    }
}
