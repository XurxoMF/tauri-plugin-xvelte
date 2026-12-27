//! Defines the data exchanged between the TypeScript binding, the Tauri command
//! and the capability configuration.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Payload sent by the frontend to change the permissions of one filesystem object.
#[derive(Debug, Deserialize, Serialize)]
pub struct SetPermissionsRequest {
    /// Absolute path of the file or directory to change.
    pub path: PathBuf,
    pub permissions: PermissionChange,
}

/// The IPC payload selects a permission model using its camel-case `kind` field.
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PermissionChange {
    /// Replaces the ordinary POSIX permission bits of the target.
    UnixMode {
        /// Numeric permission bits from zero through `0o777`.
        mode: u32,
    },
    /// Sets the explicit allow rights for one Windows SID. An empty list removes them.
    WindowsAcl {
        sid: String,
        rights: Vec<WindowsAccess>,
    },
}

/// Rights that can be assigned to a Windows SID.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WindowsAccess {
    Read,
    Write,
    Execute,
}

/// A path or glob entry in the command capability’s `allow` or `deny` list.
#[derive(Debug, Deserialize)]
pub(crate) struct PermissionPathScope {
    pub path: PathBuf,
}

/// Encoding used to read or write an archive, independent of its filename.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ArchiveFormat {
    Zip,
    Tar,
    Gz,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListArchiveRequest {
    pub format: ArchiveFormat,
    pub path: PathBuf,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateArchiveRequest {
    pub format: ArchiveFormat,
    pub path: PathBuf,
    pub sources: Vec<ArchiveSource>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveSource {
    pub path: PathBuf,
    pub entry_path: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractArchiveRequest {
    pub format: ArchiveFormat,
    pub path: PathBuf,
    pub destination: PathBuf,
    pub entries: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveEntry {
    pub path: String,
    pub kind: ArchiveEntryKind,
    pub size: Option<u64>,
    pub compressed_size: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ArchiveEntryKind {
    File,
    Directory,
    Unsupported,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ArchiveAccess {
    Read,
    Write,
}

/// A capability grants one path role. An unqualified deny covers both roles.
#[derive(Debug, Deserialize)]
pub(crate) struct ArchivePathScope {
    pub path: PathBuf,
    pub access: Option<ArchiveAccess>,
}

// Unit tests check that the Rust models match the JSON contract of the guest bindings.
#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn permission_requests_use_the_public_wire_format() {
        let unix =
            json!({ "path": "/tmp/file", "permissions": { "kind": "unixMode", "mode": 384 } });
        let windows = json!({
            "path": "C:\\file",
            "permissions": { "kind": "windowsAcl", "sid": "S-1-5-32-545", "rights": ["read", "execute"] }
        });
        for value in [unix, windows] {
            let request: SetPermissionsRequest = serde_json::from_value(value.clone()).unwrap();
            assert_eq!(serde_json::to_value(request).unwrap(), value);
        }
    }
    #[test]
    fn archive_requests_and_nullable_entry_sizes_use_camel_case() {
        let request = json!({
            "format": "zip",
            "path": "/tmp/pack.mcpack",
            "sources": [{ "path": "/tmp/a", "entryPath": "nested/a" }]
        });
        let decoded: CreateArchiveRequest = serde_json::from_value(request.clone()).unwrap();
        assert_eq!(serde_json::to_value(decoded).unwrap(), request);
        let entry = ArchiveEntry {
            path: "backup.tar".into(),
            kind: ArchiveEntryKind::File,
            size: None,
            compressed_size: Some(41),
        };
        assert_eq!(
            serde_json::to_value(entry).unwrap(),
            json!({
                "path": "backup.tar", "kind": "file", "size": null, "compressedSize": 41
            })
        );
    }
}
