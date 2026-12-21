"""Generate the offline preview and Tauri design tokens with Python 3.9+."""

import argparse
import re
import sys
import unicodedata
from html import escape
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
    app = HERE.parents[1] / "washol-tauri"
    values = dimensions(markdown)
    verify_contrast(tokens)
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
                stale.append(output.name)
            else:
                output.write_text(content, encoding="utf-8")
    if stale:
        sys.exit(", ".join(stale) + " belum sinkron. Jalankan npm run design dari washol-tauri.")
    print("Pratinjau, token Tauri dan kontras sesuai MASTER.md.")


if __name__ == "__main__":
    main()
