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
}
