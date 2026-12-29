# Flash and recover Aurora Edition 1.0 Beta 1 on macOS

**Hardware validation pending.** This updates an existing CatPlay installation on a Carlinkit Mini Ultra 3 **LY6238, Allwinner V821B, AIC8800D80, 16 MiB SPI NOR**. Confirm all four details from the board and existing firmware. Stop if uncertain. Excludes factory firmware, V553, V851S3, AK3918AN and RTL8733BS.

Only the kernel partition changes during installation. Pairing, settings and existing TLS credentials remain in persist. A failed write can prevent startup. **Before you begin, obtain a known-good kernel-only OTA and its trusted hashes for this exact device.** A full backup alone does not guarantee recovery. Read [Recovery](#recovery) first.

## 1. Prepare the Mac

Use a direct USB data cable, stable power and an open Mac lid. Save any logs first. Run `caffeinate -i` in a second Terminal until finished. Disconnect iPhones and other USB devices that could be mistaken for the dongle.

Use Python 3.12, pipx, libusb and the complete matching `v821b-aic8800d80` tools bundle from [CatPlay releases](https://github.com/catplay-labs/catplay/releases). Keep the extracted directory intact. Use the tools only. Put the Beta OTA and SHA256SUMS together in a separate folder. Open zsh **in that folder** and use the same session throughout. Adjust TOOLS if needed. Run one block at a time. **Stop on any error, unexpected output or missing success message.**

```zsh
umask 077
TOOLS="$HOME/Downloads/v821b-aic8800d80/tools"
OTA="$PWD/v821b-aic8800d80-aurora.1.0-beta.1.c2aota"
OTA_SHA=07e226b9a136d40554b41d85ee54b4a7013e328c4c96e127e7b7a56bd3a8df38
KERNEL_SHA=b565e340cba8bfcb2bf4aee9283b49a83df868ddad332ea73a31157e1af12428
aurora_sha() { shasum -a 256 "$1" | awk '{print $1}'; }
aurora_check_build() { [[ -f "$OTA" && "$(aurora_sha "$OTA")" == "$OTA_SHA" ]]; }
shasum -a 256 -c SHA256SUMS && aurora_check_build && echo "Beta OTA OK"
```

Expect `Beta OTA OK`. OTA_SHA covers the download. KERNEL_SHA covers the entire 15 MiB partition including erased padding. Check wizard help while online and confirm the flags below exist.

```zsh
(cd "$TOOLS" && pipx run --python python3.12 wizard.py --help)
```

## 2. Boot recovery in RAM

Compare USB listings before and after connecting the dongle. Check the physical port. The wizard may select the first match. Proceed only with one confirmed target.

```zsh
system_profiler SPUSBDataType
ioreg -p IOUSB -l -w0 | grep -E '(^.*USB.*@|idVendor|idProduct|bcdDevice|locationID)'
```

Choose **one** path. Both wizard commands stop before flashing.

- Running CatPlay (`05ac:12a8`, also used by iPhones). Allow for startup delay, then run the following.

```zsh
(cd "$TOOLS" && pipx run --python python3.12 wizard.py --machine v821b-aic8800d80 --refresh --no-flash)
```

- Already in FEL (`1f3a:efe8`). Use this instead.

```zsh
(cd "$TOOLS" && pipx run --python python3.12 wizard.py --machine v821b-aic8800d80 --already-fel --no-flash)
```

- Already in recovery (`0525:a4a1`). Skip the wizard.

## 3. Verify recovery and back up

Confirm `0525:a4a1` at the same port. Check that the route uses the dongle's USB Ethernet interface. Wi-Fi is unnecessary. Stop if the route uses another interface.

```zsh
networksetup -listallhardwareports
route -n get 192.168.51.2
```

Use a new private directory for every attempt. Accept a first SSH host key only after verifying the direct connection. Stop if it changes during this session.

```zsh
BACKUP=$(mktemp -d "$HOME/aurora-backup.XXXXXXXX") && echo "$BACKUP"
aurora_recovery() {
  ssh -T -o ConnectTimeout=8 -o HostKeyAlgorithms=+ssh-rsa \
    -o UserKnownHostsFile="$BACKUP/recovery_hosts" root@192.168.51.2 "$@"
}
aurora_recovery 'hostname; cat /proc/cmdline; cat /proc/mtd; df -k /tmp'
```

Require hostname `v821b-aic8800d80-recov`, `root=/dev/initrd`, `c2a_boot=recovery`, over 12 MiB available in /tmp and this exact layout.

| Device | Label | Size in hex |
| --- | --- | --- |
| mtd0 | boot0 | 00020000 |
| mtd1 | kernel | 00f00000 |
| mtd2 | persist | 000e0000 |

```zsh
aurora_guard() {
  aurora_recovery 'test "$(hostname)" = v821b-aic8800d80-recov &&
    grep -qw c2a_boot=recovery /proc/cmdline &&
    grep -q "root=/dev/initrd" /proc/cmdline &&
    grep -Eq "^mtd0: 00020000 .*\"boot0\"" /proc/mtd &&
    grep -Eq "^mtd1: 00f00000 .*\"kernel\"" /proc/mtd &&
    grep -Eq "^mtd2: 000e0000 .*\"persist\"" /proc/mtd'
}
aurora_match_mtd() {
  local result
  result=$(aurora_recovery "sha256sum /dev/mtd${1}ro") &&
    [[ "${result%% *}" == "$2" ]] && echo "mtd$1 OK"
}
aurora_backup() {
  local n
  [[ -d "$BACKUP" && ! -e "$BACKUP/mtd0.bin" ]] && aurora_guard || return 1
  for n in 0 1 2; do
    aurora_recovery "cat /dev/mtd${n}ro" > "$BACKUP/mtd$n.bin" || return 1
    aurora_match_mtd "$n" "$(aurora_sha "$BACKUP/mtd$n.bin")" || return 1
  done
  (cd "$BACKUP" &&
    cat mtd0.bin mtd1.bin mtd2.bin > nor.bin &&
    [[ $(stat -f %z nor.bin) == 16777216 ]] &&
    shasum -a 256 mtd?.bin nor.bin > SHA256SUMS &&
    shasum -a 256 -c SHA256SUMS)
}
aurora_backup && echo "Backup OK $BACKUP"
```

Wait for `Backup OK`. Each file is compared with the device. Keep the 16 MiB nor.bin, individual partitions and SHA256SUMS private. They can contain pairing data and keys. Compare the mtd1.bin hash with the known installed build before proceeding.

## 4. Stage the OTA in RAM

```zsh
aurora_check_ram() {
  local result
  result=$(aurora_recovery 'sha256sum /tmp/aurora.c2aota') &&
    [[ "${result%% *}" == "$OTA_SHA" ]]
}
aurora_guard && aurora_check_build &&
  aurora_recovery 'cat > /tmp/aurora.c2aota' < "$OTA" &&
  aurora_check_ram && echo "RAM upload OK"
```

Require `RAM upload OK`. No NOR write has occurred yet.

## 5. Write and verify

**This block writes flash.** Keep power and USB connected. Never use a full image, wipe persist or interrupt the write.

```zsh
aurora_write_kernel() {
  local n
  aurora_check_build && aurora_guard && aurora_check_ram || return 1
  (cd "$BACKUP" && [[ $(stat -f %z nor.bin) == 16777216 ]] && test -s SHA256SUMS && shasum -a 256 -c SHA256SUMS) || return 1
  for n in 0 1 2; do
    aurora_match_mtd "$n" "$(aurora_sha "$BACKUP/mtd$n.bin")" || return 1
  done
  aurora_recovery 'carlinkit_otalib ota /tmp/aurora.c2aota --keep-persist --staging'
}
aurora_write_kernel
```

Require successful exit, `OTA: verified kernel` and `OTA flash completed!`. If any check fails, stay in recovery. Verify boot0 and persist against your backup and kernel against Beta 1.

```zsh
aurora_match_mtd 0 "$(aurora_sha "$BACKUP/mtd0.bin")" &&
  aurora_match_mtd 1 "$KERNEL_SHA" &&
  aurora_match_mtd 2 "$(aurora_sha "$BACKUP/mtd2.bin")" &&
  echo "Verified before reboot"
```

Only after `Verified before reboot` run the following. SSH may disconnect.

```zsh
aurora_recovery 'sync && reboot'
```

## 6. Check normal startup

Wait through the configured delay. Confirm the original USB port returns to `05ac:12a8`. Join the dongle Wi-Fi (normally `C2A_AP`). Confirm the route uses that Wi-Fi interface before connecting with trusted SSH.

```zsh
route -n get 192.168.50.2
```

```zsh
ssh -T -o HostKeyAlgorithms=+ssh-rsa root@192.168.50.2 '
  cat /proc/cmdline
  sha256sum /dev/mtd1ro
  pidof catplay_c2a && pidof aurora-web'
echo "$KERNEL_SHA"
```

Expect `root=/dev/mtdfitro1`, identical hashes and both process IDs. Waiting for a car on the Mac is normal. Compare the browser certificate fingerprint with this result over verified SSH.

```zsh
ssh -T -o HostKeyAlgorithms=+ssh-rsa root@192.168.50.2 'cd /persist && if test -f web.crt; then cat web.crt; else sed -n "/BEGIN CERTIFICATE/,/END CERTIFICATE/p" aurora-tls.pem; fi' | openssl x509 -noout -fingerprint -sha256
```

Open [Web Config](https://192.168.50.2:8443) on a trusted network. There is no login. Check delay and channel before changing anything. Test CarPlay, maps, music and calls while parked.

## Recovery

- **Before the write** — If still in RAM recovery and no write started, use the sync and reboot command in step 5 to return to the installed system.
- **Write failed or hashes differ** — Keep power connected. Do not reboot. Check the USB route and recovery identity again. Keep the original backup. If boot0 or persist changed, stop and seek board-specific help. If only kernel verification failed, the original backup check will block a retry. Preserve it and take a fresh snapshot in step 3, treating this kernel as damaged. Retry only after resolving the failure with a verified compatible OTA.
- **Web or Wi-Fi unavailable** — Wait through startup delay, rejoin the AP and check the route. If CatPlay still enumerates, use step 2 over USB. Reflashing preserves settings, so an incompatible channel or invalid TLS credentials can persist.
- **No normal boot** — Check the cable, port and USB IDs. Use the FEL or recovery path in step 2 if available. If neither appears and CatPlay cannot start, stop. Forced hardware FEL entry is unverified for this board. Do not guess test points or use another machine preset.
- **Rollback** — Use the previous build's verified instructions and matching kernel-only OTA, download hash and full partition hash. Repeat backup and verification with that build's values. Never use Beta hashes to validate another build. Never feed nor.bin or mtd dumps to the wizard. Raw NOR restoration is outside this guide.
