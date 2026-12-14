//! The one error type of the core and the code the window turns into a word.

use std::io;

use serde::Serialize;

/// What went wrong, as a stable code. The window maps it to a sentence in the user's language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    Network,
    Feed,
    NoBuild,
    Signature,
    Running,
    Cancelled,
    PermissionDenied,
    Install,
    NotInstalled,
    SystemPackage,
    UnknownApp,
    Busy,
    Io,
    Unsupported,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("network error: {0}")]
    Network(String),
    #[error("the update feed is not usable: {0}")]
    Feed(String),
    #[error("there is no build for this system")]
    NoBuild,
    #[error("the signature does not match: {0}")]
    Signature(String),
    #[error("{0} is running")]
    Running(String),
    #[error("cancelled")]
    Cancelled,
    #[error("permission denied: {0}")]
    PermissionDenied(String),
    #[error("installing failed: {0}")]
    Install(String),
    #[error("not installed")]
    NotInstalled,
    #[error("installed through the package manager")]
    SystemPackage,
    #[error("unknown app {0}")]
    UnknownApp(String),
    #[error("another action on this app is still running")]
    Busy,
    #[error("file error: {0}")]
    Io(String),
    #[error("not available on this system")]
    Unsupported,
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::Network(_) => ErrorCode::Network,
            Self::Feed(_) => ErrorCode::Feed,
            Self::NoBuild => ErrorCode::NoBuild,
            Self::Signature(_) => ErrorCode::Signature,
            Self::Running(_) => ErrorCode::Running,
            Self::Cancelled => ErrorCode::Cancelled,
            Self::PermissionDenied(_) => ErrorCode::PermissionDenied,
            Self::Install(_) => ErrorCode::Install,
            Self::NotInstalled => ErrorCode::NotInstalled,
            Self::SystemPackage => ErrorCode::SystemPackage,
            Self::UnknownApp(_) => ErrorCode::UnknownApp,
            Self::Busy => ErrorCode::Busy,
            Self::Io(_) => ErrorCode::Io,
            Self::Unsupported => ErrorCode::Unsupported,
        }
    }

    /// The error as the window receives it.
    pub fn dto(&self) -> ErrorDto {
        ErrorDto {
            code: self.code(),
            detail: self.to_string(),
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        if error.kind() == io::ErrorKind::PermissionDenied {
            Self::PermissionDenied(error.to_string())
        } else {
            Self::Io(error.to_string())
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ErrorDto {
    pub code: ErrorCode,
    /// The technical text, for the log and for a bug report; the window does not show it as the message.
    pub detail: String,
}
