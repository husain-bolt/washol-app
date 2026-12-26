#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod native;
mod refresh;
mod schedule;
mod sihat;

use chrono::{NaiveDate, Utc};
use schedule::{city, countdown, next, Place, Prayer, CITIES};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::{Duration, Instant},
};
use tauri::{
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State, WebviewWindow, WindowEvent,
};
use tauri_plugin_positioner::{Position, WindowExt};

#[derive(Serialize, Deserialize, Clone)]
struct Settings {
    place: Place,
    alerts: bool,
}
struct Model {
    settings: Settings,
    date: NaiveDate,
    today: Vec<Prayer>,
    tomorrow: Vec<Prayer>,
    warning: Option<String>,
    fallback: bool,
}
struct Shared {
    model: Mutex<Model>,
    path: PathBuf,
    updating: Mutex<()>,
    refresh: Mutex<refresh::Refresh>,
    blur: Mutex<Option<Instant>>,
    checking: AtomicBool,
}

static WAKE: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static LOCATION_PROMPT: AtomicBool = AtomicBool::new(false);

#[cfg(windows)]
#[no_mangle]
extern "C" fn washol_refresh_location() {
    WAKE.store(true, Ordering::Release);
}

#[cfg(target_os = "macos")]
extern "C" fn on_wake() {
    WAKE.store(true, Ordering::Release);
}

#[tauri::command]
fn login(enabled: Option<bool>) -> &'static str {
    #[cfg(target_os = "macos")]
    return native::login(enabled);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = enabled;
        "unavailable"
    }
}

#[tauri::command]
fn login_settings() {
    #[cfg(target_os = "macos")]
    native::login_settings();
}

impl Model {
    fn load(file: std::io::Result<Vec<u8>>) -> Self {
        let fallback = match file {
            Ok(bytes) => {
                if let Some(model) = serde_json::from_slice(&bytes)
                    .ok()
                    .and_then(|s| Self::new(s).ok())
                {
                    return model;
                }
                true
            }
            Err(error) => error.kind() != std::io::ErrorKind::NotFound,
        };
        let mut model = Self::new(Settings {
            place: city(0).unwrap(),
            alerts: false,
        })
        .unwrap();
        model.fallback = fallback;
        model
    }

    fn new(mut settings: Settings) -> Result<Self, String> {
        // Legacy manual selections still have to pass the point and zone checks below.
        if !settings.place.automatic && settings.place.name == "Jakarta" {
            settings.place.name = "Jakarta Pusat".into();
        }
        if settings.place.name.trim().is_empty() {
            return Err("Nama lokasi tidak tersedia.".into());
        }
        let place = &settings.place;
        if !place.automatic && sihat::city_index(place).is_none() {
            return Err("Data kota tidak sesuai. Pilih ulang lokasi.".into());
        }
        let date = settings
            .place
            .date(Utc::now())
            .ok_or("Zona waktu tidak tersedia.")?;
        let today = settings
            .place
            .day(date)
            .ok_or("Jadwal tidak tersedia untuk lokasi ini.")?;
        let tomorrow = settings
            .place
            .day(date.succ_opt().unwrap())
            .ok_or("Jadwal besok belum tersedia.")?;
        Ok(Self {
            settings,
            date,
            today,
            tomorrow,
            warning: None,
            fallback: false,
        })
    }
    fn save(&self, path: &PathBuf) -> Result<(), String> {
        let temp = path.with_extension("tmp");
        fs::write(&temp, serde_json::to_vec(&self.settings).unwrap())
            .and_then(|_| fs::rename(temp, path))
            .map_err(|_| "save-failed".into())
    }
    fn schedule_alerts(&self) -> Result<(), String> {
        if !self.settings.alerts {
            return native::alerts(None);
        }
        let now = Utc::now().timestamp();
        let list: Vec<_> = (0..12)
            .map_while(|d| self.settings.place.day(self.date + chrono::Days::new(d)))
            .flatten()
            .filter(|p| p.at > now)
            .collect();
        native::alerts(Some(&list))
    }
}

#[tauri::command]
fn symbols() -> Vec<String> {
    #[cfg(target_os = "macos")]
    return native::symbols();
    #[cfg(not(target_os = "macos"))]
    Vec::new()
}

#[tauri::command]
fn open_settings(location: bool) -> bool {
    #[cfg(any(target_os = "macos", windows))]
    return native::settings(location);
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = location;
        false
    }
}

#[tauri::command]
async fn alerts_denied() -> Option<bool> {
    #[cfg(target_os = "macos")]
    return tauri::async_runtime::spawn_blocking(native::alerts_denied)
        .await
        .ok()
        .flatten();
    #[cfg(not(target_os = "macos"))]
    None
}

#[tauri::command]
fn snapshot(state: State<Shared>) -> serde_json::Value {
    let location_error = state.refresh.lock().unwrap().error.clone();
    let m = state.model.lock().unwrap();
    let instant = Utc::now();
    let now = instant.timestamp();
    let prayer = next(&m.today, &m.tomorrow, now);
    let place = &m.settings.place;
    let region = sihat::SCHEDULES.name(place);
    serde_json::json!({
        "fallback":m.fallback, "stale":m.settings.place.date(instant) != Some(m.date),
        "city":region.as_ref().unwrap_or(&place.name), "automatic":place.automatic,
        "zone":m.settings.place.zone, "alerts":m.settings.alerts,
        "mac":cfg!(target_os="macos"), "windows":cfg!(windows),
        "today":m.today, "now":now,
        "next":prayer,"warning":m.warning,
        "locationError": location_error,
        "cities":CITIES.iter().map(|c|sihat::region_name(c.0)).collect::<Vec<_>>()
    })
}

fn update(shared: &Shared, action: &str, index: Option<usize>) -> Result<(), String> {
    let _guard = shared
        .updating
        .try_lock()
        .map_err(|_| "Masih memperbarui jadwal.")?;
    let (mut settings, fallback) = {
        let m = shared.model.lock().unwrap();
        (m.settings.clone(), m.fallback)
    };
    if fallback && action == "alerts" {
        return Err("Pilih lokasi jadwal terlebih dahulu.".into());
    }
    match action {
        "locate" => settings.place = native::locate(true)?,
        "city" => settings.place = index.and_then(city).ok_or("Kota tidak tersedia.")?,
        "alerts" => settings.alerts = !settings.alerts,
        "midnight" => (),
        _ => return Err("Pilihan tidak tersedia.".into()),
    }
    let mut model = Model::new(settings)?;
    model.fallback = fallback && action == "midnight";
    if matches!(action, "locate" | "city") {
        shared
            .refresh
            .lock()
            .unwrap()
            .selected(model.settings.place.automatic, Instant::now());
    }
    if model.settings.alerts || action == "alerts" {
        if let Err(message) = model.schedule_alerts() {
            if action == "alerts" {
                let _ = native::alerts(None);
                model.settings.alerts = false;
            }
            model.warning = Some(message);
        }
    }
    // Rolling the date never changes preferences. Keep a damaged file recoverable.
    let saved = if action == "midnight" {
        Ok(())
    } else {
        model.save(&shared.path)
    };
    *shared.model.lock().unwrap() = model;
    saved
}

fn apply_location(shared: &Shared, token: u64, result: Result<Place, String>) {
    // Never hold the writer lock while waiting for a background location fix.
    let _guard = shared.updating.lock().unwrap();
    if !shared.refresh.lock().unwrap().current(token) {
        return;
    }
    let updated = result.and_then(|place| {
        let alerts = shared.model.lock().unwrap().settings.alerts;
        let mut model = Model::new(Settings { place, alerts })?;
        model
            .save(&shared.path)
            .map_err(|_| "Lokasi baru belum bisa disimpan.".to_owned())?;
        if alerts {
            model.warning = model.schedule_alerts().err();
        }
        *shared.model.lock().unwrap() = model;
        Ok(())
    });
    if std::env::args().any(|arg| arg == "--verify-refresh") {
        eprintln!(
            "Washol automatic-refresh={} prayers={}",
            updated.is_ok(),
            shared.model.lock().unwrap().today.len()
        );
    }
    let mut refresh = shared.refresh.lock().unwrap();
    if refresh.current(token) {
        refresh.finish(Instant::now(), updated.err());
    }
}

fn refresh_if_due(app: &AppHandle, state: &Shared) {
    let wake = WAKE.swap(false, Ordering::AcqRel);
    let token = state.refresh.lock().unwrap().begin(Instant::now(), wake);
    if let Some(token) = token {
        let handle = app.clone();
        std::thread::spawn(move || {
            let result = native::locate(false);
            apply_location(&handle.state::<Shared>(), token, result);
        });
    }
}

#[tauri::command]
async fn change(app: AppHandle, action: String, index: Option<usize>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(windows)]
        if action == "locate" {
            LOCATION_PROMPT.store(true, Ordering::Release);
            let access = native::request_access(&app);
            LOCATION_PROMPT.store(false, Ordering::Release);
            access?;
        }
        update(&app.state::<Shared>(), &action, index)
    })
    .await
    .map_err(|_| "Gagal memperbarui jadwal.")?
}

#[tauri::command]
fn hide(window: WebviewWindow) {
    let _ = window.hide();
}
#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

fn toggle(window: &WebviewWindow) {
    let shared = window.state::<Shared>();
    let recent = shared
        .blur
        .lock()
        .unwrap()
        .take()
        .is_some_and(|t| t.elapsed() < Duration::from_millis(180));
    if window.is_visible().unwrap_or(false) || recent {
        let _ = window.hide();
        return;
    }
    let _ = window.move_window_constrained(Position::TrayCenter);
    #[cfg(target_os = "macos")]
    native::panel(window);
    let _ = window.show();
    let _ = window.set_focus();
}

fn tick(app: &AppHandle) -> (String, Option<Prayer>) {
    let state = app.state::<Shared>();
    if cfg!(any(target_os = "macos", windows)) && !state.checking.load(Ordering::Acquire) {
        refresh_if_due(app, &state);
    }
    let now = Utc::now();
    let changed = {
        let model = state.model.lock().unwrap();
        model.settings.place.date(now) != Some(model.date)
    };
    if changed
        && !state.checking.load(Ordering::Acquire)
        && update(&state, "midnight", None).is_err()
    {
        return ("Washol".into(), None);
    }
    let model = state.model.lock().unwrap();
    if model.fallback || model.settings.place.date(now) != Some(model.date) {
        return ("Washol".into(), None);
    }
    let prayer = next(&model.today, &model.tomorrow, now.timestamp());
    let title = prayer
        .as_ref()
        .map(|p| format!("{}  {}", p.name, countdown(p.at - now.timestamp())))
        .unwrap_or_else(|| "Washol".into());
    (title, prayer)
}

fn main() {
    #[cfg(target_os = "macos")]
    if let Some(arg) = std::env::args().nth(1) {
        let mode = match arg.as_str() {
            "--notification-status" => return native::notification_status(),
            "--login-status" => Some(None),
            "--enable-login" => Some(Some(true)),
            "--disable-login" => Some(Some(false)),
            _ => None,
        };
        if let Some(enabled) = mode {
            let status = native::login(enabled);
            println!("{status}");
            if status == "unavailable" {
                std::process::exit(1);
            }
            return;
        }
    }
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_positioner::init())
        .invoke_handler(tauri::generate_handler![
            snapshot,
            change,
            hide,
            quit,
            ready,
            symbols,
            login,
            login_settings,
            open_settings,
            alerts_denied
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            {
                app.set_activation_policy(tauri::ActivationPolicy::Accessory);
                native::prepare_notifications();
                native::watch_wake(on_wake);
            }
            let dir = app.path().app_config_dir()?;
            fs::create_dir_all(&dir)?;
            let path = dir.join("settings.json");
            let model = Model::load(fs::read(&path));
            app.manage(Shared {
                refresh: Mutex::new(refresh::Refresh::new(
                    model.settings.place.automatic,
                    Instant::now(),
                )),
                model: Mutex::new(model),
                path,
                updating: Mutex::new(()),
                blur: Mutex::new(None),
                checking: AtomicBool::new(
                    cfg!(all(target_os = "macos", feature = "mac-local"))
                        && std::env::args().any(|arg| {
                            matches!(
                                arg.as_str(),
                                "--test-location" | "--test-notification" | "--test-touchbar"
                            )
                        }),
                ),
            });
            let tray = TrayIconBuilder::with_id("washol").tooltip("Washol");
            #[cfg(target_os = "macos")]
            let tray = tray
                .icon_templated(tauri::image::Image::from_bytes(native::TRAY_MARK_PNG)?)
                .title("Washol");
            #[cfg(not(target_os = "macos"))]
            let tray = tray.icon(app.default_window_icon().unwrap().clone());
            let tray = tray
                .on_tray_icon_event(|tray, event| {
                    let app = tray.app_handle();
                    tauri_plugin_positioner::on_tray_event(app, &event);
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        if let Some(window) = app.get_webview_window("main") {
                            toggle(&window);
                        }
                    }
                })
                .build(app)?;
            #[cfg(target_os = "macos")]
            if let Some(window) = app.get_webview_window("main") {
                native::attach_touch(&window);
            }
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let state = handle.state::<Shared>();
                let (enabled, fallback) = {
                    let model = state.model.lock().unwrap();
                    (model.settings.alerts, model.fallback)
                };
                if !state.checking.load(Ordering::Acquire) {
                    if fallback {
                        // A previous location's reminders can outlive the app process.
                        #[cfg(target_os = "macos")]
                        let _ = native::alerts(None);
                    } else if enabled {
                        let _ = update(&state, "midnight", None);
                    } else if cfg!(target_os = "macos")
                        && std::env::args().any(|arg| arg == "--enable-alerts")
                    {
                        let _ = update(&state, "alerts", None);
                    }
                }
                let panel = handle.get_webview_window("main").unwrap();
                loop {
                    let (title, _prayer) = tick(&handle);
                    #[cfg(target_os = "macos")]
                    native::badge(&tray, title, _prayer.as_ref());
                    #[cfg(windows)]
                    native::badge(&handle, &title);
                    #[cfg(not(target_os = "macos"))]
                    {
                        let tooltip = _prayer
                            .as_ref()
                            .map_or_else(|| title.clone(), |p| format!("{title} · {}", p.source()));
                        let _ = tray.set_tooltip(Some(tooltip));
                    }
                    if panel.is_visible().unwrap_or(false) {
                        let _ = panel.emit("washol-tick", ());
                    }
                    let delay = 1000 - Utc::now().timestamp_subsec_millis();
                    std::thread::sleep(Duration::from_millis(delay as u64 + 5));
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::Focused(false) if window.is_visible().unwrap_or(false) => {
                #[cfg(windows)]
                if LOCATION_PROMPT.load(Ordering::Acquire) {
                    return;
                }
                *window.state::<Shared>().blur.lock().unwrap() = Some(Instant::now());
                let _ = window.hide();
            }
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.hide();
            }
            _ => (),
        })
        .build(tauri::generate_context!())
        .expect("Washol tidak dapat dimulai");
    app.run(|_app, _event| {
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Exit = _event {
            native::detach_touch();
        }
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = _event {
            if let Some(w) = _app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.set_focus();
            }
        }
    });
}

#[tauri::command]
fn ready(window: WebviewWindow) {
    #[cfg(target_os = "macos")]
    native::panel(&window);
    let _ = window.show();
    let _ = window.set_focus();
    #[cfg(all(target_os = "macos", feature = "mac-local"))]
    run_mac_checks(window);
}

#[cfg(all(target_os = "macos", feature = "mac-local"))]
fn run_mac_checks(window: WebviewWindow) {
    if !window.state::<Shared>().checking.load(Ordering::Acquire) {
        return;
    }
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let location = std::env::args().any(|arg| arg == "--test-location");
        let notification = std::env::args().any(|arg| arg == "--test-notification");
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(4));
            if location {
                eprintln!("Washol location=requested");
                match native::locate(true).and_then(|place| {
                    Model::new(Settings {
                        place,
                        alerts: false,
                    })
                }) {
                    Ok(model) => eprintln!(
                        "Washol automatic={} city={} zone={} prayers={} tomorrow={}",
                        model.settings.place.automatic,
                        !model.settings.place.name.is_empty(),
                        !model.settings.place.zone.is_empty(),
                        model.today.len(),
                        model.tomorrow.len()
                    ),
                    Err(error) => eprintln!("Washol location={error}"),
                }
            }
            if notification {
                eprintln!("Washol notification=requested");
                native::test_notification();
            }
            window
                .state::<Shared>()
                .checking
                .store(false, Ordering::Release);
            eprintln!("Washol checks=done");
        });
    });
}

#[cfg(test)]
mod settings_tests {
    use super::*;

    #[test]
    fn missing_settings_are_distinct_from_unreadable_ones() {
        let first = Model::load(Err(std::io::ErrorKind::NotFound.into()));
        assert_eq!(first.settings.place.name, "Jakarta Pusat");
        assert!(!first.fallback);
        for invalid in [
            Ok(b"{".to_vec()),
            Err(std::io::ErrorKind::PermissionDenied.into()),
        ] {
            let model = Model::load(invalid);
            assert!(model.fallback);
            assert!(!model.settings.alerts);
        }
    }

    #[test]
    fn legacy_jakarta_only_migrates_the_original_manual_point() {
        let mut settings = Settings {
            place: city(0).unwrap(),
            alerts: true,
        };
        settings.place.name = "Jakarta".into();
        let load = |s: &Settings| Model::load(serde_json::to_vec(s).map_err(Into::into));
        let model = load(&settings);
        assert!(model.settings.alerts && !model.fallback);
        assert_eq!(
            sihat::SCHEDULES.name(&model.settings.place).as_deref(),
            Some("Kota Administrasi Jakarta Pusat")
        );
        settings.place.lon += 0.01;
        assert!(load(&settings).fallback);
        settings.place.automatic = true;
        let model = load(&settings);
        assert!(!model.fallback);
        assert_eq!(model.settings.place.name, "Jakarta");
        assert!(sihat::SCHEDULES.name(&model.settings.place).is_none());
    }

    #[test]
    fn manual_cities_round_trip_and_mismatches_require_confirmation() {
        let load = |s: &Settings| Model::load(serde_json::to_vec(s).map_err(Into::into));
        for (index, &(name, _, _, zone)) in CITIES.iter().enumerate() {
            let settings = Settings {
                place: city(index).unwrap(),
                alerts: false,
            };
            let model = load(&settings);
            assert!(!model.fallback);
            assert_eq!(model.settings.place.name, name);
            assert_eq!(model.settings.place.zone, zone);
        }
        let mut settings = Settings {
            place: city(0).unwrap(),
            alerts: false,
        };
        settings.place.zone = "Asia/Jayapura".into();
        assert!(load(&settings).fallback);
        settings.place = city(0).unwrap();
        settings.place.name = "Bandung".into();
        assert!(load(&settings).fallback);
        settings.place.automatic = true;
        assert!(!load(&settings).fallback);
        settings.place.lon = 999.;
        assert!(load(&settings).fallback);
    }
}
