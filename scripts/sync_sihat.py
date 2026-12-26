"""Prepare an offline Washol schedule from approved SIHAT monthly responses."""
import argparse
import calendar
import datetime
import json
import os
from pathlib import Path
import re
import sys
from urllib.parse import urlencode
from urllib.request import build_opener, HTTPRedirectHandler, Request

BASE = "https://sihat.kemenag.go.id/api/v1/public/"
CACHE = Path(__file__).resolve().parents[1] / "src-tauri/data/sihat.json"
FIELDS = ("subuh", "zuhur", "ashar", "maghrib", "isya")


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, *args):
        return None  # Never forward the bearer token.


def fetch(route, **query):
    token = os.environ.get("SIHAT_TOKEN", "").strip()
    if not token or not token.isascii() or not token.isprintable():
        raise ValueError("SIHAT_TOKEN belum tersedia. Gunakan token yang disetujui Kemenag.")
    request = Request(BASE + route + "?" + urlencode(query),
                      headers={"Authorization": "Bearer " + token, "Accept": "application/json"})
    with build_opener(NoRedirect()).open(request, timeout=25) as reply:
        return json.load(reply)


def validate(payload, code, year, month):
    region = payload["wilayah"]
    if (payload["status"] != "ok" or payload["sumber"] != "Ditjen Bimas Islam, Kementerian Agama RI"
            or region["tingkat"] != "kabupaten" or region["kode"] != code
            or not 1000 <= code <= 9999 or region["zona_waktu"] not in ("UTC+7", "UTC+8", "UTC+9")
            or not region["nama"].strip()):
        raise ValueError("Status, sumber, wilayah atau zona SIHAT tidak cocok.")
    days = {}
    seen = set()
    for row in payload["data"]:
        key = row["tanggal_masehi"]
        date = datetime.date.fromisoformat(key)
        if (date.year, date.month) != (year, month) or key != date.isoformat() or key in seen:
            raise ValueError("Tanggal salah atau berulang.")
        seen.add(key)
        times = [row.get(field) for field in FIELDS]
        if not all(isinstance(t, str) and re.fullmatch(r"(?:[01][0-9]|2[0-3]):[0-5][0-9]", t) for t in times):
            continue
        if times != sorted(set(times)):
            continue
        days[key] = times
    if not days:
        raise ValueError("Jadwal kosong.")
    for key in sorted(seen - days.keys()):
        print(f"{key} diabaikan karena jadwal tidak lengkap atau tidak valid.", file=sys.stderr)
    return region, days


def directory(response):
    if response["status"] != "ok" or response["sumber"] != "Ditjen Bimas Islam, Kementerian Agama RI":
        raise ValueError("Daftar wilayah bukan dari SIHAT.")
    result = {}
    for row in response["data"]:
        code = row["kode"]
        name = " ".join(row["nama"].split()).title()
        if (type(code) is not int or not 1000 <= code <= 9999 or code in result
                or row["kode_provinsi"] != code // 100 or not name):
            raise ValueError("Kode atau nama pada daftar wilayah tidak valid.")
        result[code] = name
    return result


def merge(cache, payload, code, year, month, regions):
    region, days = validate(payload, code, year, month)
    name = regions.get(code)
    if (not name or name.casefold() != " ".join(region["nama"].split()).casefold()
            or not name.startswith(("Kota ", "Kabupaten "))
            or list(regions.values()).count(name) != 1):
        raise ValueError("Kode dan nama wilayah tidak cocok atau ambigu di daftar SIHAT.")
    catalogue = cache.setdefault("wilayah", {})
    schedules = cache.setdefault("jadwal", {})
    if catalogue.get(str(code), name) != name or any(k != name and v["kode"] == code for k, v in schedules.items()):
        raise ValueError("Kode wilayah sudah dipakai nama lain.")
    record = schedules.setdefault(name, {"kode": code, "zona_waktu": region["zona_waktu"], "data": {}})
    if record["kode"] != code or record["zona_waktu"] != region["zona_waktu"]:
        raise ValueError("Identitas wilayah berubah. Periksa kembali.")
    catalogue[str(code)] = name
    record["data"].update(days)
    return name, len(days)


def read_regions(path):
    if path:
        return directory(json.loads(path.read_text(encoding="utf-8")))
    month = datetime.date.today().strftime("%Y-%m")
    local = CACHE.parent.parent / "target" / f"sihat-wilayah-{month}.json"
    if local.is_file():
        return directory(json.loads(local.read_text(encoding="utf-8")))
    response = fetch("wilayah/kabupaten")
    regions = directory(response)
    local.parent.mkdir(parents=True, exist_ok=True)
    local.write_text(json.dumps(response), encoding="utf-8")
    return regions


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", action="store_true", help="Tampilkan kode kabupaten/kota dari SIHAT")
    parser.add_argument("--kode", type=int, help="Kode wilayah SIHAT empat digit")
    parser.add_argument("--bulan", help="YYYY-MM")
    parser.add_argument("--file", type=Path, help="Balasan JSON bulanan asli dari SIHAT")
    parser.add_argument("--wilayah", type=Path, help="Balasan JSON wilayah/kabupaten asli dari SIHAT")
    args = parser.parse_args()
    if not args.list and (not args.kode or not 1000 <= args.kode <= 9999 or not args.bulan):
        parser.error("Sertakan --kode dan --bulan.")
    regions = read_regions(args.wilayah)
    if args.list:
        for code, name in regions.items():
            print(code, name)
        return
    date = datetime.date.fromisoformat(args.bulan + "-01")
    if args.file:
        payload = json.loads(args.file.read_text(encoding="utf-8"))
    else:
        payload = fetch("jadwal-salat/bulanan", wilayah=args.kode, tahun=date.year, bulan=date.month)
    cache = json.loads(CACHE.read_text(encoding="utf-8"))
    name, count = merge(cache, payload, args.kode, date.year, date.month, regions)
    tmp = CACHE.with_suffix(".tmp")
    tmp.write_text(json.dumps(cache, ensure_ascii=False, sort_keys=True, indent=2) + "\n", encoding="utf-8")
    tmp.replace(CACHE)
    print(f"{name} · {args.bulan} · {count}/{calendar.monthrange(date.year, date.month)[1]} hari diperbarui")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, KeyError, TypeError, AttributeError) as exc:
        sys.exit(f"Sinkronisasi gagal ({type(exc).__name__}). Paket lama dipertahankan. {exc}")
