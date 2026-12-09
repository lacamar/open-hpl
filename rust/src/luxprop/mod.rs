//! Amnesia prop core (`LuxProp`, `_Object`, `_SwingDoor`, `_Wheel`, `_Lever`, `_Lamp`,
//! `_MultiSlider`, `_MoveObject`): `.ent` variable parsing, state machines, limits, health and
//! break decisions, effect timing and move maths. Joints, bodies, meshes, sounds, particles and
//! script calls stay C++: Rust issues them as ordered `Op`s that C++ applies immediately. A script
//! that re-enters the prop rewrites its POD state, which Rust re-reads after each such op.

mod a5_ffi;
pub(crate) mod a5_small;
#[cfg(test)]
mod a5_tests;
mod base;
mod critter;
pub(crate) mod entc;
mod entity;
pub(crate) mod ffi;
pub(crate) mod ffi_b;
pub(crate) mod ffi_c;
mod hand;
mod handc;
mod interact;
mod lamp;
mod lever;
mod moveobject;
mod multislider;
mod object;
pub(crate) mod opc;
pub(crate) mod ops;
mod propsc;
mod shell;
#[cfg(test)]
mod shell_tests;
mod smallprops;
pub mod state;
mod swingdoor;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_b;
#[cfg(test)]
mod tests_c;
mod vars;
mod wheel;

pub use ops::{Op, Ops, Pod, Probe, op};
pub(crate) use shell::lampsh::{
    LampConn, lampconn_add, lampconn_free, lampconn_new, lampconn_update,
};
pub use vars::Vars;
