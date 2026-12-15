//! An independent GTA VI achievements overlay. It displays progress reported by the game and has
//! runtime-tested builds for Darner and an earlier LARP release; other runtimes remain unverified.
#[cfg(all(feature = "diagnostics", feature = "ui-test"))]
compile_error!("the diagnostics and ui-test features are mutually exclusive");

pub mod config;
pub mod game_stats;
pub mod gfx;
pub mod i18n;
pub mod icons;
pub mod input;
pub mod input_block;
pub mod pack;
pub mod pe;
pub mod progress;
pub mod project;
#[cfg(feature = "save-reader")]
pub mod save_reader;
pub mod saves;
#[cfg(feature = "save-reader")]
#[allow(dead_code)]
mod stats_hash_db_catalog;
pub mod text;
pub mod ui;

// Live game-stat reader used on demand by V3's Game Completion page. The F1/F2 controls and
// verbose measurement log are compiled only into the diagnostics build.
pub mod stats;

#[cfg(windows)]
pub mod hook;
#[cfg(windows)]
pub mod runtime;
#[cfg(windows)]
pub mod win;
