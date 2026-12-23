use crate::schedule::Place;
use std::{sync::mpsc, time::Duration};
use windows::{
    core::{Error, HRESULT},
    Devices::Geolocation::{GeolocationAccessStatus, Geolocator},
    Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED},
};

extern "C" {
    fn washol_indicator(title: *const u16);
    fn washol_location_settings() -> i32;
}

pub fn badge(app: &tauri::AppHandle, title: &str) {
    let text: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
    // The window belongs to the UI thread and copies its title synchronously.
    let _ = app.run_on_main_thread(move || unsafe { washol_indicator(text.as_ptr()) });
}

pub fn settings(location: bool) -> bool {
    location && unsafe { washol_location_settings() != 0 }
}

fn location_error(error: Error) -> String {
    if error.code() == HRESULT(0x80070005u32 as i32) {
        "location-denied".into()
    } else {
        "Windows belum menemukan lokasi. Periksa layanan lokasi atau pilih kota.".into()
    }
}

pub fn request_access(app: &tauri::AppHandle) -> Result<(), String> {
    // Start the consent prompt in the foreground. Only the worker waits for the answer.
    let (send, receive) = mpsc::channel();
    app.run_on_main_thread(move || {
        let reply = send.clone();
        let request = Geolocator::RequestAccessAsync().and_then(|operation| {
            operation.when(move |status| {
                let _ = reply.send(status);
            })
        });
        if let Err(error) = request {
            let _ = send.send(Err(error));
        }
    })
    .map_err(|_| "Gagal meminta izin lokasi Windows.")?;
    let status = receive
        .recv_timeout(Duration::from_secs(90))
        .map_err(|_| "Windows belum merespons. Coba lagi.")?
        .map_err(location_error)?;
    if status != GeolocationAccessStatus::Allowed {
        return Err("location-denied".into());
    }
    Ok(())
}

pub fn locate(_: bool) -> Result<Place, String> {
    // Refresh threads do not inherit the main thread's COM apartment.
    unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.map_err(location_error)?;
    let result = read_location();
    unsafe { RoUninitialize() };
    result
}

fn read_location() -> Result<Place, String> {
    let locator = Geolocator::new().map_err(location_error)?;
    let position = locator
        .GetGeopositionAsyncWithAgeAndTimeout(
            Duration::from_secs(60).into(),
            Duration::from_secs(25).into(),
        )
        .and_then(|operation| operation.join())
        .and_then(|position| position.Coordinate())
        .and_then(|coordinate| coordinate.Point())
        .and_then(|point| point.Position())
        .map_err(location_error)?;
    let zone = iana_time_zone::get_timezone()
        .map_err(|_| "Periksa zona waktu Windows atau pilih kota.")?;
    Ok(Place {
        name: "Lokasi laptop".into(),
        lat: position.Latitude,
        lon: position.Longitude,
        zone,
        automatic: true,
        municipality: None,
    })
}
