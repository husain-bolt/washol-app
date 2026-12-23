// Monthly data is provisioned by scripts/sync_sihat.py, never by a client token.
use crate::schedule::{city, Place, Prayer, CITIES, NAMES};
use chrono::{NaiveDate, NaiveTime, Offset, TimeZone};
use chrono_tz::Tz;
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

const BUNDLE: &str = include_str!("../data/sihat.json");
pub static SCHEDULES: LazyLock<Schedules> =
    LazyLock::new(|| serde_json::from_str(BUNDLE).unwrap_or_default());

#[derive(Deserialize)]
struct Region {
    kode: u16,
    zona_waktu: String,
    data: HashMap<String, Vec<String>>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Schedules {
    wilayah: HashMap<u16, String>,
    jadwal: HashMap<String, Region>,
}

pub fn region_name(city: &str) -> String {
    match city {
        "Jakarta Pusat" => "Kota Administrasi Jakarta Pusat".into(),
        _ => format!("Kota {city}"),
    }
}

// Match only a municipality, never the nearest coordinates or a bare name.
pub fn city_index(place: &Place) -> Option<usize> {
    let admin = place.municipality.as_deref().map(str::trim);
    CITIES.iter().position(|&(name, lat, lon, zone)| {
        // Apple's location may return either Indonesian WIB zone.
        let same_wib = |z: &str| matches!(z, "Asia/Jakarta" | "Asia/Pontianak");
        if place.zone != zone && !(place.automatic && same_wib(&place.zone) && same_wib(zone)) {
            return false;
        }
        if !place.automatic {
            return place.name == name
                && (place.lat - lat).abs() < 1e-7
                && (place.lon - lon).abs() < 1e-7;
        }
        admin.is_some_and(|area| {
            area.eq_ignore_ascii_case(&region_name(name))
                || area.eq_ignore_ascii_case(&format!("{name} City"))
                || area.eq_ignore_ascii_case(&format!("City of {name}"))
                || (name == "Jakarta Pusat"
                    && [
                        "Jakarta Pusat",
                        "Kota Jakarta Pusat",
                        "Central Jakarta",
                        "Central Jakarta City",
                    ]
                    .iter()
                    .any(|alias| area.eq_ignore_ascii_case(alias)))
        })
    })
}

impl Schedules {
    fn region(&self, name: &str) -> Option<&Region> {
        let region = self.jadwal.get(name)?;
        (self.wilayah.get(&region.kode)?.as_str() == name).then_some(region)
    }

    pub fn name(&self, place: &Place) -> Option<String> {
        if let Some(i) = city_index(place) {
            return Some(region_name(CITIES[i].0));
        }
        // Extra districts can be used when Core Location explicitly identifies them.
        let admin = place.municipality.as_deref()?.trim();
        if !place.automatic || admin.is_empty() {
            return None;
        }
        let explicit = ["Kota ", "Kabupaten "].iter().any(|prefix| {
            admin
                .get(..prefix.len())
                .is_some_and(|s| s.eq_ignore_ascii_case(prefix))
        });
        if !explicit {
            return None;
        }
        self.jadwal
            .keys()
            .find(|name| admin.eq_ignore_ascii_case(name))
            .cloned()
            .or_else(|| Some(admin.to_owned()))
    }

    pub fn day(&self, place: &Place, date: NaiveDate) -> Option<Vec<Prayer>> {
        if !(-90.0..=90.0).contains(&place.lat) || !(-180.0..=180.0).contains(&place.lon) {
            return None;
        }
        let zone = place.zone.parse::<Tz>().ok()?;
        let official = self
            .name(place)
            .and_then(|name| self.region(&name))
            .and_then(|region| region.day(date, zone));
        official.or_else(|| match city_index(place) {
            Some(index) => city(index)?.estimate(date),
            None => place.estimate(date),
        })
    }
}

impl Region {
    fn day(&self, date: NaiveDate, zone: Tz) -> Option<Vec<Prayer>> {
        if !(1000..=9999).contains(&self.kode) {
            return None;
        }
        let times = self.data.get(&date.to_string())?;
        if times.len() != NAMES.len() || !times.windows(2).all(|pair| pair[0] < pair[1]) {
            return None;
        }
        NAMES
            .into_iter()
            .zip(times)
            .map(|(name, time)| {
                let clock = NaiveTime::parse_from_str(time, "%H:%M").ok()?;
                if clock.format("%H:%M").to_string() != *time {
                    return None;
                }
                let local = zone.from_local_datetime(&date.and_time(clock)).single()?;
                let offset = local.offset().fix().local_minus_utc();
                if offset % 3600 != 0 || self.zona_waktu != format!("UTC+{}", offset / 3600) {
                    return None;
                }
                Some(Prayer {
                    name,
                    time: time.clone(),
                    at: local.timestamp(),
                    official: true,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schedule::next;
    use serde_json::json;

    fn sample() -> Schedules {
        // Isolated test data. Never embed the comparison CSV as official data.
        serde_json::from_value(json!({
            "wilayah":{"3273":"Kota Bandung"},
            "jadwal":{"Kota Bandung": {
                "kode":3273,"zona_waktu":"UTC+7",
                "data":{"2026-12-21":["04:08","11:51","15:17","18:11","19:22"]}
            }}
        }))
        .unwrap()
    }

    #[test]
    fn bundled_rows_are_valid_and_reachable() {
        let bundle: Schedules = serde_json::from_str(BUNDLE).unwrap();
        let mut codes = std::collections::HashSet::new();
        for (name, region) in &bundle.jadwal {
            assert!(codes.insert(region.kode), "Kode ganda untuk {name}");
            assert!(bundle.region(name).is_some());
            let zone = match region.zona_waktu.as_str() {
                "UTC+7" => "Asia/Jakarta",
                "UTC+8" => "Asia/Makassar",
                "UTC+9" => "Asia/Jayapura",
                _ => panic!("Zona SIHAT tidak valid"),
            };
            let mut place = city(0).unwrap();
            place.automatic = true;
            place.zone = zone.into();
            place.municipality = Some(name.clone());
            if let Some(i) = CITIES.iter().position(|c| region_name(c.0) == *name) {
                place = city(i).unwrap();
            }
            assert!(!region.data.is_empty());
            for (key, times) in &region.data {
                let date = key.parse().unwrap();
                let prayers = bundle.day(&place, date).unwrap();
                assert!(prayers.iter().all(|p| p.official), "{name} {key}");
                assert!(prayers.iter().map(|p| &p.time).eq(times), "{name} {key}");
            }
        }
    }

    #[test]
    fn mismatched_catalogue_never_supplies_official_time() {
        let mut bundle = sample();
        bundle.wilayah.insert(3273, "Kabupaten Bandung".into());
        assert!(bundle
            .day(&city(1).unwrap(), "2026-12-21".parse().unwrap())
            .unwrap()
            .iter()
            .all(|p| !p.official));
    }

    #[test]
    fn exact_minutes_and_same_automatic_region() {
        let data = sample();
        let date = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
        let manual = city(1).unwrap();
        let mut automatic = manual.clone();
        automatic.automatic = true;
        automatic.lat += 0.03;
        automatic.name = "Coblong".into();
        automatic.municipality = Some("Kota Bandung".into());
        assert_eq!(city_index(&manual), city_index(&automatic));
        let list = data.day(&manual, date).unwrap();
        let auto = data.day(&automatic, date).unwrap();
        for (i, expected) in ["04:08", "11:51", "15:17", "18:11", "19:22"]
            .iter()
            .enumerate()
        {
            assert!(list[i].official && auto[i].official);
            assert_eq!(list[i].time, *expected);
            assert_eq!(list[i].at, auto[i].at);
            let local = chrono_tz::Asia::Jakarta
                .timestamp_opt(list[i].at, 0)
                .unwrap();
            assert_eq!(local.date_naive(), date);
            assert_eq!(local.format("%H:%M").to_string(), *expected);
        }
        for region in [
            None,
            Some("Bandung"),
            Some("Kabupaten Bandung"),
            Some("Bandung Barat"),
        ] {
            automatic.municipality = region.map(str::to_owned);
            assert!(data
                .day(&automatic, date)
                .unwrap()
                .iter()
                .all(|p| !p.official));
        }
    }

    #[test]
    fn central_jakarta_does_not_cover_other_districts() {
        let data: Schedules = serde_json::from_value(json!({
            "wilayah":{"3171":"Kota Administrasi Jakarta Pusat"},
            "jadwal":{"Kota Administrasi Jakarta Pusat":{
                "kode":3171, "zona_waktu":"UTC+7",
                "data":{"2026-10-01":["04:21","11:44","14:52","17:47","18:56"]}
            }}
        }))
        .unwrap();
        let date = "2026-10-01".parse().unwrap();
        let mut place = city(0).unwrap();
        let manual = data.day(&place, date).unwrap();
        assert!(manual.iter().all(|p| p.official));
        place.automatic = true;
        for area in [
            "Jakarta Pusat",
            "Kota Administrasi Jakarta Pusat",
            "Central Jakarta",
        ] {
            place.municipality = Some(area.into());
            let auto = data.day(&place, date).unwrap();
            assert!(auto
                .iter()
                .zip(&manual)
                .all(|(a, b)| a.official && a.at == b.at));
        }
        for area in ["DKI Jakarta", "Jakarta", "Kota Administrasi Jakarta Utara"] {
            place.municipality = Some(area.into());
            assert!(data.day(&place, date).unwrap().iter().all(|p| !p.official));
        }
    }

    #[test]
    fn local_date_and_exact_times_in_all_three_zones() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
        for (index, code, offset) in [(1, 3273, 7), (21, 7371, 8), (24, 9471, 9)] {
            let mut bundle = sample();
            let mut place = city(index).unwrap();
            let name = region_name(&place.name);
            let mut region = bundle.jadwal.remove("Kota Bandung").unwrap();
            region.zona_waktu = format!("UTC+{offset}");
            region.kode = code;
            bundle.jadwal.insert(name.clone(), region);
            bundle.wilayah.insert(code, name.clone());
            let manual = bundle.day(&place, date).unwrap();
            place.automatic = true;
            place.municipality = Some(name);
            let auto = bundle.day(&place, date).unwrap();
            let midnight = date.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp();
            assert_eq!(manual[0].at, midnight + (4 - offset) * 3600 + 8 * 60);
            for (a, b) in manual.iter().zip(auto) {
                assert!(a.official && b.official);
                assert_eq!(a.at, b.at);
                assert_eq!(a.time, b.time);
            }
        }
    }

    #[test]
    fn explicit_regency_is_visible_even_without_data() {
        let mut place = city(1).unwrap();
        place.automatic = true;
        place.municipality = Some("Kabupaten Bandung".into());
        assert_eq!(sample().name(&place).as_deref(), Some("Kabupaten Bandung"));
        place.municipality = Some("Bandung".into());
        assert_eq!(sample().name(&place), None);
    }

    #[test]
    fn invalid_or_incomplete_day_falls_back_as_a_unit() {
        let mut data = sample();
        let place = city(1).unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
        for bad in ["18:71", "16:5", "13:15", "15:17"] {
            data.jadwal
                .get_mut("Kota Bandung")
                .unwrap()
                .data
                .get_mut("2026-12-21")
                .unwrap()[3] = bad.into();
            assert!(data.day(&place, date).unwrap().iter().all(|p| !p.official));
        }
        let mut data = sample();
        data.jadwal.get_mut("Kota Bandung").unwrap().zona_waktu = "UTC+8".into();
        assert!(!data.day(&place, date).unwrap()[0].official);
        let mut data = sample();
        data.jadwal
            .get_mut("Kota Bandung")
            .unwrap()
            .data
            .get_mut("2026-12-21")
            .unwrap()
            .pop();
        assert!(!data.day(&place, date).unwrap()[0].official);
        assert!(!sample().day(&city(2).unwrap(), date).unwrap()[0].official);
    }

    #[test]
    fn source_belongs_to_each_prayer_across_midnight() {
        let data = sample();
        let place = city(1).unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
        let day = data.day(&place, date).unwrap();
        let before = data.day(&place, date.pred_opt().unwrap()).unwrap();
        let after = data.day(&place, date.succ_opt().unwrap()).unwrap();
        let subuh = next(&before, &day, before[4].at).unwrap();
        assert!(subuh.official);
        assert_eq!(subuh.time, "04:08");
        assert!(!next(&day, &after, day[4].at).unwrap().official);
        assert_eq!(serde_json::to_value(&subuh).unwrap()["official"], true);
    }
}
