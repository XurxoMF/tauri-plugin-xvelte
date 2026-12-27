use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct SetPermissionsRequest {
    pub path: PathBuf,
    pub permissions: PermissionChange,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PermissionChange {
    UnixMode {
        mode: u32,
    },
    WindowsAcl {
        sid: String,
        rights: Vec<WindowsAccess>,
    },
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WindowsAccess {
    Read,
    Write,
    Execute,
}

#[derive(Debug, Deserialize)]
pub(crate) struct PermissionPathScope {
    pub path: PathBuf,
}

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
