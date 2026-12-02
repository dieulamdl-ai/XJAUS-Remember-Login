//! Linux Electron sidecar only: store only the OAuth refresh token in Secret Service.
//! Never use the old credential entry or fall back to plaintext storage.
use crate::{auth::TokenBundle, logout_barrier::LogoutBarrier};
use zeroize::Zeroizing;
const SERVICE: &str = "io.github.xjaus.xjaus";
const ACCOUNT: &str = "xbox-auth-remember-v1";
fn barrier() -> Result<LogoutBarrier, String> {
    LogoutBarrier::acquire(&crate::settings::root()?.join("remember-login-v1"))
}
fn entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICE, ACCOUNT).map_err(|_| "Secret Service unavailable".into())
}
pub fn save(bundle: &TokenBundle) -> Result<(), String> {
    let guard = barrier()?;
    guard.block()?;
    guard.advance()?;
    let token = bundle.refresh_token.expose();
    if token.is_empty() { return Err("No refresh token".into()); }
    entry()?.set_secret(token.as_bytes()).map_err(|_| "Cannot save refresh token in Secret Service")?;
    guard.unblock()
}
pub fn load() -> Result<Option<TokenBundle>, String> {
    let guard = barrier()?;
    if guard.blocked()? { return Ok(None); }
    let secret = match entry()?.get_secret() {
        Ok(value) => Zeroizing::new(value),
        Err(keyring::Error::NoEntry) => return Ok(None),
        Err(_) => return Err("Cannot read Secret Service".into()),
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
    match entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err("Cannot remove saved refresh token".into()),
    }
}
