# CatPlay Plus Web Config · Beta 1

**No login or password.** Anyone with network access to this service can change both settings or restart the dongle. Use a trusted Wi-Fi network, keep the service off shared networks and never forward the port. Use only while parked. HTTPS protects the connection. Host, Origin and custom-header checks limit browser requests but do not authenticate users.

## Setup for maintainers

The server is a separate Rust workspace. Run `cargo test --locked` here. Build for the same RV32 musl target and sysroot as CatPlay. In a disposable rootfs staging container with the extracted image at /base, use `sh install-rootfs.sh /base /work/aurora-web` before rebuilding EROFS. Never run this on a live device.

## First boot and verification

The server creates a per-device self-signed certificate for 192.168.50.2 and a private key on first start. Both are stored together in `/persist/aurora-tls.pem` (mode 0600) and reused across boots. Never copy this file to another dongle, include it in firmware, or share it with testers. Keep persist when updating.

A complete existing `/persist/web.crt` and `/persist/web.pem` pair takes precedence, including credentials from earlier builds. If the manual pair is incomplete or the selected identity is invalid, the web service stops without replacing it. CatPlay starts separately. The optional OpenSSL 3 helper `sh credentials.sh /path/outside/repo/new-device-directory` is only for manual provisioning. Store both manual files on the device as root with mode 0600.

Open https://192.168.50.2:8443 from the dongle network. Self-signed HTTPS can trigger a browser warning. Compare the SHA-256 certificate fingerprint via a trusted maintenance connection before accepting it. On a trusted Mac with verified SSH access, this command processes the certificate locally without saving the private key to disk. Never redirect the SSH output to a file or log.

```sh
ssh -T root@192.168.50.2 'cd /persist && if test -f web.crt; then cat web.crt; else sed -n "/BEGIN CERTIFICATE/,/END CERTIFICATE/p" aurora-tls.pem; fi' | openssl x509 -noout -fingerprint -sha256
```

## Settings

- Startup delay is 0–120 seconds. This can delay the web service after reboot.
- Channel choices are 36, 48, 149 and 161. Device default removes the override. Check local availability and phone support first.
- Save & reboot stores both values in /persist/config.txt, retaining other keys and comments. Restart discards unsaved changes. Both actions disconnect CarPlay.
- If the existing values fall outside the supported range the page refuses to edit them. If a channel change prevents reconnection, use the matching USB recovery environment to restore the previous config from /persist/config.web-backup. Keep this backup private. Check the device and recovery path before changing channels.
