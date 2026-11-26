//! Rust half of open-hpl, linked into the HPL2 static library through a C ABI.
//!
//! panic=abort: a panic kills the game, so non-test code may not contain a panic path.
#![cfg_attr(
    not(test),
    deny(
        clippy::indexing_slicing,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::unreachable,
        clippy::todo,
        clippy::integer_division_remainder_used,
        clippy::string_slice
    )
)]

pub mod ai;
pub mod backend;
pub mod binary_buffer;
pub mod bytes;
pub mod crc;
pub mod engine;
pub mod engine_api;
pub mod entity_loader;
pub mod ffi;
pub mod fsb5;
pub mod gl;
pub mod graphics;
pub mod gui;
pub mod hplmap;
pub mod hpsl;
pub mod hw;
pub mod imageload;
pub mod input;
mod input_ffi;
mod input_tables;
pub mod launcher;
pub mod luxbase;
pub mod luxenemy;
pub mod luxfx;
pub mod luxmap;
pub mod luxmenu;
pub mod luxmenu2;
pub mod luxplayer;
pub mod luxprop;
pub mod luxsave;
pub mod luxscript;
pub mod luxui;
pub mod material;
pub mod math;
pub mod meshload;
pub mod obj;
pub mod physics;
pub mod platform;
mod platform_ffi;
pub mod preprocess;
pub mod render;
pub mod resmgr;
mod resmgr_ffi;
#[cfg(test)]
mod resmgr_tests;
pub mod resources;
mod resources_ffi;
pub mod scene;
pub mod script;
pub mod sdlsys;
pub mod shader;
pub mod somaagent;
pub mod somaent;
pub mod somalux;
pub mod somasave;
pub mod somascript;
pub mod somasound;
pub mod somaui;
pub mod sound;
pub mod string;
mod string_ffi;
pub mod sys;
pub mod system;
pub mod types;
pub mod vk;
pub mod world_hpm;
pub mod xml;
