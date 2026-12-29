"""Exercise the installer without USB, SSH or real firmware."""
import runpy
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

wizard = runpy.run_path(str(Path(__file__).with_name("wizard-plus.py")))


class Installation(unittest.TestCase):
    def simulate(self, fault=None):
        parts = wizard["PARTS"]
        state = [wizard["sha"](bytes(size)) for size in parts.values()]
        self.calls = []
        Path(".codex-tmp").mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=".codex-tmp") as tmp:
            root = Path(tmp)

            def remote(cmd, data=None):
                self.calls.append(cmd)
                if cmd.startswith("hostname"):
                    return ("v821b-aic8800d80-recov\nroot=/dev/initrd c2a_boot=recovery\n" +
                            "".join(f'mtd{i}: {size:08x} 00001000 "{name}"\n'
                                    for i, (name, size) in enumerate(parts.items()))).encode()
                if cmd.startswith("cat /dev"):
                    return bytes(list(parts.values())[int(cmd[-3])])
                if cmd.startswith("sha256sum /dev"):
                    return state[int(cmd[-3])].encode()
                if cmd.startswith("df"):
                    return b"tmpfs 24436 8 24428 0% /tmp"
                if cmd.startswith("cat >"):
                    if fault == "backup":
                        next(root.glob("*/persist.bin")).write_bytes(b"bad")
                    return b""
                if cmd.startswith("sha256sum /tmp"):
                    return wizard["PACKAGE"].encode()
                if cmd.startswith("carlinkit_otalib"):
                    if fault != "kernel":
                        state[1] = wizard["KERNEL"]
                    return b"OTA: verified kernel\nOTA flash completed!"
                self.assertTrue(cmd.startswith("sync &&"))
                return b""

            with patch("builtins.input", return_value="INSTALL"):
                wizard["install"](remote, root, b"test")

    def test_success(self):
        self.simulate()
        self.assertIn("reboot", self.calls[-1])

    def test_bad_backup(self):
        with self.assertRaisesRegex(RuntimeError, "Bad backup"):
            self.simulate("backup")
        self.assertFalse(any("otalib" in cmd for cmd in self.calls))

    def test_wrong_kernel(self):
        with self.assertRaisesRegex(RuntimeError, "kernel hash mismatch"):
            self.simulate("kernel")
        self.assertFalse(any("reboot" in cmd for cmd in self.calls))
