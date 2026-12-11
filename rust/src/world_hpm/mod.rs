//! `.hpm` map parser (SOMA, Rebirth, Bunker): the parse half of `cWorldLoaderHpm`.

pub mod abi;
mod drive;
pub mod el;
mod ffi;
mod h4_ffi;
pub mod h4_plan;
mod ld_ffi;
mod ld_terrain;
pub mod parse;
mod report;

#[cfg(test)]
mod h4_golden;
#[cfg(test)]
mod tests;
