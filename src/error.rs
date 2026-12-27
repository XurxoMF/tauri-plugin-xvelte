//! Keeps Rust errors diagnosable and converts them to a stable response for IPC callers.

use serde::{Serialize, Serializer};
use std::io;

/// Result shared by the command and its platform backends.
pub type Result<T> = std::result::Result<T, Error>;

/// Validation, capability, platform and operating-system failures.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("This permission operation is unavailable on this platform")]
    UnsupportedPlatform,
    #[error("{0}")]
    InvalidInput(&'static str),
    #[error(
        "The path must be an absolute path to a regular file or directory without aliases at the target"
    )]
    InvalidPath,
    #[error("The path is outside the permitted scope")]
    ScopeDenied,
    #[error("Invalid permission scope configuration")]
    InvalidScope(#[source] tauri::Error),
    #[error("The permission operation could not complete")]
    Worker(#[source] tauri::Error),
    #[error("Invalid archive or unsupported archive feature: {0}")]
    InvalidArchive(String),
    #[error("The archive exceeds the supported resource limits")]
    ArchiveLimit,
    #[error("The destination or archive entry already exists")]
    AlreadyExists,
    #[error("An archive entry with the selected path was not found")]
    EntryNotFound,
    #[error("The archive operation could not complete")]
    ArchiveWorker(#[source] tauri::Error),
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl Error {
    /// Machine-readable error code for callers that need to handle a specific failure.
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnsupportedPlatform => "unsupported_platform",
            Self::InvalidInput(_) => "invalid_input",
            Self::InvalidPath => "invalid_path",
            Self::ScopeDenied => "scope_denied",
            Self::InvalidScope(_) => "invalid_scope",
            Self::Worker(_) => "internal_error",
            Self::InvalidArchive(_) => "invalid_archive",
            Self::ArchiveLimit => "archive_limit",
            Self::AlreadyExists => "already_exists",
            Self::EntryNotFound => "entry_not_found",
            Self::ArchiveWorker(_) => "internal_error",
            Self::Io(error) => match error.kind() {
                io::ErrorKind::PermissionDenied => "permission_denied",
                io::ErrorKind::AlreadyExists => "already_exists",
                io::ErrorKind::NotFound => "not_found",
                io::ErrorKind::Unsupported => "unsupported_filesystem",
                _ => "io_error",
            },
        }
    }
}

// Send the code and display message over IPC while retaining source errors in Rust.
impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Payload {
            code: &'static str,
            message: String,
        }

        Payload {
            code: self.code(),
            message: self.to_string(),
        }
        .serialize(serializer)
    }
}
