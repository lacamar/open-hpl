#[derive(Clone, Copy, Debug)]
pub struct VideoMode {
    pub display: i32,
    pub width: i32,
    pub height: i32,
}

impl VideoMode {
    fn key(self) -> (i32, i32, i32) {
        (self.display, self.width, self.height)
    }
}

pub fn less(a: VideoMode, b: VideoMode) -> bool {
    a.key() < b.key()
}

pub fn equal(a: VideoMode, b: VideoMode) -> bool {
    a.key() == b.key()
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_video_mode_less(
    ad: i32,
    aw: i32,
    ah: i32,
    bd: i32,
    bw: i32,
    bh: i32,
) -> bool {
    less(
        VideoMode {
            display: ad,
            width: aw,
            height: ah,
        },
        VideoMode {
            display: bd,
            width: bw,
            height: bh,
        },
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn ohpl_video_mode_equal(
    ad: i32,
    aw: i32,
    ah: i32,
    bd: i32,
    bw: i32,
    bh: i32,
) -> bool {
    equal(
        VideoMode {
            display: ad,
            width: aw,
            height: ah,
        },
        VideoMode {
            display: bd,
            width: bw,
            height: bh,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cpp_video_comp(a: VideoMode, b: VideoMode) -> bool {
        if a.display != b.display {
            return a.display < b.display;
        }
        if a.width != b.width {
            return a.width < b.width;
        }
        if a.height != b.height {
            return a.height < b.height;
        }
        false
    }

    fn cpp_equal(a: VideoMode, b: VideoMode) -> bool {
        a.display == b.display && a.width == b.width && a.height == b.height
    }

    fn corpus() -> Vec<VideoMode> {
        let values = [i32::MIN, -1, 0, 1, 640, 1080, 1920, i32::MAX];
        let mut modes = Vec::new();
        for &display in &values[..5] {
            for &width in &values {
                for &height in &values {
                    modes.push(VideoMode {
                        display,
                        width,
                        height,
                    });
                }
            }
        }
        modes
    }

    #[test]
    fn matches_cpp_video_comp_and_equality() {
        let modes = corpus();
        let mut compared = 0;
        for &a in &modes {
            for &b in &modes {
                assert_eq!(less(a, b), cpp_video_comp(a, b), "{a:?} {b:?}");
                assert_eq!(equal(a, b), cpp_equal(a, b), "{a:?} {b:?}");
                assert_eq!(
                    ohpl_video_mode_less(
                        a.display, a.width, a.height, b.display, b.width, b.height
                    ),
                    less(a, b)
                );
                assert_eq!(
                    ohpl_video_mode_equal(
                        a.display, a.width, a.height, b.display, b.width, b.height
                    ),
                    equal(a, b)
                );
                compared += 1;
            }
        }
        assert_eq!(compared, 320 * 320);
    }
}
