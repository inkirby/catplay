# CatPlay Plus

[CatPlay Plus 1.0 Beta 1](https://github.com/inkirby/catplay/tree/aurora-release) combines the three changes below with navigation audio fixes and a web interface for startup delay, Wi-Fi channel and restart.

**Beta 1 targets only the Carlinkit Mini Ultra 3 LY6238 with V821B, AIC8800D80 and 16 MiB SPI NOR running CatPlay.** Web Config has no login. Anyone who can reach it can change settings or reboot the dongle.

[Release notes and known issues](https://github.com/inkirby/catplay/blob/aurora-release/docs/aurora-release.md) · [Hardware requirements](https://github.com/inkirby/catplay/blob/aurora-release/docs/aurora-hardware.md) · [Flash and recovery guide](https://github.com/inkirby/catplay/blob/aurora-release/docs/aurora-flash-recovery.md)

## Individual compatibility changes

This fork tracks three independent changes for cars using Aurora and Sensus. Each branch starts from the same [upstream CatPlay](https://github.com/catplay-labs/catplay) revision, `e1cf6b0`. The default branch contains the overview and ignore rules. To test a change, check out its branch.

| Branch | Change | Regression coverage |
| --- | --- | --- |
| [pr/airplay-manufacturer](https://github.com/inkirby/catplay/tree/pr/airplay-manufacturer) | Fall back to the iAP2 manufacturer when AirPlay omits it and preserve display metadata. | Sanitized Aurora and Sensus fixtures, manufacturer state across sessions |
| [pr/cluster-show-ui](https://github.com/inkirby/catplay/tree/pr/cluster-show-ui) | Forward the instrument cluster's showUI request to the iPhone. | Routing of a cluster map request |
| [pr/alert-stereo](https://github.com/inkirby/catplay/tree/pr/alert-stereo) | Duplicate decoded 48 kHz mono alerts for vehicles that require stereo alert output. | Format selection and stereo sample transfer |

## Testing the changes

Run the commands for the selected branch on Linux with the project build dependencies installed.

```sh
# pr/airplay-manufacturer
cargo test --locked -p catplay_carplay --test volvo_info
cargo test --locked -p catplay_carplay_tx_gadget --lib

# pr/cluster-show-ui or pr/alert-stereo
cargo test --locked -p catplay_c2a --no-default-features --lib
```

These checks cover software behavior. The isolated branches still need in-vehicle validation. The upstream documentation follows.

---

<img src="./c2a/catplay_c2a/assets/logo_hires.png" width="300">

## CatPlay

CatPlay is a complete implementation of CarPlay protocol, dual-role(transmitter/receiver) with both USB and WiFi/Bluetooth support.

This includes implementations of AirPlay, HomeKit, MFi and iAP2 protocols; as well as all the necessary "glue" for the embedded Linux ecosystem.

It **DOES NOT** require any CarPlay SDKs to run - everything has been implemented from scratch - in Rust.

Thanks to that, the project stays independent of quirks assosciated with given versions of CarPlay SDK frozen in time, as well as issues caused by lack of memory safety in the SDK.

## Why?

CarPlay modding has been almost dead over last few years, and dominated entirely by buggy closed-source Chineese firmwares.

I got a popular Carlinkit wireless-to-wired adapter, but it's software quality and stability was extremely bad.

CatPlay was created so I could finally enjoy flawless wireless CarPlay in my car ;) 

The project comes with it's own "**Carplay2Air**" software, which right now is almost at feature parity with Carlinkit,
while offering much better performance and stability.

## Running
CatPlay is designed to run on so-called "wireless CarPlay dongles"; this is because an Apple MFi chip is a requirement to run it.  
  
CatPlay ships with a custom, heavily customized Yocto-based firmware.

## Firmware
The main CatPlay firmware port is the Carlinkit Mini Ultra (Ingenic X1600EN/AIC8800D80) port.  
As a result of heavy R&D, from the first public release it already offers unmatched levels of performance, stability and boot time.  

## Quick start

| Port Status     | Marketing ID                                                            | SoC               | Radio      | Vendor ID                  | Bundle                                                                                                          | Flashing tut                                                                                                             |
|-----------------|-------------------------------------------------------------------------|-------------------|------------|----------------------------|-----------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------|
| ✅ Stable        | Carlinkit Mini Ultra 1<br>Wooboobox M5<br>Wooboobox M6<br>Wooboobox M11 | Ingenic X1600     | AIC8800D80 | AX1800M                    | [x1600-aic8800d80.7z](https://github.com/catplay-labs/catplay/releases/latest/download/x1600-aic8800d80.7z) | [Carlinkit Mini Ultra.md](https://github.com/catplay-labs/catplay-firmware/blob/master/docs/Carlinkit%20Mini%20Ultra.md) |
| ✅ Stable        | Carlinkit Mini Ultra 1<br>Wooboobox B12<br>EKIY EC03                    | Allwinner V821B   | RTL8733BS  | ly5190<br>ly5166<br>ly5101 | [v821b-rtl8733bs.7z](https://github.com/catplay-labs/catplay/releases/latest/download/v821b-rtl8733bs.7z)       | [V821.md](https://github.com/catplay-labs/catplay-firmware/blob/master/docs/V821.md)                                     |
| ✅ Beta          | Wooboobox T2                                                            | Allwinner V851S   | AIC8800D80 | V851S3                     | [v851s3-aic8800d80.7z](https://github.com/catplay-labs/catplay/releases/latest/download/v851s3-aic8800d80.7z)   | [V851S.md](https://github.com/catplay-labs/catplay-firmware/blob/master/docs/V851S.md)                                   |
| ✅ Beta          | Carlinkit Mini Ultra 6                                                  | Allwinner V553    | AIC8800D80 | V553                       | [v553-aic8800d80.7z](https://github.com/catplay-labs/catplay/releases/latest/download/v553-aic8800d80.7z)       | [V851S.md](https://github.com/catplay-labs/catplay-firmware/blob/master/docs/V851S.md)                                   |
| ✅ Beta          | Carlinkit Mini Ultra 3<br>Carlinkit CCPA-C2Air                          | Allwinner V821B   | AIC8800D80 | -                          | [v821b-aic8800d80.7z](https://github.com/catplay-labs/catplay/releases/latest/download/v821b-aic8800d80.7z)       | [V821.md](https://github.com/catplay-labs/catplay-firmware/blob/master/docs/V821.md)                                     |
| ✅ Beta          | Carlinkit Mini Ultra 1                                                  | Anyka AN3918AV130 | AIC8800D80 | AK3918AN                   | [ak3918av130-aic8800d80.7z](https://github.com/catplay-labs/catplay/releases/latest/download/ak3918av130-aic8800d80.7z) | [Anyka.md](https://github.com/catplay-labs/catplay-firmware/blob/master/docs/Anyka.md)                                   |
| ⏳ Port in queue | Carlinkit 3.0/4.0/5.0                                                   | IMX6ULL           | -          | -                          | -                                                                                                               | -                                                                                                                        |
| ⏳ Port in queue | Carlinkit CCPA-C2Air                                                    | Axera AX520       | AIC8800D80 | -                          | -                                                                                                               | -                                                                                                                        |

Not sure which to flash?  
Future releases will ship a script which can ID your dongle.    
For now, you can just try both stable releases and rest assured that the process protects against bricking incompatible dongles - it just won't progress.  
If neither of them works, you're likely on the incompatible side right now.

## Car compatibility

Some incompatibilities with different cars are expected at this stage (resulting in no detection of the dongle).  
The reasons for this have _mostly_ been mapped, however fixing them requires some trial-and-error with live access to given car, which will continue to happen over time.

| Car                    | HU                                | OS                   | Compatible | Issues | Carplay SDK |
|------------------------|-----------------------------------|----------------------|------------|--------|-------------|
| Mercedes W213          | NTG5.5                            | Windows Embedded (?) | Yes        | None   | 280.33.12.1 |
| Mercedes 2018-2020     | MBUX 1 NTG 6.0                    | Linux 3.18           | Yes*       | None   | 320.17.3    |
| SEAT Leon 5F (2019)    | TechniSat MIB2/MST2               | QNX                  | Yes        | None   | 210.81      |
| Audi/Porsche ~2020 era | HARMAN MIB2/MHI2                  | QNX                  | Yes        | None   | 210.81      |
| Mazda 3                | Desay SV                          | Unknown              | Yes        | None   | 320.17.6    |
| Peugeot 208 II (2023)  | Continental NAC W4                | Linux                | Yes*       | None   | Unknown     |
| Peugeot 2018-2019      | Continental NAC W3                | Linux                | Yes*       | None   | Unknown     |
| Hyundai Solaris        | Hyundai Mobis (Telechips TCC802x) | Linux                | Yes        | None   | 320.17.3    |
| Ford Fiesta (SYNC 3)   | Ford SYNC 3                       | QNX                  | Yes        | None   | Unknown     |

\* compatibility might be limited to Ingenic port

## iOS compatibility
Only iOS 26+ was tested.

## CarPlay Ultra mode

Note that CarPlay Ultra mode is currently not supported.  
If you have a spare Aston Martin 2025 with CarPlay Ultra collecting dust, please consider donating it towards the project to help development!  
(DM me for shipping instructions)

## Known limitations
- incomplete GPS sync
- incomplete "now playing" sync
- aggresive reconnects (pulling the dongle in and out several times) after few random times, trigger an iOS bug that makes it such that _all_ CarPlay invites will be ignored, until you pull out the phone and _manually_ disconnect the Wi-Fi network. there is however one way to detect this and unglitch the phone remotely, which may be implemented in the future.
- remembering the dongle's network as "auto connect" is a trigger for the exact same iOS bug. please never do this
