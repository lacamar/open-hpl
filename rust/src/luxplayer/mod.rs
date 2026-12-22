//! Amnesia TDD/AMFP player core (`LuxPlayer.cpp`, `LuxPlayerHelpers.cpp`, `LuxPlayerHands.cpp`):
//! health/sanity/oil rules, camera fades, head offsets, terror and focus-text timers, the helper
//! state machines (insanity collapse, camera sway, hurt, look-at, flashback, sanity, lantern, light
//! level, darkness, death) and hands animation state. Each step edits a POD copy of the C++ members
//! and returns ordered ops; C++ replays them (sounds, effects, player and body calls, scripts).
//!
//! The player and move states (`LuxPlayerState*.cpp`, `LuxMoveState*.cpp`) take pure kernels instead
//! (`states_*`, `move_normal`): POD in, POD out, with the body, joint, sound and script calls and the
//! state changes left in C++.

mod a2_core;
#[cfg(test)]
mod a2_tests;
mod a2b_helpers;
#[cfg(test)]
mod a2b_tests;
mod a2c_helpers;
#[cfg(test)]
mod a2c_tests;
mod a2d_disp;
mod a2d_hands;
mod a2d_input;
#[cfg(test)]
mod a2d_tests;
mod a3_debug;
mod a3_default;
mod a3_ffi;
mod a3_grab;
mod a3_host;
mod a3_ladder;
mod a3_push;
mod a3_rotate;
mod a3_slide;
mod a3_state;
#[cfg(test)]
mod a3_tests;
mod camera;
mod ffi;
mod hands;
mod helpers;
mod move_normal;
mod move_state;
#[cfg(test)]
mod move_state_tests;
pub(crate) mod ops;
mod plh_a;
#[cfg(test)]
mod plh_a_tests;
mod sanity;
mod states_base;
mod states_ffi;
mod states_grab;
mod states_ladder;
mod states_rotate;
#[cfg(test)]
mod states_tests;
mod states_vec;
#[cfg(test)]
mod tests;
mod vitals;
