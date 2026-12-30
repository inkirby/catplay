# CatPlay Plus 1.0 Beta 1

**Pre-release · Limited hardware testing.** Based on CatPlay `e1cf6b0`. Back up your device and confirm that you can enter USB recovery before installing this kernel-only update. Preserve the persist partition.

Use **Wizard+** (`wizard-plus.py`) for a verified backup and kernel-only update on macOS.

Read the [Beta 1 flash and recovery guide](aurora-flash-recovery.md) before connecting the dongle. Follow the macOS steps to verify the OTA, back up all partitions and check the write before rebooting.

## Hardware

**The prebuilt firmware and Wizard+ support only the Carlinkit Mini Ultra 3 LY6238** with Allwinner V821B, AIC8800D80 Wi-Fi and 16 MiB SPI NOR, running the matching CatPlay firmware. Check the board, radio, storage layout and existing firmware before installation. If any of these are unknown, stop and confirm the hardware first. A product name or Wi-Fi chipset alone cannot identify a compatible image.

Do not use this build on V553, V851S3, AK3918AN, or V821B boards with RTL8733BS. The instrument cluster requires a compatible display with map display enabled.

Developers may port the source code to other CatPlay-supported hardware. We have not built or tested this release for other platforms.

## Changes

- Fix CarPlay disconnects during spoken navigation by converting decoded 48 kHz mono guidance to stereo when the vehicle requires it.
- Use the manufacturer reported over iAP2 when AirPlay omits it. Preserve display layout and initial stream information.
- Forward instrument cluster map requests to the iPhone, including the display identifier and URL.
- Duplicate decoded 48 kHz mono alerts for vehicles requiring stereo alert output.

## Web Config

Connect to the dongle's Wi-Fi and open https://192.168.50.2:8443 to adjust startup delay or Wi-Fi channel, save and reboot, or restart without saving. On first start the device creates a unique self-signed HTTPS certificate unless one is already provisioned. A browser warning is expected. Verify the certificate fingerprint through a trusted device connection before accepting it.

**No login is required.** Anyone who can reach the service can change settings and restart the dongle. Use a trusted network while parked. An incompatible channel can prevent reconnection.

## Known issues

- **Waiting for Connection** — If your iPhone is connected to CatPlay but the car display still shows “Waiting for Connection”, open **Settings → Bluetooth** on your iPhone, tap **ⓘ** next to **CatPlay**, then turn **CarPlay** off and back on.
- **Dongle LED** — The status LED may stay off even while CarPlay is connected. Check the car display for connection status.
- **Now Playing metadata** — The car may show missing track details or an incorrect playback status. Check CarPlay for both.
- **Call state and steering-wheel controls** — The car may not show calls or let you answer or hang up from the wheel. Use CarPlay’s call controls or tap the green clock if the banner is missing.

## Feedback

Report the board identifier, CatPlay version, iOS version, head unit software version and steps to reproduce. Remove personal details, device identifiers and credentials before sharing logs or screenshots. Never attach flash backups, pairing data or private keys.
