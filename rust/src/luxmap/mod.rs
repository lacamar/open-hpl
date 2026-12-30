//! Amnesia `LuxArea*`, `LuxAreaNodes`, `LuxMap`, `LuxMapHandler` and `LuxMapHelper`: area trigger
//! and update decisions, map timers/callbacks bookkeeping, map-change plans and map-helper math.
//! Object creation, world loading, physics/mesh/sound/effect calls and script callbacks stay C++.

pub mod a7_area;
pub(crate) mod a7_ffi;
pub mod a7_map;
pub(crate) mod a7_shell;
#[cfg(test)]
mod a7_shell_tests;
#[cfg(test)]
mod a7_tests;
pub mod area;
mod ffi;
pub mod handler;
pub mod helper;
pub mod map;
#[cfg(test)]
mod tests;

pub mod mhandler;
mod mhandler_ffi;
#[cfg(test)]
mod mhandler_tests;
pub mod mhelper;
mod mhelper_ffi;
#[cfg(test)]
mod mhelper_tests;
pub mod mhost;
pub mod mmap;
mod mmap_ffi;
pub mod mshell;

mod a7b_dump;
pub mod abody;
#[cfg(test)]
mod abody_tests;
pub mod ashell;
#[cfg(test)]
mod ashell_tests;
pub mod aupd;
mod aupd_ffi;

#[cfg(test)]
mod aupd_tests;

pub mod entstate;
