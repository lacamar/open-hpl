//! SOMA Lux entity layer (`SomaLuxEntity.cpp`): move/rotate state machines, effect and liquid
//! fades, procedural animations, instance-variable parsing, damage and break decisions and the
//! oriented-box geometry. Object creation, physics, mesh and script calls stay C++, which replays
//! the ops and plans returned here.

pub(crate) mod actions;
pub mod attach;
pub mod driver;
pub mod effects;
pub mod ent_core;
#[cfg(test)]
pub(crate) mod fake;
pub(crate) mod ffi;
pub mod geom;
mod gui_screen;
mod interact;
mod interaction;
#[cfg(test)]
mod interaction_tests;
mod liquid;
pub mod logic;
pub mod methods;
pub mod motion;
pub mod names;
pub mod natives;
pub mod procanim;
pub mod props;
mod rays;
#[cfg(test)]
mod rays_tests;
pub mod s3;
#[cfg(test)]
mod s3_tests;
mod sight;
#[cfg(test)]
mod tests;
mod world;
#[cfg(test)]
mod world_tests;
