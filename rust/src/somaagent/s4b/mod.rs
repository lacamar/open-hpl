//! SOMA agent objects owned by Rust: registry, components, update driver, natives; engine objects
//! (bodies, meshes, physics, scripts, nodes) are reached through the host ops in `io`.

mod api;
pub(crate) use api::debug;
mod comps;
mod core;
mod dump;
mod ffi;
mod host;
pub mod io;
mod model;
mod natives;
mod natives_c;
mod pod;

#[cfg(test)]
mod tests;
