use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize)]
pub struct Place {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub zone: String,
    pub automatic: bool,
    // Only an explicit Indonesian administrative area, never a locality guess.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub municipality: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct Prayer {
    pub name: &'static str,
    pub time: String,
    pub at: i64,
    pub official: bool,
}

pub const NAMES: [&str; 5] = ["Subuh", "Zuhur", "Asar", "Magrib", "Isya"];

impl Prayer {
    pub fn source(&self) -> &'static str {
        if self.official {
            "Kementerian Agama Republik Indonesia"
        } else {
            "Perkiraan"
        }
    }
}

pub const CITIES: &[(&str, f64, f64, &str)] = &[
    ("Jakarta Pusat", -6.20, 106.82, "Asia/Jakarta"),
    ("Bandung", -6.9175, 107.6191, "Asia/Jakarta"),
    ("Bogor", -6.595, 106.816, "Asia/Jakarta"),
    ("Depok", -6.403, 106.794, "Asia/Jakarta"),
    ("Tangerang", -6.178, 106.632, "Asia/Jakarta"),
    ("Bekasi", -6.239, 106.975, "Asia/Jakarta"),
    ("Semarang", -6.9667, 110.4167, "Asia/Jakarta"),
    ("Yogyakarta", -7.7956, 110.3695, "Asia/Jakarta"),
    ("Surakarta", -7.566, 110.817, "Asia/Jakarta"),
    ("Surabaya", -7.2575, 112.7521, "Asia/Jakarta"),
    ("Malang", -7.98, 112.63, "Asia/Jakarta"),
    ("Banda Aceh", 5.55, 95.32, "Asia/Jakarta"),
    ("Medan", 3.595, 98.672, "Asia/Jakarta"),
    ("Padang", -0.95, 100.35, "Asia/Jakarta"),
    ("Pekanbaru", 0.51, 101.45, "Asia/Jakarta"),
    ("Palembang", -2.99, 104.76, "Asia/Jakarta"),
    ("Pontianak", -0.026, 109.34, "Asia/Pontianak"),
    ("Banjarmasin", -3.32, 114.59, "Asia/Makassar"),
    ("Balikpapan", -1.27, 116.83, "Asia/Makassar"),
    ("Denpasar", -8.65, 115.22, "Asia/Makassar"),
    ("Mataram", -8.58, 116.11, "Asia/Makassar"),
    ("Makassar", -5.1477, 119.4327, "Asia/Makassar"),
    ("Manado", 1.475, 124.84, "Asia/Makassar"),
    ("Ambon", -3.70, 128.18, "Asia/Jayapura"),
    ("Jayapura", -2.53, 140.72, "Asia/Jayapura"),
];

pub fn city(index: usize) -> Option<Place> {
    CITIES.get(index).map(|&(name, lat, lon, zone)| Place {
        name: name.into(),
        lat,
        lon,
        zone: zone.into(),
        automatic: false,
        municipality: None,
    })
}

impl Place {
    pub fn date(&self, now: DateTime<Utc>) -> Option<NaiveDate> {
        Some(
            now.with_timezone(&self.zone.parse::<Tz>().ok()?)
                .date_naive(),
        )
    }

    pub fn day(&self, date: NaiveDate) -> Option<Vec<Prayer>> {
        crate::sihat::SCHEDULES.day(self, date)
    }

    // Port dari Schedule.swift. Semua sudut internal dalam radian.
    pub fn estimate(&self, date: NaiveDate) -> Option<Vec<Prayer>> {
        if !(-90.0..=90.0).contains(&self.lat) || !(-180.0..=180.0).contains(&self.lon) {
            return None;
        }
        let zone = self.zone.parse::<Tz>().ok()?;
        let noon = zone
            .from_local_datetime(&date.and_hms_opt(12, 0, 0)?)
            .single()?;
        let offset = (noon.naive_local() - noon.naive_utc()).num_seconds() as f64;
        let mean_noon = noon.timestamp() as f64
            + (offset - self.lon * 240. + 43200.).rem_euclid(86400.)
            - 43200.;
        let days = mean_noon / 86400. - 10957.5;
        let anomaly = (357.529 + 0.98560028 * days).to_radians();
        let mean = (280.459 + 0.98564736 * days).to_radians();
        let ecliptic = mean + (1.915 * anomaly.sin() + 0.020 * (2. * anomaly).sin()).to_radians();
        let tilt = (23.439 - 0.00000036 * days).to_radians();
        let dec = (tilt.sin() * ecliptic.sin()).asin();
        let diff = mean - (tilt.cos() * ecliptic.sin()).atan2(ecliptic.cos());
        let solar_noon = mean_noon - diff.sin().atan2(diff.cos()).to_degrees() * 240.;
        let lat = self.lat.to_radians();
        let angle = |a: f64| {
            ((a.sin() - lat.sin() * dec.sin()) / (lat.cos() * dec.cos()))
                .acos()
                .to_degrees()
                * 240.
        };
        let asar = (1. / (1. + (lat - dec).abs().tan())).atan();
        let shifts = [
            -angle(-20_f64.to_radians()),
            0.,
            angle(asar),
            angle(-1_f64.to_radians()),
            angle(-18_f64.to_radians()),
        ];
        if shifts.iter().any(|x| !x.is_finite()) || !shifts.is_sorted() {
            return None;
        }
        NAMES
            .into_iter()
            .zip(shifts)
            .map(|(name, shift)| {
                let at = (((solar_noon + shift) / 60.).ceil() as i64 + 2) * 60;
                let time = zone
                    .timestamp_opt(at, 0)
                    .single()?
                    .format("%H:%M")
                    .to_string();
                Some(Prayer {
                    name,
                    time,
                    at,
                    official: false,
                })
            })
            .collect()
    }
}

pub fn next(today: &[Prayer], tomorrow: &[Prayer], now: i64) -> Option<Prayer> {
    today.iter().chain(tomorrow).find(|p| p.at > now).cloned()
}
pub fn countdown(seconds: i64) -> String {
    let s = seconds.max(0);
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_calendar_for_all_cities() {
        let first = NaiveDate::from_ymd_opt(2028, 1, 1).unwrap();
        for i in 0..CITIES.len() {
            let place = city(i).unwrap();
            let zone = place.zone.parse::<Tz>().unwrap();
            for d in 0..366 {
                let date = first + chrono::Days::new(d);
                let prayers = place.day(date).unwrap();
                assert_eq!(prayers.len(), 5);
                assert!(prayers.windows(2).all(|pair| pair[0].at < pair[1].at));
                for prayer in &prayers {
                    let local = zone.timestamp_opt(prayer.at, 0).unwrap();
                    assert_eq!(local.date_naive(), date);
                    assert_eq!(local.format("%H:%M").to_string(), prayer.time);
                    assert_eq!(prayer.at % 60, 0);
                    assert_eq!(next(&prayers, &[], prayer.at - 1).unwrap().at, prayer.at);
                }
            }
        }
    }

    #[test]
    fn published_schedules_local_estimate_baseline() {
        use chrono::NaiveTime;
        // Urutan dan sumber sampel dijelaskan di docs/fase-1.md.
        let rows = include_str!("../tests/jadwal.csv").lines().skip(1);
        assert!(rows.clone().count() >= 8);
        for row in rows {
            let fields: Vec<_> = row.split(',').collect();
            let name = if fields[0] == "Jakarta" {
                "Jakarta Pusat"
            } else {
                fields[0]
            };
            let index = CITIES.iter().position(|city| city.0 == name).unwrap();
            let day = city(index)
                .unwrap()
                .estimate(fields[1].parse().unwrap())
                .unwrap();
            let mut differences = Vec::new();
            for (prayer, reference) in day.iter().zip(&fields[2..7]) {
                let parse = |s: &str| NaiveTime::parse_from_str(s, "%H:%M").unwrap();
                differences.push((parse(&prayer.time) - parse(reference)).num_minutes());
            }
            let baseline: Vec<i64> = fields[7..].iter().map(|v| v.parse().unwrap()).collect();
            println!("{} {} Δ menit {:?}", fields[0], fields[1], differences);
            // Pin the measured deltas, not an accuracy threshold.
            assert_eq!(differences, baseline, "Periksa ulang sampel {row}");
        }
    }

    #[test]
    fn swift_fixtures() {
        let instant = DateTime::from_timestamp(1796086800, 0).unwrap();
        let jakarta = city(0).unwrap();
        let ny = Place {
            name: "New York".into(),
            lat: 40.71,
            lon: -74.,
            zone: "America/New_York".into(),
            automatic: false,
            municipality: None,
        };
        for (place, expected) in [
            (jakarta, ["04:06", "11:44", "15:10", "17:58", "19:13"]),
            (ny, ["05:14", "11:47", "14:13", "16:33", "18:09"]),
        ] {
            let list = place.estimate(place.date(instant).unwrap()).unwrap();
            assert_eq!(
                list.iter().map(|p| p.time.as_str()).collect::<Vec<_>>(),
                expected
            );
        }
    }
    #[test]
    fn rollover_and_wake() {
        for index in 0..CITIES.len() {
            let place = city(index).unwrap();
            let day = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
            let today = place.day(day).unwrap();
            let tomorrow = place.day(day.succ_opt().unwrap()).unwrap();
            assert_eq!(next(&today, &tomorrow, today[2].at).unwrap().name, "Magrib");
            assert_eq!(
                next(&today, &tomorrow, today[4].at).unwrap().at,
                tomorrow[0].at
            );
            assert_eq!(
                place.date(DateTime::from_timestamp(tomorrow[0].at, 0).unwrap()),
                day.succ_opt()
            );
        }
        assert_eq!(countdown(3601), "01:00:01");
        assert_eq!(countdown(-1), "00:00:00");
    }
    #[test]
    fn polar_day_is_unavailable() {
        let mut place = city(0).unwrap();
        place.lat = 89.;
        assert!(place
            .day(NaiveDate::from_ymd_opt(2026, 6, 21).unwrap())
            .is_none());
    }
}
