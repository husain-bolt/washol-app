use crate::schedule::{Place, Prayer};

#[cfg(target_os = "macos")]
mod apple {
    use super::*;
    use std::ffi::{c_char, CStr, CString};

    pub const TRAY_MARK_PNG: &[u8] = include_bytes!("../icons/tray.png");

    extern "C" {
        fn washol_badge(
            ptr: *const std::ffi::c_void,
            title: *const c_char,
            mark: *const u8,
            mark_len: usize,
        );
        fn washol_attach_touch(ptr: *mut std::ffi::c_void);
        fn washol_touch(title: *const c_char, name: *const c_char, time: *const c_char);
        fn washol_detach_touch();
        fn washol_panel(ptr: *mut std::ffi::c_void);
        fn washol_symbols() -> *mut c_char;
        fn washol_settings(location: bool) -> bool;
        fn washol_alerts_denied() -> i32;
        fn washol_locate(interactive: bool, failure: *mut i32) -> *mut c_char;
        fn washol_login(action: i32) -> i32;
        fn washol_login_settings();
        fn washol_watch_wake(refresh: extern "C" fn());
        fn washol_free(value: *mut c_char);
        fn washol_notify(json: *const c_char) -> i32;
        fn washol_prepare_notifications();
        fn washol_notification_status();
        #[cfg(feature = "mac-local")]
        fn washol_test_notification();
    }

    pub fn badge(tray: &tauri::tray::TrayIcon, title: String, prayer: Option<&Prayer>) {
        let text = CString::new(title.as_str()).unwrap();
        let name = CString::new(prayer.map_or("Washol", |p| p.name)).unwrap();
        let time = CString::new(prayer.map_or("", |p| p.time.as_str())).unwrap();
        let tooltip = prayer.map_or_else(
            || title.clone(),
            |p| format!("Washol · {title} · {}", p.source()),
        );
        // with_inner_tray_icon executes on the main thread and owns the item throughout this call.
        let updated = tray.with_inner_tray_icon(move |inner| {
            unsafe { washol_touch(text.as_ptr(), name.as_ptr(), time.as_ptr()) };
            if let Some(item) = inner.ns_status_item() {
                unsafe {
                    washol_badge(
                        std::ptr::from_ref(&*item).cast(),
                        text.as_ptr(),
                        TRAY_MARK_PNG.as_ptr(),
                        TRAY_MARK_PNG.len(),
                    )
                };
                // The tray library resizes its click target in the tooltip setter.
                let _ = inner.set_tooltip(Some(tooltip));
                true
            } else {
                false
            }
        });
        if !updated.unwrap_or(false) {
            let _ = tray.set_title(Some(title));
        }
    }

    pub fn attach_touch(window: &tauri::WebviewWindow) {
        // Tauri setup runs on the main thread before the webview opens the panel.
        if let Ok(ptr) = window.ns_window() {
            unsafe { washol_attach_touch(ptr) };
        }
    }

    pub fn detach_touch() {
        unsafe { washol_detach_touch() }
    }

    pub fn panel(window: &tauri::WebviewWindow) {
        let window = window.clone();
        let _ = window.clone().run_on_main_thread(move || {
            if let Ok(ptr) = window.ns_window() {
                unsafe {
                    washol_panel(ptr);
                }
            }
        });
    }

    pub fn symbols() -> Vec<String> {
        let raw = unsafe { washol_symbols() };
        if raw.is_null() {
            return vec![];
        }
        let values = unsafe { CStr::from_ptr(raw) }
            .to_string_lossy()
            .split(',')
            .map(str::to_owned)
            .collect();
        unsafe { washol_free(raw) };
        values
    }

    pub fn settings(location: bool) -> bool {
        unsafe { washol_settings(location) }
    }
    pub fn alerts_denied() -> Option<bool> {
        match unsafe { washol_alerts_denied() } {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }

    pub fn prepare_notifications() {
        // Called once from Tauri setup on the main thread. Does not request permission.
        unsafe { washol_prepare_notifications() }
    }

    pub fn notification_status() {
        unsafe { washol_notification_status() }
    }

    #[cfg(feature = "mac-local")]
    pub fn test_notification() {
        unsafe { washol_test_notification() }
    }

    pub fn login(enabled: Option<bool>) -> &'static str {
        match unsafe { washol_login(enabled.map_or(-1, i32::from)) } {
            1 => "enabled",
            0 => "notRegistered",
            2 => "requiresApproval",
            _ => "unavailable",
        }
    }

    pub fn login_settings() {
        unsafe { washol_login_settings() }
    }

    pub fn watch_wake(callback: extern "C" fn()) {
        unsafe { washol_watch_wake(callback) }
    }

    pub fn locate(interactive: bool) -> Result<Place, String> {
        // NSString data is copied with strdup and belongs to this caller.
        let mut failure = 0;
        let raw = unsafe { washol_locate(interactive, &mut failure) };
        if failure == 1 {
            return Err("location-denied".into());
        }
        if failure == 2 {
            return Err("Izinkan akses lokasi untuk memperbarui jadwal otomatis.".into());
        }
        if raw.is_null() {
            return Err(
                "Lokasi belum tersedia. Periksa izin lokasi dan Wi-Fi atau pilih kota.".into(),
            );
        }
        let place = unsafe { serde_json::from_slice(CStr::from_ptr(raw).to_bytes()) };
        unsafe {
            washol_free(raw);
        }
        place.map_err(|_| "Nama kota belum tersedia.".into())
    }

    pub fn alerts(list: Option<&[Prayer]>) -> Result<(), String> {
        let json = list.map(|v| CString::new(serde_json::to_vec(v).unwrap()).unwrap());
        // The native function consumes the string synchronously on this worker.
        match unsafe { washol_notify(json.as_ref().map_or(std::ptr::null(), |s| s.as_ptr())) } {
            0 => Ok(()),
            1 => Err("alerts-denied".into()),
            3 => Err("Buka Washol dari paket aplikasi untuk memakai notifikasi.".into()),
            _ => Err("Pengingat gagal dijadwalkan. Coba lagi.".into()),
        }
    }
}
#[cfg(target_os = "macos")]
pub use apple::*;
#[cfg(windows)]
#[path = "windows.rs"]
mod desktop;
#[cfg(windows)]
pub use desktop::*;
#[cfg(not(any(target_os = "macos", windows)))]
pub fn locate(_: bool) -> Result<Place, String> {
    Err("Pilih kota secara manual.".into())
}
#[cfg(not(target_os = "macos"))]
pub fn alerts(_: Option<&[Prayer]>) -> Result<(), String> {
    Err("Pengingat belum tersedia di platform ini.".into())
}
