"""Check the signed app, since Info.plist alone cannot enable Location Services."""

import plistlib
import subprocess
import sys
from pathlib import Path


app = Path("src-tauri/target/release/bundle/macos/Washol.app")
subprocess.run(["codesign", "--verify", "--deep", "--strict", app], check=True)
rights = plistlib.loads(subprocess.check_output(["codesign", "-d", "--entitlements", "-", "--xml", app]))
if rights.get("com.apple.security.personal-information.location") is not True:
    sys.exit("Tanda tangan aplikasi belum menyertakan hak akses lokasi.")

info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
if info.get("CFBundleIdentifier") != "id.imangainer.washol.tauri" or info.get("CFBundleDisplayName") != "Washol":
    sys.exit("Nama atau identitas Washol berubah. Periksa jalur pengaturan sebelum memperbarui aplikasi.")
if not info.get("NSLocationUsageDescription") or not info.get("NSLocationWhenInUseUsageDescription"):
    sys.exit("Penjelasan akses lokasi belum tersedia.")

binary = (app / "Contents/MacOS" / info["CFBundleExecutable"]).read_bytes()
if (b"DFRElementSetControlStripPresenceForIdentifier" in binary) != ("--local" in sys.argv):
    sys.exit("Integrasi Control Strip tidak sesuai dengan varian build.")
print("Tanda tangan, hak akses lokasi, dan varian Touch Bar sesuai.")
