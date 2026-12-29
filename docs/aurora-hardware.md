# Aurora Edition hardware scope

| Identification | Firmware machine | Architecture | Status |
| --- | --- | --- | --- |
| [LY6238 / Mini Ultra 3](https://github.com/catplay-labs/catplay-firmware/blob/master/docs/V821.md) | `v821b-aic8800d80` | RISC-V 32 | First beta target, 16 MiB NOR only |
| [V553 / Mini Ultra 6](https://github.com/catplay-labs/catplay-firmware/blob/master/docs/V851S.md) | `v553-aic8800d80` | ARMv7 Cortex-A7 | Excluded |
| [AK3918AN / Mini Ultra 1](https://github.com/catplay-labs/catplay-firmware/blob/master/docs/Anyka.md) | `ak3918av130-aic8800d80` | ARMv5 ARM926EJ-S | Excluded |

The three application changes can be evaluated on other platforms from source. Each platform requires a matching toolchain, boot components, image layout, recovery procedure and hardware validation. Never rename a V821B package to target a different board.

V553 uses the V851S3 platform with a different device tree, boot overlay and NAND. Keep its boot load workaround and validate cold starts before adding another service. Upstream documents no automatic vendor backup and restore for this layout.

The Anyka port has 64 MiB RAM and limited recovery after a failed flash. Upstream reports an unresponsive MFi chip, separate certificate requirements and Linux-native first installation. Treat recovery, provisioning and memory usage as separate release blockers for this target.
