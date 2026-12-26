import json
import unittest
from copy import deepcopy
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import sync_sihat as sync


REGIONS = {3171: "Kota Administrasi Jakarta Pusat", 3273: "Kota Bandung"}


def response():
    return {
        "status": "ok",
        "sumber": "Ditjen Bimas Islam, Kementerian Agama RI",
        "wilayah": {"kode": 3273, "nama": "Kota Bandung", "tingkat": "kabupaten", "zona_waktu": "UTC+7"},
        "data": [{"tanggal_masehi": "2026-12-21", "subuh": "04:08", "zuhur": "11:51",
                  "ashar": "15:17", "maghrib": "18:11", "isya": "19:22"}],
    }


class SyncTests(unittest.TestCase):
    @patch("sync_sihat.fetch", side_effect=AssertionError("Tidak boleh mengakses jaringan"))
    def test_offline_import_writes_only_validated_district(self, _fetch):
        # Example from the SIHAT API documentation. Keep it out of the app bundle.
        name = "Kota Administrasi Jakarta Pusat"
        payload = response()
        payload["wilayah"].update(kode=3171, nama=name)
        payload["data"] = [{"tanggal_masehi": "2026-10-01", "subuh": "04:21", "zuhur": "11:44",
                            "ashar": "14:52", "maghrib": "17:47", "isya": "18:56"}]
        with TemporaryDirectory() as folder:
            cache = Path(folder) / "cache.json"
            cache.write_text("{}")
            regions = Path(folder) / "regions.json"
            regions.write_text(json.dumps({
                "status": "ok", "sumber": payload["sumber"],
                "data": [{"kode": 3171, "nama": name, "kode_provinsi": 31}],
            }))
            month = Path(folder) / "month.json"
            month.write_text(json.dumps(payload))
            args = ["sync_sihat", "--kode", "3171", "--bulan", "2026-10",
                    "--wilayah", str(regions), "--file", str(month)]
            with patch.object(sync, "CACHE", cache), patch("sys.argv", args):
                sync.main()
                expected = {"wilayah": {"3171": name}, "jadwal": {name: {
                    "kode": 3171, "zona_waktu": "UTC+7",
                    "data": {"2026-10-01": ["04:21", "11:44", "14:52", "17:47", "18:56"]},
                }}}
                self.assertEqual(json.loads(cache.read_text()), expected)
                payload["wilayah"]["nama"] = "Kota Administrasi Jakarta Utara"
                month.write_text(json.dumps(payload))
                with self.assertRaises(ValueError):
                    sync.main()
                self.assertEqual(json.loads(cache.read_text()), expected)

    def test_merge_keeps_prior_dates_and_only_schedule_fields(self):
        cache = {}
        first = response()
        first["extra"] = "not-for-release"
        sync.merge(cache, first, 3273, 2026, 12, REGIONS)
        second = response()
        second["data"][0]["tanggal_masehi"] = "2026-12-22"
        sync.merge(cache, second, 3273, 2026, 12, REGIONS)
        days = cache["jadwal"]["Kota Bandung"]["data"]
        self.assertEqual(len(days), 2)
        self.assertEqual(days["2026-12-21"], ["04:08", "11:51", "15:17", "18:11", "19:22"])
        self.assertNotIn("not-for-release", json.dumps(cache))

    def test_invalid_payload_never_replaces_cache(self):
        cache = {}
        sync.merge(cache, response(), 3273, 2026, 12, REGIONS)
        before = deepcopy(cache)
        for bad in [
            {"status": "error"}, {"sumber": "Tirto"}, {"data": []},
            {"data": response()["data"] * 2},
            {"wilayah": dict(response()["wilayah"], kode=3274)},
            {"wilayah": dict(response()["wilayah"], nama="Kabupaten Bandung")},
            {"wilayah": dict(response()["wilayah"], zona_waktu="UTC+9")},
            *[{"data": [dict(response()["data"][0], **row)]} for row in
              [{"subuh": "24:01"}, {"ashar": "19:22"}, {"tanggal_masehi": "2027-12-21"}]],
        ]:
            with self.assertRaises(ValueError):
                sync.merge(cache, {**response(), **bad}, 3273, 2026, 12, REGIONS)
            self.assertEqual(before, cache)

    def test_first_import_checks_directory(self):
        invalid = response()
        invalid["wilayah"]["kode"] = 3171
        with self.assertRaises(ValueError):
            sync.merge({}, invalid, 3171, 2026, 12, REGIONS)
        self.assertEqual(sync.directory({
            "status": "ok", "sumber": response()["sumber"],
            "data": [{"kode": 3273, "nama": "KOTA BANDUNG", "kode_provinsi": 32}],
        }), {3273: "Kota Bandung"})

    def test_one_missing_isya_does_not_discard_other_dates(self):
        payload = response()
        payload["wilayah"]["nama"] = "KOTA BANDUNG"
        payload["data"].append(dict(payload["data"][0], tanggal_masehi="2026-12-22"))
        del payload["data"][1]["isya"]
        self.assertEqual(sync.merge({}, payload, 3273, 2026, 12, REGIONS), ("Kota Bandung", 1))

    @patch.dict("os.environ", {}, clear=True)
    def test_no_token_no_request(self):
        with self.assertRaisesRegex(ValueError, "SIHAT_TOKEN"):
            sync.fetch("wilayah/kabupaten")


if __name__ == "__main__":
    unittest.main()
