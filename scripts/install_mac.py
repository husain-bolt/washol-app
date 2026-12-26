"""Pasang paket yang sudah diperiksa oleh postmac di satu lokasi di Mac."""

import ctypes
import os
import plistlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


BUILD = Path("src-tauri/target/release/bundle/macos/Washol.app")
APP_ID = "id.imangainer.washol.tauri"


def verify(app):
    if app.is_symlink() or not app.is_dir():
        raise ValueError(f"Lokasi aplikasi tidak aman untuk diganti: {app}")
    info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
    if info.get("CFBundleIdentifier") != APP_ID or info.get("CFBundleExecutable") != "Washol":
        raise ValueError(f"Identitas paket berbeda. Periksa {app} sebelum melanjutkan.")
    subprocess.run(["/usr/bin/codesign", "--verify", "--deep", "--strict", app], check=True)


def move(source, target, *, swap=False):
    # Darwin sys/stdio.h. Tukar dua paket secara atomik atau tolak tujuan yang sudah ada.
    rename = ctypes.CDLL(None, use_errno=True).renamex_np
    rename.argtypes = (ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint)
    rename_swap, rename_excl = 0x02, 0x04
    if rename(os.fsencode(source), os.fsencode(target), rename_swap if swap else rename_excl):
        raise OSError(ctypes.get_errno(), os.strerror(ctypes.get_errno()), str(target))


def install(build, system_apps, user_apps):
    target = system_apps / "Washol.app"
    legacy = user_apps / "Washol.app"
    for folder in (system_apps, user_apps):
        if os.path.lexists(folder / "Washol Tauri.app"):
            raise ValueError(f"Pindahkan prototipe Washol Tauri.app dari {folder} dahulu.")
    existing = [app for app in (target, legacy) if os.path.lexists(app)]
    if len(existing) > 1:
        raise ValueError(f"Ada dua paket. Periksa {target} dan {legacy} sebelum memasang.")
    if existing:
        verify(existing[0])

    with TemporaryDirectory(dir=system_apps, prefix=".washol-") as folder:
        staged = Path(folder) / target.name
        subprocess.run(["/usr/bin/ditto", build, staged], check=True)
        verify(staged)
        running = subprocess.check_output(["/bin/ps", "-axww", "-o", "comm="], text=True)
        if any(path.endswith("/Washol.app/Contents/MacOS/Washol") for path in running.splitlines()):
            raise ValueError("Pilih Keluar di panel Washol, lalu ulangi instalasi.")
        if existing == [legacy]:
            move(legacy, target)
        move(staged, target, swap=bool(existing))
    return target


if __name__ == "__main__":
    try:
        app = install(BUILD, Path("/Applications"), Path.home() / "Applications")
    except (OSError, ValueError, plistlib.InvalidFileException, subprocess.CalledProcessError) as error:
        sys.exit(f"Instalasi Washol gagal. {error}")
    print(f"Washol terpasang di {app}")
    subprocess.run(["/usr/bin/open", app], check=True)
