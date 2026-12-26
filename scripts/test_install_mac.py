"""Uji dengan paket hasil npm run mac atau npm run mac:local."""

import plistlib
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import install_mac as mac


class InstallMacTests(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.system = Path(temp.name) / "Applications"
        self.user = Path(temp.name) / "Home/Applications"
        self.system.mkdir()
        self.user.mkdir(parents=True)
        self.target = self.system / "Washol.app"
        self.legacy = self.user / "Washol.app"
        processes = patch("install_mac.subprocess.check_output", return_value="")
        self.ps = processes.start()
        self.addCleanup(processes.stop)

    def install(self):
        return mac.install(mac.BUILD, self.system, self.user)

    def test_install_and_update(self):
        self.assertEqual(self.install(), self.target)
        original = self.target.stat().st_ino
        self.install()
        self.assertNotEqual(self.target.stat().st_ino, original)
        mac.verify(self.target)
        self.assertEqual(list(self.system.iterdir()), [self.target])
        self.assertFalse(self.legacy.exists())

    def test_migrate(self):
        self.install().rename(self.legacy)
        self.install()
        mac.verify(self.target)
        self.assertFalse(self.legacy.exists())

    def test_conflict(self):
        self.install()
        self.legacy.mkdir()
        with self.assertRaisesRegex(ValueError, "dua paket"):
            self.install()
        self.assertTrue(self.legacy.exists())
        mac.verify(self.target)

    def test_running(self):
        self.ps.return_value = f"{self.legacy}/Contents/MacOS/Washol\n"
        with self.assertRaisesRegex(ValueError, "Keluar"):
            self.install()
        self.assertEqual(list(self.system.iterdir()), [])

    def test_wrong_identity(self):
        info = self.target / "Contents/Info.plist"
        info.parent.mkdir(parents=True)
        data = plistlib.dumps({"CFBundleIdentifier": "id.imangainer.WaktuSalat"})
        info.write_bytes(data)
        with self.assertRaisesRegex(ValueError, "Identitas"):
            self.install()
        self.assertEqual(info.read_bytes(), data)

    def test_symlink(self):
        self.target.symlink_to(mac.BUILD.resolve())
        with self.assertRaisesRegex(ValueError, "tidak aman"):
            self.install()
        self.assertTrue(self.target.is_symlink())

    def test_incomplete_build_leaves_installation_intact(self):
        original = self.install().stat().st_ino
        broken = self.system.parent / "broken.app"
        broken.mkdir()
        with self.assertRaises(FileNotFoundError):
            mac.install(broken, self.system, self.user)
        self.assertEqual(self.target.stat().st_ino, original)
        self.assertEqual(list(self.system.iterdir()), [self.target])
        mac.verify(self.target)


if __name__ == "__main__":
    unittest.main()
