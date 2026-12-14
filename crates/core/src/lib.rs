//! Siderea Launcher core: everything the launcher does that is not a window. GUI-free; every place it writes to is a field of
//! [`platform::Config`] and every contact with the machine goes through a trait of [`platform`], so it is tested in temp folders.

pub mod catalog;
pub mod engine;
pub mod error;
pub mod feed;
pub mod http;
pub mod linux;
pub mod macos;
pub mod platform;
pub mod state;
pub mod system;
pub mod verify;
pub mod version;
pub mod windows;
#[cfg(windows)]
mod winregistry;

pub use catalog::Catalog;
pub use engine::{AppDto, Engine, OsName, Phase, Progress, Services, SettingsDto};
pub use error::{Error, ErrorCode, ErrorDto, Result};
pub use platform::Config;
