use tauri::{AppHandle, Runtime, command};

use crate::Result;
use crate::XvelteExt;
use crate::models::*;

#[command]
pub(crate) async fn ping<R: Runtime>(
    app: AppHandle<R>,
    payload: PingRequest,
) -> Result<PingResponse> {
    app.xvelte().ping(payload)
}
