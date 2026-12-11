//! An independent GTA VI achievements overlay. It displays progress reported by the game and is
//! currently runtime-tested only with one compatible local mod loader.
#[cfg(all(feature = "diagnostics", feature = "ui-test"))]
compile_error!("the diagnostics and ui-test features are mutually exclusive");

pub mod config;
pub mod gfx;
pub mod i18n;
pub mod icons;
pub mod pack;
pub mod pe;
pub mod progress;
pub mod project;
pub mod text;
pub mod ui;

#[cfg(windows)]
pub mod hook;
#[cfg(windows)]
pub mod runtime;
#[cfg(windows)]
pub mod win;
