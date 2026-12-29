#!/usr/bin/env python3
"""CatPlay Plus 1.0 Beta 1 kernel update for an existing LY6238 CatPlay installation."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import plistlib
import re
import subprocess
import sys
import tempfile
import time

MACHINE = "v821b-aic8800d80"
OTA = f"{MACHINE}-plus.1.0-beta.1.c2aota"
PACKAGE = "5a90b1ce59863b7e5abb41e0f27951dcc82eb0b1e7284cc6427a94356a39b0ab"
KERNEL = "9c71cb40272c2dbe36e3642c4d5a0f279fa7992354ba1b723b73cac175b07705"
PARTS = {"boot0": 131072, "kernel": 15728640, "persist": 917504}
HOST = "192.168.51.2"
NORMAL, FEL, RECOVERY = (0x5ac, 0x12a8), (0x1f3a, 0xefe8), (0x525, 0xa4a1)


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def device():
    tree = plistlib.loads(subprocess.check_output(["ioreg", "-a", "-p", "IOUSB", "-l"]))
    pending = tree if isinstance(tree, list) else [tree]
    found = []
    while pending:
        node = pending.pop()
        pending.extend(node.get("IORegistryEntryChildren", []))
        ids = node.get("idVendor"), node.get("idProduct")
        if ids in (NORMAL, FEL, RECOVERY):
            found.append((ids, node["locationID"]))
    require(len(found) == 1, "Connect exactly one confirmed dongle. Disconnect iPhones.")
    return found[0]


def route():
    result = subprocess.run(["route", "-n", "get", HOST], capture_output=True, text=True)
    match = re.search(r"interface:\s+(en\d+)", result.stdout)
    return match[1] if match else None


def verify_remote(remote, hashes):
    for i, name in enumerate(PARTS):
        result = remote(f"sha256sum /dev/mtd{i}ro")
        require(result.split()[:1] == [hashes[name].encode()], f"{name} hash mismatch")


def backup(remote, folder, now):
    folder.mkdir(parents=True, mode=0o700)
    print(f"Private backup: {folder}", flush=True)
    hashes = {}
    with (folder / "nor.bin").open("xb") as full:
        for i, (name, size) in enumerate(PARTS.items()):
            data = remote(f"cat /dev/mtd{i}ro")
            require(len(data) == size, f"Short read: {name}")
            (folder / f"{name}.bin").write_bytes(data)
            full.write(data)
            hashes[name] = sha(data)
    verify_remote(remote, hashes)
    hashes["nor"] = sha(b"".join((folder / f"{n}.bin").read_bytes() for n in PARTS))
    (folder / "SHA256SUMS").write_text("".join(f"{h}  {n}.bin\n" for n, h in hashes.items()))
    check_files(folder, hashes)
    (folder / "manifest.json").write_text(json.dumps(dict(
        machine=MACHINE, created_at=now.isoformat(), flash_size=sum(PARTS.values()),
        partitions=list(PARTS), verified=True), indent=2) + "\n")
    return hashes


def check_files(folder, hashes):
    for name, digest in hashes.items():
        require(sha((folder / f"{name}.bin").read_bytes()) == digest, f"Bad backup: {name}")


def install(remote, folder, package):
    now = datetime.datetime.now().astimezone()
    folder = folder / now.strftime("%Y%m%d-%H%M%S")
    identity = remote("hostname; cat /proc/cmdline; cat /proc/mtd").decode().splitlines()
    require(identity[:1] == [MACHINE + "-recov"] and len(identity) >= 3 and
            {"root=/dev/initrd", "c2a_boot=recovery"} <= set(identity[1].split()),
            "Wrong recovery system")
    layout = [line.split() for line in identity if line.startswith("mtd")]
    require(len(layout) == 3 and all(
        row == [f"mtd{i}:", f"{size:08x}", "00001000", f'"{name}"']
        for i, ((name, size), row) in enumerate(zip(PARTS.items(), layout))),
        "Unexpected flash layout")
    hashes = backup(remote, folder, now)
    print("Verified 16 MiB backup. Installed kernel:", hashes["kernel"])
    require(hashes["kernel"] != KERNEL, "Already installed. No write needed.")
    require(input("Keep boot0 and persist. Type INSTALL to write Beta 1 kernel: ") == "INSTALL",
            "Cancelled before write.")
    free = remote("df -k /tmp").splitlines()[-1].split()
    require(len(free) >= 4 and int(free[-3]) > 12288, "Insufficient RAM")
    remote("cat > /tmp/plus.c2aota", package)
    check_files(folder, hashes)
    verify_remote(remote, hashes)
    require(remote("sha256sum /tmp/plus.c2aota").split()[:1] == [PACKAGE.encode()],
            "RAM upload mismatch")
    print("Writing kernel. Keep USB connected and Mac awake.", flush=True)
    result = remote("carlinkit_otalib ota /tmp/plus.c2aota --keep-persist --staging")
    require(b"OTA: verified kernel" in result and b"OTA flash completed!" in result,
            "Incomplete OTA result")
    verify_remote(remote, {**hashes, "kernel": KERNEL})
    print("All partitions verified. Requesting reboot.", flush=True)
    remote("sync && { (sleep 2 && reboot) </dev/null >/dev/null 2>&1 & }")
    print("Check normal startup using step 6 of the guide.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tools", type=Path, default=Path.home() / "Downloads" / MACHINE / "tools")
    parser.add_argument("--check", action="store_true", help="Check local OTA only")
    args = parser.parse_args()
    package = Path(OTA).read_bytes()
    require(sha(package) == PACKAGE and sha(package[131072:].ljust(PARTS["kernel"], b"\xff")) == KERNEL,
            "Wrong Beta 1 package")
    print("CatPlay Plus 1.0 Beta 1 | OTA verified")
    if args.check:
        return
    require(sys.platform == "darwin", "This installer requires macOS.")
    os.umask(0o077)
    mode, port = device()
    print(f"USB port {port:08x}. Confirm LY6238, V821B, AIC8800D80, 16 MiB NOR, existing CatPlay.")
    require(input("Type LY6238 to continue: ") == "LY6238", "Cancelled.")
    if mode != RECOVERY:
        require(device() == (mode, port), "USB target changed")
        subprocess.run(["pipx", "run", "--python", "python3.12", "wizard.py", "--machine", MACHINE,
                        "--refresh" if mode == NORMAL else "--already-fel", "--no-flash"],
                       cwd=args.tools, check=True)
    for _ in range(30):
        iface = route()
        if iface and subprocess.run(["ipconfig", "getifaddr", iface], capture_output=True
                                    ).stdout.startswith(b"192.168.51."):
            break
        time.sleep(1)
    else:
        raise RuntimeError("No recovery interface")
    require(device() == (RECOVERY, port), "Recovery port mismatch")
    subprocess.run(["networksetup", "-listallhardwareports"], check=True)
    require(input(f"Confirm USB Ethernet to {HOST} by typing {iface}: ") == iface, "Cancelled.")
    root = Path.home() / "backups" / MACHINE
    root.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        def remote(cmd, data=b""):
            require(route() == iface and device() == (RECOVERY, port), "USB route or target changed")
            return subprocess.check_output([
                "ssh", "-T", "-oConnectTimeout=8", "-oBatchMode=yes", "-oHostKeyAlgorithms=+ssh-rsa",
                "-oStrictHostKeyChecking=accept-new", f"-oUserKnownHostsFile={tmp}/hosts",
                f"root@{HOST}", cmd], input=data)

        install(remote, root, package)


if __name__ == "__main__":
    try:
        main()
    except (RuntimeError, OSError, subprocess.CalledProcessError, EOFError, KeyboardInterrupt, ValueError) as exc:
        sys.exit(f"Stopped: {exc}. If recovery started, keep USB connected and consult Recovery.")
