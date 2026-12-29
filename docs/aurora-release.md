# CatPlay Aurora Edition 1.0 Beta 1

**Draft · Hardware validation pending.** This branch is based on CatPlay `e1cf6b0`. There is no installable release attached to this draft.

## Hardware

The only target for this beta is the **Carlinkit Mini Ultra 3 LY6238** with Allwinner V821B, AIC8800D80 Wi-Fi and 16 MiB SPI NOR, running the matching CatPlay firmware. Check the board, radio, storage layout and existing firmware before installation. If any of these are unknown, stop and confirm the hardware first. A product name or Wi-Fi chipset alone cannot identify a compatible image.

Do not use this build on V553, V851S3, AK3918AN, or V821B boards with RTL8733BS. See the [hardware notes](aurora-hardware.md).

## Changes

- Use the manufacturer reported over iAP2 when AirPlay omits it. Preserve display layout and initial stream information.
- Forward instrument cluster map requests to the iPhone, including the display identifier and URL.
- Duplicate decoded 48 kHz mono alerts for vehicles requiring stereo alert output.

## Web Config

Startup delay, Wi-Fi channel, Save & reboot and Restart are available after [per-device TLS setup](../web/README.md). **No login is required.** Anyone who can reach the service can change settings and restart the dongle. Use a trusted network while parked. An incompatible channel can prevent reconnection.

## Known limitations

The cluster requires compatible hardware and an enabled map display. Media metadata, steering-wheel call controls, automatic reconnection and incoming call banners remain unverified in this beta. No diagnostic dashboard or experimental metadata relay is included.

## Feedback

Report the board identifier, CatPlay version, iOS version, Aurora version and steps to reproduce. Remove personal details, device identifiers and credentials before sharing logs or screenshots. Never attach flash backups, pairing data or private keys.
