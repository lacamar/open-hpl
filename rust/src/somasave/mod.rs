//! SOMA/Rebirth/Bunker save layer and base boot decisions (`SomaSave.cpp`, `SomaBase.cpp`,
//! `SomaConfig.cpp`, `Main.cpp`): the save byte format, slot naming and rotation, game detection,
//! settings and path decisions. Engine objects, script registrations and file I/O stay C++.

pub mod base;
pub mod codec;
mod ents;
mod ffi;
pub mod header;
pub mod names;
pub mod rec;
pub mod script;
pub mod shader_cache;
#[cfg(test)]
mod tests;
mod timers;
pub mod world;
