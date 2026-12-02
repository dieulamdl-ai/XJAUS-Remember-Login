# Unofficial XJAUS 1.2.4 — Remember login (Linux x64)

This is modified source, not an executable or an official release. Automatic login is enabled by default only in the production Linux Electron sidecar. It stores the Microsoft refresh token via the existing keyring library in a separate Secret Service entry, not the Microsoft password. The existing durable logout barrier is used to authorize restoration. No legacy token is loaded and no plaintext fallback is provided. The initial auth status request attempts a fresh Xbox token exchange. Existing refresh operations update the remembered refresh token. Explicit sign-out blocks restoration and removes the remembered entry, and still runs upstream legacy cleanup.

If Secret Service is unavailable, locked, or the refresh token is rejected, you may need to sign in again. KDE Wallet / Secret Service needs to be available in your Bazzite session; Gaming Mode may differ from Desktop Mode. No new renderer-facing token IPC is exposed. A crash during sign-out before durable cleanup completes can leave a previously saved token; use a completed sign-out, not forced termination, to clear it.

## Build on a Linux x64 machine with Docker and internet

Extract the ZIP, open a terminal in the source folder, then run `node scripts/packaging.cjs` (requires Node and Docker). This is the upstream container build pipeline, which installs dependencies, runs the upstream tests, builds the Rust backend and packages AppImage/RPM/DEB. The expected AppImage is `release/linux/XJAUS-1.2.4-x86_64.AppImage`. Rename it to `XJAUS-1.2.4-remember-login-x86_64.AppImage` to distinguish it from upstream. Do not bypass Electron sandbox protections.

Alternatively use the included manual GitHub Actions workflow on a repository containing this source (Actions > Build unofficial Linux AppImage > Run workflow). It uses the upstream build container and uploads the AppImage if successful. No Microsoft credentials are required for the build. Keep your original AppImage as a backup.

## Validation before relying on this modification

The Rust code has not been compiled or tested against a real Microsoft account in the authoring environment (no Rust compiler, Docker or external DNS). Run the upstream build and test suite. The Electron IPC bounds and security tests were checked separately; see `REMEMBER-LOGIN-TESTS.txt`. In Desktop Mode sign in, close the app completely, restart, verify the console loads, and test streaming. Repeat in Gaming Mode. Then sign out, restart, and confirm that login is required. Test an unavailable/locked keyring and revoked token as well. Do not enter your credentials in any third-party build service.
