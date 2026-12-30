"""Generate the offline preview and Tauri design tokens with Python 3.9+."""

import argparse
import re
import sys
import unicodedata
import xml.etree.ElementTree as ET
from html import escape
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urlsplit


HERE = Path(__file__).resolve().parent
INLINE = re.compile(r"`([^`]+)`|\*\*([^*]+)\*\*|\[([^\]]+)\]\(([^)\s]+)\)")
HEADING = re.compile(r"^(#{1,3}) (.+)$")
LIST_ITEM = re.compile(r"^(-|\d+\.) (.+)$")
HEX = re.compile(r"^#[0-9A-Fa-f]{6}$")
TOKEN = re.compile(r"^color\.([a-z]+(?:-[a-z]+)*)$")


def inline(source):
    result = []
    end = 0
    for match in INLINE.finditer(source):
        result.append(escape(source[end:match.start()]))
        code, bold, label, url = match.groups()
        if code:
            result.append(f"<code>{escape(code)}</code>")
        elif bold:
            result.append(f"<strong>{inline(bold)}</strong>")
        else:
            target = urlsplit(url)
            if target.scheme not in ("", "https") or (not target.scheme and target.netloc):
                raise ValueError(f"Tautan tidak didukung: {url}")
            result.append(f'<a href="{escape(url)}">{inline(label)}</a>')
        end = match.end()
    result.append(escape(source[end:]))
    return "".join(result)


def anchor(title):
    text = unicodedata.normalize("NFKD", title).encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")


def table_cells(line):
    return [cell.strip() for cell in line.strip("|").split("|")]


def render_table(lines, tokens):
    header, delimiter, *body = [table_cells(line) for line in lines]
    if len(delimiter) != len(header) or any(
        not re.fullmatch(r":?-{3,}:?", cell) for cell in delimiter
    ):
        raise ValueError(f"Pemisah tabel tidak valid: {lines[1]}")
    color_table = header == ["Token", "Terang", "Gelap", "Gunakan untuk"]
    cols = "".join(f'<th scope="col">{inline(cell)}</th>' for cell in header)
    rows = []
    for row in body:
        if len(row) != len(header):
            raise ValueError(f"Jumlah sel tidak sesuai dengan kolom: {row}")
        cells = [inline(cell) for cell in row]
        if color_table:
            name = TOKEN.fullmatch(row[0].strip("`"))
            colors = [row[index].strip("`") for index in (1, 2)]
            if not name or name[1] in tokens or not all(HEX.fullmatch(color) for color in colors):
                raise ValueError(f"Token warna tidak valid atau duplikat: {row}")
            tokens[name[1]] = colors
            for index, color in enumerate(colors, start=1):
                swatch = f'<span class="swatch" aria-hidden="true" style="background:{color}"></span>'
                cells[index] = swatch + cells[index]
        row_header, *values = cells
        data = "".join(f"<td>{cell}</td>" for cell in values)
        rows.append(f'<tr><th scope="row">{row_header}</th>{data}</tr>')
    return (
        '<div class="table-wrap"><table>'
        f'<thead><tr>{cols}</tr></thead><tbody>{"".join(rows)}</tbody></table></div>'
    )


def render_blocks(lines, tokens, used_ids):
    blocks = []
    index = 0
    while index < len(lines):
        line = lines[index]
        if not line:
            index += 1
        elif line.startswith("```"):
            end = lines.index("```", index + 1)
            code = escape("\n".join(lines[index + 1:end]))
            blocks.append(f"<pre><code>{code}</code></pre>")
            index = end + 1
        elif line.startswith("|"):
            end = index
            while end < len(lines) and lines[end].startswith("|"):
                end += 1
            blocks.append(render_table(lines[index:end], tokens))
            index = end
        elif heading := HEADING.fullmatch(line):
            marks, title = heading.groups()
            if marks != "###":
                raise ValueError(f"Heading di dalam bagian harus memakai H3: {line}")
            identifier = claim_id(title, used_ids)
            blocks.append(f'<h3 id="{identifier}" tabindex="-1">{inline(title)}</h3>')
            index += 1
        elif item := LIST_ITEM.fullmatch(line):
            tag = "ul" if item[1] == "-" else "ol"
            items = []
            while index < len(lines):
                item = LIST_ITEM.fullmatch(lines[index])
                if not item or (item[1] == "-") != (tag == "ul"):
                    break
                items.append(f"<li>{inline(item[2])}</li>")
                index += 1
            blocks.append(f'<{tag}>{"".join(items)}</{tag}>')
        else:
            paragraph = inline(line)
            index += 1
            while index < len(lines) and lines[index] and not (
                lines[index].startswith(("|", "```")) or HEADING.fullmatch(lines[index])
                or LIST_ITEM.fullmatch(lines[index])
            ):
                paragraph += " " + inline(lines[index])
                index += 1
            blocks.append(f"<p>{paragraph}</p>")
    return "\n".join(blocks)


def claim_id(title, used_ids):
    identifier = anchor(title)
    if not identifier or identifier in used_ids:
        raise ValueError(f"ID kosong atau duplikat: {title}")
    used_ids.add(identifier)
    return identifier


def render_theme(tokens):
    def declarations(column):
        return "; ".join(f"--{name}: {colors[column]}" for name, colors in tokens.items())

    dark = declarations(1)
    return (
        f":root {{ color-scheme: light; {declarations(0)}; }}\n"
        f"    :root[data-theme=dark] {{ color-scheme: dark; {dark}; }}\n"
        "    @media (prefers-color-scheme: dark) {\n"
        f"      :root:not([data-theme=light]) {{ color-scheme: dark; {dark}; }}\n"
        "    }"
    )


def split_sections(markdown):
    sections = [[]]
    fenced = False
    for line in markdown.splitlines():
        if line.startswith("```"):
            fenced = not fenced
        if line.startswith("## ") and not fenced:
            sections.append([line[3:]])
        else:
            sections[-1].append(line)
    if fenced:
        raise ValueError("Blok kode belum ditutup.")
    return sections


def dimensions(markdown):
    values = {}
    weights = {"Regular": 400, "Medium": 500, "Semibold": 600, "Bold": 700}
    for line in markdown.splitlines():
        if not line.startswith("| `"):
            continue
        keys, raw, *rest = table_cells(line)
        if keys.startswith("`type."):
            key = keys.strip("`").replace(".", "-")
            size, height = map(int, raw.split(" / "))
            if key in values or min(size, height) <= 0:
                raise ValueError(f"Token tipografi tidak valid atau duplikat: {keys}")
            values[key] = size
            values[key + "-line"] = height
            values[key + "-weight"] = weights[rest[-1].split(",")[0].split()[0].rstrip(".")]
        elif keys.startswith(tuple("`" + prefix + "." for prefix in (
            "radius", "space", "border", "motion", "panel", "indicator",
            "icon", "row", "control", "feedback"
        ))):
            names = [k.strip("`").replace(".", "-") for k in keys.split(", ")]
            numbers = raw.split(", ")
            if len(names) != len(numbers):
                raise ValueError(f"Jumlah token dan nilai berbeda: {keys}")
            for name, value in zip(names, numbers):
                unit = " ms" if name.startswith("motion-") else "%" if name.startswith("feedback-") else ""
                if name in values or not re.fullmatch(r"[1-9]\d*" + unit, value):
                    raise ValueError(f"Nilai atau nama token tidak valid: {name} {value}")
                values[name] = int(value.removesuffix(unit))
    return values


def verify_contrast(tokens):
    def lightness(color):
        rgb = [int(color[i:i+2], 16)/255 for i in (1, 3, 5)]
        linear = [v/12.92 if v <= .04045 else ((v+.055)/1.055)**2.4 for v in rgb]
        return sum(v*w for v, w in zip(linear, (.2126, .7152, .0722)))

    pairs = [(fg, bg, 4.5) for bg in ("canvas", "surface") for fg in ("muted", "text", "brand")]
    pairs += [("wordmark", "canvas", 4.5), ("schedule", "canvas", 4.5), ("schedule", "brand-soft", 4.5)]
    pairs += [(fg, bg, 3) for bg in ("canvas", "surface") for fg in ("outline", "focus")]
    pairs += [("on-"+bg, bg, 4.5) for bg in ("indicator", "brand", "brand-soft", "warning", "danger")]
    pairs += [(fg, fg+"-soft", 4.5) for fg in ("warning", "danger")]
    for fg, bg, minimum in pairs:
        for i in (0, 1):
            lo, hi = sorted(lightness(tokens[k][i]) for k in (fg, bg))
            ratio = (hi+.05)/(lo+.05)
            if ratio < minimum:
                raise ValueError(f"Kontras {fg}/{bg} {ratio:.2f} di bawah {minimum}")


def render_sizes(values):
    lines = []
    for key, v in values.items():
        if key.startswith("type-"):
            if key.endswith("-line"):
                value = f"{v/values[key[:-5]]:.6g}"
            elif key.endswith("-weight"):
                value = str(v)
            else:
                value = f"{v/16:g}rem"
        elif key.startswith("motion-"):
            value = f"{v}ms"
        elif key.startswith("feedback-"):
            value = f"{v}%"
        else:
            value = f"{v}px"
        lines.append(f"  --{key}: {value};")
    return ":root {\n" + "\n".join(lines) + "\n}"


def render_header(tokens, values):
    lines = ["// Dibuat dari MASTER.md dengan build-preview.py.", "#pragma once"]
    for key, pair in tokens.items():
        for mode, color in zip(("LIGHT", "DARK"), pair):
            name = key.upper().replace("-", "_")
            lines.append(f"#define W_{name}_{mode} 0x{color[1:]}")
    for key, value in values.items():
        lines.append(f"#define W_{key.upper().replace('-', '_')} {value}")
    return "\n".join(lines) + "\n"


def logos(app, colors):
    """Compose the same outlined logo for the two independently served sites."""
    assets = app / "assets/Fajar-v2"
    for source, copies in (
        ("Washol-Hijau.svg", ("public/logo.svg", "landing/logo.svg")),
        ("Washol-Putih.svg", ("public/logo-light.svg",)),
    ):
        for copy in copies:
            yield app / copy, (assets / source).read_text(encoding="utf-8")
    symbol = ET.parse(assets / "Washol-Hijau.svg").getroot()
    letters = ET.parse(app / "assets/Washol/wordmark.svg").getroot()
    if symbol.get("viewBox") != "0 0 256 256" or letters.get("viewBox") != "0 0 720 168":
        raise ValueError("Periksa ukuran simbol atau huruf Washol sebelum menyusun logo.")
    ET.register_namespace("", "http://www.w3.org/2000/svg")
    svg = ET.Element("svg", viewBox="0 0 1024 256")
    ET.SubElement(svg, "title").text = "Washol"
    svg.extend(symbol)
    group = ET.SubElement(svg, "g", transform="translate(294 44)")
    group.extend(letters.findall("{*}path"))
    if [path.get("id") for path in group] != list("Washol") or any(
        not path.get("d", "").strip() for path in group
    ):
        raise ValueError("wordmark.svg harus memuat enam kurva huruf Washol.")
    ET.indent(svg)
    for name, color in zip(("washol.svg", "washol-white.svg"), colors):
        group.set("fill", color)
        for path in symbol:
            for key in ("fill", "stroke"):
                if path.get(key) not in (None, "none"):
                    path.set(key, color)
        content = ET.tostring(svg, encoding="unicode") + "\n"
        for folder in ("public", "landing"):
            yield app / folder / name, content


class BrandMarkup(HTMLParser):
    """Inspect the static logo slots only. Ordinary mentions of Washol are text."""

    def __init__(self):
        super().__init__()
        self.section = None
        self.slot = None
        self.images = {}
        self.dark = []

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        classes = attrs.get("class", "").split()
        if tag in ("header", "footer"):
            self.section = tag
        if tag == "a" and "logo" in classes:
            self.slot = self.section
        if tag == "h1" and self.section == "header":
            self.slot = "panel"
        if tag == "source" and self.slot == "panel":
            self.dark.append((attrs.get("media"), attrs.get("srcset")))
        if tag == "img":
            slot = "miniatur" if "panel-identity" in classes else self.slot
            if slot:
                self.images.setdefault(slot, []).append(
                    tuple(attrs.get(k) for k in ("src", "width", "height", "alt"))
                )

    def handle_data(self, data):
        if self.slot and data.strip():
            raise ValueError(f"Logo {self.slot} harus memakai SVG utuh tanpa teks tambahan.")

    def handle_endtag(self, tag):
        if tag in ("a", "h1"):
            self.slot = None
        if tag in ("header", "footer"):
            self.section = None

    def require(self, slot, src, height, alt="Washol"):
        expected = (src, str(height * 4), str(height), alt)
        if self.images.get(slot) != [expected]:
            raise ValueError(f'Logo {slot} harus memakai {src} {height * 4}×{height}, alt="{alt}".')


def check_identity(app, tokens, values):
    panel = BrandMarkup()
    # Only the header is static JSX. The rest includes expressions and components.
    source = (app / "src/main.tsx").read_text(encoding="utf-8")
    header = re.search(r"<header\b.*?</header>", source, re.S)
    panel.feed(header[0] if header else "")
    panel.require("panel", "/washol.svg", 30)
    if values["icon-logo"] != 30 or panel.dark != [("(prefers-color-scheme: dark)", "/washol-white.svg")]:
        raise ValueError("Panel harus memakai icon.logo 30 dan washol-white.svg pada tema gelap.")

    web = BrandMarkup()
    web.feed((app / "landing/index.html").read_text(encoding="utf-8"))
    web.require("header", "washol-white.svg", 36)
    web.require("footer", "washol.svg", 32)
    web.require("miniatur", "washol.svg", 24, alt="")

    for path, keys in (
        (app / "landing/style.css", ("forest", "cream", "sage")),
        (HERE / "identitas.html", ("ink", "paper", "sage")),
    ):
        css = path.read_text(encoding="utf-8")
        colors = dict(re.findall(r"--([\w-]+)\s*:\s*(#[0-9a-fA-F]+)\s*(?=[;}])", css))
        for key, token in zip(keys, ("wordmark", "canvas", "brand-soft")):
            if colors.get(key, "").upper() != tokens[token][0].upper():
                raise ValueError(f"{path.name} --{key} harus sesuai color.{token} terang.")


def urban_page(app, variant="urban"):
    """Build each offline urban scene around the same copy, demo and downloads."""
    page = (app / "landing/index.html").read_text(encoding="utf-8")
    for source, target in (
        ("<!doctype html>", "<!doctype html>\n<!-- Sumber konten di index.html. Buat ulang dengan npm run design. -->"),
        ('<link rel="stylesheet" href="style.css">', f'<link rel="stylesheet" href="style.css">\n  <link rel="stylesheet" href="{variant}.css">'),
        ('<script defer src="hero.js"></script>', f'<script defer src="{variant}.js"></script>'),
    ):
        if page.count(source) != 1:
            raise ValueError(f"Periksa penanda landing/index.html untuk versi urban: {source}")
        page = page.replace(source, target)
    if variant in ("urban-2d", "jeda"):
        art = (app / "landing/illustrations.html").read_text(encoding="utf-8")
        parts = dict(re.findall(r'<template id="([a-z-]+)">(.*?)</template>', art, re.S))
        # Keep the original headings, links and product illustration in one place.
        before, opening = page.split('  <div class="hero-backdrop"', 1)
        _, intro = opening.split('  <div class="section-wrap hero-intro">', 1)
        intro, product = intro.split('  <div class="section-wrap hero-showcase">', 1)
        product, after = product.split('</section>', 1)
        scene = parts["scene" if variant == "urban-2d" else "jeda"]
        scene = scene.replace("<!-- intro -->", intro).replace("<!-- product -->", product)
        page = before + scene + "</section>" + after
        page = page.replace('src="washol-white.svg"', 'src="washol.svg"', 1)
        page = page.replace('src="washol.svg" width="128"', 'src="washol-white.svg" width="128"')
        page = page.replace("</nav>", "</nav>" + parts["motion"], 1)
    if variant == "jeda":
        marker = '<div class="story-image" aria-hidden="true"></div>\n  <div class="section-wrap story-grid">'
        if marker not in page:
            raise ValueError("Periksa penanda cerita di landing/index.html")
        page = page.replace(marker, '<div class="section-wrap story-grid">' + parts["workspace"], 1)
    if variant == "urban-2d":
        for marker, slot in (
            ('<div class="feature-copy">', 'demo'),
            ('<div class="story-image" aria-hidden="true"></div>', 'story'),
            ('<article class="platform-option" data-reveal>', 'devices'),
            ('<footer class="site-footer">', 'night'),
        ):
            if marker not in page:
                raise ValueError(f"Penanda ilustrasi tidak ditemukan: {marker}")
            page = page.replace(marker, marker + parts[slot])
    return page


def build():
    markdown = (HERE / "MASTER.md").read_text(encoding="utf-8")
    template = (HERE / "preview.template.html").read_text(encoding="utf-8")
    intro, *sections = split_sections(markdown)
    title, version, *description = [line for line in intro if line]
    if not title.startswith("# ") or not re.fullmatch(r"Versi \d+\.\d+\.\d+", version):
        raise ValueError("Gunakan H1, baris versi, lalu paragraf pengantar.")
    tokens = {}
    used_ids = {"atas", "isi", "tema", "contoh-jadwal"}
    contents = []
    links = []
    for heading, *lines in sections:
        identifier = claim_id(heading, used_ids)
        links.append(f'<li><a href="#{identifier}">{inline(heading)}</a></li>')
        body = render_blocks(lines, tokens, used_ids)
        contents.append(
            f'<section aria-labelledby="{identifier}"><h2 id="{identifier}" tabindex="-1">'
            f"{inline(heading)}</h2>\n"
            f"{body}\n</section>"
        )
    if not tokens or not contents:
        raise ValueError("Master harus berisi bagian H2 dan tabel token warna.")
    app = HERE.parents[1]
    values = dimensions(markdown)
    verify_contrast(tokens)
    check_identity(app, tokens, values)
    theme = render_theme(tokens) + "\n" + render_sizes(values)
    styles = (app / "src/style.css").read_text(encoding="utf-8")
    missing = set(re.findall(r"var\(--([a-z0-9-]+)\)", template + styles)) - tokens.keys() - values.keys()
    if missing:
        raise ValueError(f"Token CSS tidak tersedia: {', '.join(sorted(missing))}")
    replacements = {
        "/* THEME_TOKENS */": theme,
        "<!-- TOC -->": "\n".join(links),
        "<!-- VERSION -->": escape(version),
        "<!-- INTRO -->": f'<h1>{inline(title[2:])}</h1><p>{inline(" ".join(description))}</p>',
        "<!-- CONTENT -->": "\n".join(contents),
    }
    for marker, content in replacements.items():
        if template.count(marker) != 1:
            raise ValueError(f"Penanda template harus muncul satu kali: {marker}")
        template = template.replace(marker, content)
    preview = template.replace("<!doctype html>", "<!doctype html>\n<!-- Dibuat dari MASTER.md dengan build-preview.py. -->", 1)

    return {
        **dict(logos(app, tokens["wordmark"])),
        app / "landing/urban.html": urban_page(app),
        app / "landing/urban-2d.html": urban_page(app, "urban-2d"),
        app / "landing/jeda.html": urban_page(app, "jeda"),
        HERE / "preview.html": preview,
        app / "src/tokens.css": "/* Dibuat dari MASTER.md dengan build-preview.py. */\n" + theme + "\n",
        app / "src-tauri/src/tokens.h": render_header(tokens, values),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Periksa pratinjau dan token aplikasi.")
    args = parser.parse_args()
    stale = []
    for output, content in build().items():
        if not output.is_file() or output.read_text(encoding="utf-8") != content:
            if args.check:
                stale.append(str(output.relative_to(HERE.parents[1])))
            else:
                output.write_text(content, encoding="utf-8")
    if stale:
        sys.exit(", ".join(stale) + " belum sinkron. Jalankan npm run design dari direktori utama proyek.")
    print("Logo, pratinjau, token Tauri dan kontras sesuai MASTER.md.")


if __name__ == "__main__":
    main()
