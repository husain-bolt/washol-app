"""Exercise the actual design generator against an isolated copy of the inputs."""

import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


HERE = Path(__file__).resolve().parent


class AgentTests(unittest.TestCase):
    def test_shared_instructions(self):
        root = HERE.parents[1]
        rules = (root / "AGENTS.md").read_text(encoding="utf-8")
        for name in ("design-system/washol/MASTER.md", "design-system/washol/identitas.html",
                     "docs/strategi-merek.md", "assets/README.md"):
            self.assertIn(f"]({name})", rules)
            self.assertTrue((root / name).is_file(), name)
        self.assertIn("npm run design:check", rules)
        for name, reference in (("CLAUDE.md", "@AGENTS.md"), ("GEMINI.md", "@./AGENTS.md"),
                                (".github/copilot-instructions.md", "](../AGENTS.md)")):
            self.assertIn(reference, (root / name).read_text(encoding="utf-8"), name)


class DesignTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        root = Path(temp.name)
        self.design = root / "design-system/washol"
        self.app = root
        self.design.mkdir(parents=True)
        (self.app / "src-tauri/src").mkdir(parents=True)
        (self.app / "public").mkdir()
        for name in ("assets/Fajar-v2/Washol-Hijau.svg", "assets/Fajar-v2/Washol-Putih.svg",
                     "assets/Washol/wordmark.svg", "src/main.tsx", "src/style.css",
                     "landing/index.html", "landing/style.css"):
            (self.app / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(HERE.parents[1] / name, self.app / name)
        for name in ("build-preview.py", "preview.template.html", "MASTER.md", "identitas.html"):
            shutil.copyfile(HERE / name, self.design / name)
        self.master = self.design / "MASTER.md"
        self.styles = self.app / "src/style.css"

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

    def test_logo(self):
        self.generate()
        for name, color in (("washol.svg", "#214A33"), ("washol-white.svg", "#FFFFFF")):
            web = self.app / "landing" / name
            logo = web.read_text(encoding="utf-8")
            self.assertEqual(logo, (self.app / "public" / name).read_text(encoding="utf-8"))
            self.assertEqual(set(re.findall(r"#[A-Fa-f0-9]{6}", logo)), {color})
            self.assertNotIn("<text", logo)
            self.assertEqual(re.findall(r'id="(.)"', logo), list("Washol"))
            web.write_text("stale", encoding="utf-8")
            self.assertIn(name, self.generate("--check", success=False))
            self.generate()
        self.generate("--check")

    def test_identity_violations(self):
        self.generate()
        cases = (
            ("src/main.tsx", "/washol-white.svg", "/washol.svg", "tema gelap"),
            ("src/main.tsx", "</picture>", "</picture>Washol", "tanpa teks tambahan"),
            ("landing/index.html", 'src="washol-white.svg"', 'src="logo.svg"', "Logo header"),
            ("landing/index.html", 'width="128"', 'width="98"', "Logo footer"),
            ("landing/index.html", 'alt="Washol"', 'alt=""', "Logo header"),
            ("landing/index.html", 'width="96"', 'width="80"', "Logo miniatur"),
            ("landing/style.css", "#214a33", "#333333", "--forest"),
            ("design-system/washol/identitas.html", "#deebcc", "#aabbcc", "--sage"),
            ("landing/logo.svg", "<svg", "<svg id='stale'", "logo.svg"),
            ("assets/Washol/wordmark.svg", 'id="W"', 'id="V"', "enam kurva"),
        )
        for name, before, after, message in cases:
            with self.subTest(name=name, change=before):
                path = self.app / name
                original = path.read_text(encoding="utf-8")
                self.assertIn(before, original)
                try:
                    path.write_text(original.replace(before, after, 1), encoding="utf-8")
                    self.assertIn(message, self.generate("--check", success=False))
                finally:
                    path.write_text(original, encoding="utf-8")
        self.generate("--check")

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
