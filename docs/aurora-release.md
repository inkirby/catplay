# CatPlay Aurora Edition 1.0 Beta 1

**Pre-release · Hardware validation pending.** Based on CatPlay `e1cf6b0`. Back up your device and confirm that you can enter USB recovery before installing this kernel-only update. Preserve the persist partition.

## Hardware

The only target for this beta is the **Carlinkit Mini Ultra 3 LY6238** with Allwinner V821B, AIC8800D80 Wi-Fi and 16 MiB SPI NOR, running the matching CatPlay firmware. Check the board, radio, storage layout and existing firmware before installation. If any of these are unknown, stop and confirm the hardware first. A product name or Wi-Fi chipset alone cannot identify a compatible image.

Do not use this build on V553, V851S3, AK3918AN, or V821B boards with RTL8733BS. The instrument cluster requires a compatible display with map display enabled.

## Changes

- Use the manufacturer reported over iAP2 when AirPlay omits it. Preserve display layout and initial stream information.
- Forward instrument cluster map requests to the iPhone, including the display identifier and URL.
- Duplicate decoded 48 kHz mono alerts for vehicles requiring stereo alert output.

## Web Config

Connect to the dongle's Wi-Fi and open https://192.168.50.2:8443 to adjust startup delay or Wi-Fi channel, save and reboot, or restart without saving. On first start the device creates a unique self-signed HTTPS certificate unless one is already provisioned. A browser warning is expected. Verify the certificate fingerprint through a trusted device connection before accepting it.

**No login is required.** Anyone who can reach the service can change settings and restart the dongle. Use a trusted network while parked. An incompatible channel can prevent reconnection.

## Known issues

### Now Playing metadata

The vehicle’s media display may show a blank title or artist and a stopped playback state while music is playing. Use the CarPlay screen for track information. Play, pause and skip controls can still work independently.

### Call state and steering-wheel controls

The vehicle may not show an incoming or active call. Steering-wheel buttons may fail to answer or end calls. Use the CarPlay call controls when available. If the incoming call banner is missing, tap the green clock in CarPlay to open the call screen. The stereo alert fix addresses ringtone audio only.

## Feedback

Report the board identifier, CatPlay version, iOS version, Aurora version and steps to reproduce. Remove personal details, device identifiers and credentials before sharing logs or screenshots. Never attach flash backups, pairing data or private keys.
