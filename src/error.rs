use serde::{Serialize, Serializer};
use std::io;

pub type Result<T> = std::result::Result<T, Error>;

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
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl Error {
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnsupportedPlatform => "unsupported_platform",
            Self::InvalidInput(_) => "invalid_input",
            Self::InvalidPath => "invalid_path",
            Self::ScopeDenied => "scope_denied",
            Self::InvalidScope(_) => "invalid_scope",
            Self::Worker(_) => "internal_error",
            Self::Io(error) => match error.kind() {
                io::ErrorKind::PermissionDenied => "permission_denied",
                io::ErrorKind::NotFound => "not_found",
                io::ErrorKind::Unsupported => "unsupported_filesystem",
                _ => "io_error",
            },
        }
    }
}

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
