//! An independent GTA VI achievements overlay. It displays progress reported by the game and has
//! runtime-tested builds for Darner and an earlier LARP release; other runtimes remain unverified.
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
