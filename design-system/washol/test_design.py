"""Exercise the actual design generator against an isolated copy of the inputs."""

import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


HERE = Path(__file__).resolve().parent


class DesignTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        root = Path(temp.name)
        self.design = root / "design-system/washol"
        self.app = root / "washol-tauri"
        self.design.mkdir(parents=True)
        (self.app / "src").mkdir(parents=True)
        (self.app / "src-tauri/src").mkdir(parents=True)
        for name in ("build-preview.py", "preview.template.html", "MASTER.md"):
            shutil.copyfile(HERE / name, self.design / name)
        self.master = self.design / "MASTER.md"
        self.styles = self.app / "src/style.css"
        shutil.copyfile(HERE.parents[1] / "washol-tauri/src/style.css", self.styles)

    def generate(self, *args, success=True):
        result = subprocess.run(
            [sys.executable, "-X", "utf8", str(self.design / "build-preview.py"), *args],
            capture_output=True, encoding="utf-8",
        )
        self.assertEqual(result.returncode == 0, success, result.stderr)
        return result.stderr

    def test_sync(self):
        self.generate()
        self.generate("--check")
        source = self.master.read_text(encoding="utf-8")
        match = re.search(r"`radius.panel` \| [\d, ]+, (\d+) \|", source)
        radius = int(match[1]) + 1
        self.master.write_text(source[:match.start(1)] + str(radius) + source[match.end(1):], encoding="utf-8")
        stale = self.generate("--check", success=False)
        for name in ("preview.html", "tokens.css", "tokens.h"):
            self.assertIn(name, stale)
        self.generate()
        self.generate("--check")
        for output in (self.design / "preview.html", self.app / "src/tokens.css"):
            self.assertIn(f"--radius-panel: {radius}px", output.read_text(encoding="utf-8"))
        header = self.app / "src-tauri/src/tokens.h"
        self.assertIn(f"#define W_RADIUS_PANEL {radius}", header.read_text(encoding="utf-8"))

    def test_missing_token(self):
        with self.styles.open("a", encoding="utf-8") as css:
            css.write("\nmain {color: var(--missing-token)}")
        self.assertIn("missing-token", self.generate("--check", success=False))

    def test_low_contrast(self):
        source = self.master.read_text(encoding="utf-8")
        canvas = re.search(r"`color.canvas` \| (`#\w+`)", source)[1]
        source = re.sub(r"(`color.text` \| )`#\w+`", r"\1" + canvas, source)
        self.master.write_text(source, encoding="utf-8")
        self.assertIn("Kontras text/canvas", self.generate("--check", success=False))


if __name__ == "__main__":
    unittest.main()
