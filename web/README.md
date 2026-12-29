# Aurora Web Config · Beta 1

**No login or password.** Anyone with network access to this service can change both settings or restart the dongle. Use a trusted Wi-Fi network, keep the service off shared networks and never forward the port. Use only while parked. HTTPS protects the connection. Host, Origin and custom-header checks limit browser requests but do not authenticate users.

## Setup for maintainers

The server is a separate Rust workspace. Run `cargo test --locked` here. Build for the same RV32 musl target and sysroot as CatPlay. In a disposable rootfs staging container with the extracted image at /base, use `sh install-rootfs.sh /base /work/aurora-web` before rebuilding EROFS. Never run this on a live device.

Create a unique TLS key and certificate for each device with OpenSSL 3 on a trusted computer. Run `sh credentials.sh /path/outside/repo/new-device-directory` with a new directory and record its SHA-256 fingerprint. Keep the private key secret. Never bundle credentials in the image.

Provision web.crt and web.pem under /persist via a trusted maintenance connection, owned by root with permissions 0600. Preserve existing device-specific credentials if already provisioned and verified. Missing or invalid credentials prevent the web service from starting. CatPlay starts separately. After restarting, connect to the dongle's network, open https://192.168.50.2:8443 and verify the certificate fingerprint before use. Renew the certificate before its one-year expiry.

## Settings

- Startup delay is 0–120 seconds. This can delay the web service after reboot.
- Channel choices are 36, 48, 149 and 161. Device default removes the override. Check local availability and phone support first.
- Save & reboot stores both values in /persist/config.txt, retaining other keys and comments. Restart discards unsaved changes. Both actions disconnect CarPlay.
- If the existing values fall outside the supported range the page refuses to edit them. If a channel change prevents reconnection, use the matching USB recovery environment to restore the previous config from /persist/config.web-backup. Keep this backup private. Check the device and recovery path before changing channels.
