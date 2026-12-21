#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod native;
mod refresh;
mod schedule;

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
    fn new(settings: Settings) -> Result<Self, String> {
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
    let now = Utc::now().timestamp();
    let prayer = next(&m.today, &m.tomorrow, now);
    serde_json::json!({
        "city":m.settings.place.name, "automatic":m.settings.place.automatic,
        "zone":m.settings.place.zone, "alerts":m.settings.alerts,
        "mac":cfg!(target_os="macos"), "windows":cfg!(windows),
        "today":m.today, "now":now,
        "next":prayer,"warning":m.warning,
        "locationError": location_error,
        "cities":CITIES.iter().map(|c|c.0).collect::<Vec<_>>()
    })
}

fn update(shared: &Shared, action: &str, index: Option<usize>) -> Result<(), String> {
    let _guard = shared
        .updating
        .try_lock()
        .map_err(|_| "Masih memperbarui jadwal.")?;
    let mut settings = shared.model.lock().unwrap().settings.clone();
    match action {
        "locate" => settings.place = native::locate(true)?,
        "city" => settings.place = index.and_then(city).ok_or("Kota tidak tersedia.")?,
        "alerts" => settings.alerts = !settings.alerts,
        "midnight" => (),
        _ => return Err("Pilihan tidak tersedia.".into()),
    }
    let mut model = Model::new(settings)?;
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
    let saved = model.save(&shared.path);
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
            let model = fs::read(&path)
                .ok()
                .and_then(|v| serde_json::from_slice(&v).ok())
                .and_then(|s| Model::new(s).ok())
                .unwrap_or_else(|| {
                    Model::new(Settings {
                        place: city(0).unwrap(),
                        alerts: false,
                    })
                    .unwrap()
                });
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
                .icon_templated(tauri::image::Image::from_bytes(include_bytes!(
                    "../icons/tray.png"
                ))?)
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
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let state = handle.state::<Shared>();
                let enabled = state.model.lock().unwrap().settings.alerts;
                if !state.checking.load(Ordering::Acquire) {
                    if enabled {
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
                    let _ = tray.set_tooltip(Some(&title));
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
