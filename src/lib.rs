//! Spectrum: a tiny Windows tray utility that builds and applies ICC / HDR (MHC2) color profiles from EDID.
//! The library holds every module so `cargo test` covers them; `main.rs` is a thin CLI shell.

pub mod app;
pub mod autostart;
pub mod color;
pub mod config;
pub mod debug;
pub mod dxgi;
pub mod edid;
pub mod icc_read;
pub mod icc_write;
pub mod icon;
pub mod icon_png;
pub mod icon_render;
pub mod monitors;
pub mod render;
pub mod sdr_ramp;
pub mod showcase;
pub mod tray;
pub mod ui;
pub mod util;
pub mod wcs;
pub mod wcs_helper;
