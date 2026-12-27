//! Small helpers that several Wiz desktop apps need.

pub mod folders;
pub mod json_text;
#[cfg(feature = "reveal")]
pub mod reveal;
pub mod save;
pub mod size;
pub mod terminal;
#[cfg(windows)]
pub mod windows_apps;
