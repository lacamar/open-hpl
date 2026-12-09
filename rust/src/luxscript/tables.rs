//! Name tables and small math of the script API.

use crate::math;
use crate::string;
pub(crate) use math::{cmath_max as max, cmath_min as min};

pub(crate) fn progress_level(s: &[u8]) -> i32 {
    match string::to_lower(s).as_slice() {
        b"medium" => 1,
        b"high" => 2,
        _ => 0,
    }
}

pub(crate) fn damage_type(s: &[u8]) -> i32 {
    match string::to_lower(s).as_slice() {
        b"claws" => 1,
        b"slash" => 2,
        _ => 0,
    }
}

/// -1 for an unknown name (C++ logs and falls back to Default).
pub(crate) fn crosshair(s: &[u8]) -> i32 {
    match string::to_lower(s).as_slice() {
        b"default" => 0,
        b"grab" => 1,
        b"push" => 2,
        b"ignite" => 3,
        b"pick" => 4,
        b"leveldoor" => 5,
        b"ladder" => 6,
        _ => -1,
    }
}

pub(crate) fn pose(s: &[u8]) -> i32 {
    match s {
        b"Biped" => 0,
        b"Quadruped" => 1,
        _ => -1,
    }
}

pub(crate) const ACH_MASOCHIST: i32 = 12;

pub(crate) fn achievement(s: &[u8]) -> Option<i32> {
    match s {
        b"Benefactor" => Some(8),
        b"Survivor" => Some(6),
        b"Sacrifice" => Some(7),
        b"Quitter" => Some(11),
        b"Egotist" => Some(13),
        b"Altruist" => Some(14),
        b"Vacillator" => Some(15),
        _ => None,
    }
}

pub(crate) fn achievement_hardmode(id: Option<i32>) -> bool {
    matches!(id, Some(6..=8))
}

pub(crate) fn quest_achievement(s: &[u8]) -> Option<i32> {
    match s {
        b"02Web" => Some(1),
        b"SewerFlooded" => Some(4),
        b"21FindOrb" => Some(5),
        _ => None,
    }
}

pub(crate) fn sound_is_entity(file: &[u8]) -> bool {
    let ext = string::file_ext(file);
    ext.is_empty() || ext == b"snt"
}

pub(crate) fn coord_is_local(s: &[u8]) -> bool {
    string::to_lower(s) == b"local"
}

pub(crate) fn sanity_boost(s: f32) -> f32 {
    if s < 25.0 {
        100.0 - s
    } else if s < 50.0 {
        90.0 - s
    } else if s < 75.0 {
        80.0 - s
    } else {
        5.0
    }
}

pub(crate) fn sanity_boost_small(s: f32) -> f32 {
    if s < 25.0 {
        20.0
    } else if s < 50.0 {
        15.0
    } else if s < 75.0 {
        10.0
    } else {
        5.0
    }
}

pub(crate) fn fade_speed(t: f32) -> f32 {
    if t == 0.0 { 0.0 } else { 1.0 / t }
}

pub(crate) fn inverse(t: f32) -> f32 {
    1.0 / t
}

/// `forward*z + right*y + up*y` (the C++ reuses y for the up axis), with gcc's fused chain.
pub(crate) fn local_force(f: [f32; 3], r: [f32; 3], u: [f32; 3], y: f32, z: f32) -> [f32; 3] {
    let c = |f: f32, r: f32, u: f32| math::fma(u, y, math::fma(f, z, r * y));
    [
        c(f[0], r[0], u[0]),
        c(f[1], r[1], u[1]),
        c(f[2], r[2], u[2]),
    ]
}

#[cfg(test)]
pub(crate) fn rope_segments(total: f32, segment: f32) -> i32 {
    ((total / segment) as i32).wrapping_add(4)
}
