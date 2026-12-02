#![allow(
    clippy::missing_safety_doc,
    reason = "every constructor takes a live engine pointer"
)]

pub mod body;
pub mod ent;
pub mod mesh;
pub mod snd;
#[cfg(test)]
pub(crate) mod tests;
