//! Linux Electron sidecar only: private local refresh-token file for Gaming Mode.
//! File permissions restrict access but do not encrypt the token at rest.
use crate::{auth::TokenBundle, logout_barrier::LogoutBarrier};
use zeroize::Zeroizing;
fn barrier() -> Result<LogoutBarrier, String> {
    LogoutBarrier::acquire(&crate::settings::root()?.join("remember-login-v2"))
}
pub fn save(bundle: &TokenBundle) -> Result<(), String> {
    let guard = barrier()?;
    guard.block()?;
    guard.advance()?;
    let token = bundle.refresh_token.expose();
    if token.is_empty() { return Err("No refresh token".into()); }
    guard.write_refresh_token(token.as_bytes())?;
    guard.unblock()
}
pub fn load() -> Result<Option<TokenBundle>, String> {
    let guard = barrier()?;
    if guard.blocked()? { return Ok(None); }
    let secret = match guard.read_refresh_token()? {
        Some(value) => Zeroizing::new(value),
        None => return Ok(None),
    };
    let token = std::str::from_utf8(&secret).map_err(|_| "Invalid saved refresh token")?;
    if token.is_empty() { return Ok(None); }
    // Only a refresh token is restored. Live Xbox rights are obtained again from Microsoft.
    let bundle = TokenBundle {
        refresh_token: crate::auth::RedactedToken::new(token.to_owned()),
        user_token: serde_json::Value::Null,
        device_token: serde_json::Value::Null,
        sisu_token: serde_json::Value::Null,
        proof_key_hex: Default::default(),
        web_token: serde_json::Value::Null,
        home_stream_token: serde_json::Value::Null,
        cloud_stream_token: None,
        lpt: None,
        acquired_at_unix: 0,
    };
    Ok(Some(bundle))
}
pub fn delete() -> Result<(), String> {
    let guard = barrier()?;
    guard.block()?;
    guard.advance()?;
    guard.remove_refresh_token()
}
