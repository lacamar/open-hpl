//! Amnesia game base (`LuxBase`, `LuxConfigHandler`, `LuxInputHandler`, `LuxDebugHandler`, `Main`)
//! and the AMFP scaffold: init and config decisions, XDG path plan, input action table and
//! bindings, look maths, debug message state and the headless handlers. Engine objects, module
//! creation, GUI draws and script registrations stay C++ and are reached through the host traits.

pub mod amfp;
mod app;
pub mod base;
pub mod cfg;
pub mod config;
pub mod debug;
mod debug_ui;
mod ffi;
pub mod headless;
mod in_script;
pub mod input;
pub mod input_h;
pub mod look;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_app;
#[cfg(test)]
mod tests_input_h;

pub mod boot;
#[cfg(test)]
mod tests_boot;
