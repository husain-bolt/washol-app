fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rerun-if-changed=src/mac.m");
        println!("cargo:rerun-if-changed=src/tokens.h");
        println!("cargo:rerun-if-changed=src/panel.m");
        let mut mac = cc::Build::new();
        if std::env::var_os("CARGO_FEATURE_MAC_LOCAL").is_some() {
            mac.define("WASHOL_LOCAL", None);
        }
        mac.file("src/mac.m")
            .file("src/panel.m")
            .flag("-fobjc-arc")
            .flag("-fblocks")
            .compile("washol_mac");
        for framework in [
            "AppKit",
            "QuartzCore",
            "Foundation",
            "CoreLocation",
            "ServiceManagement",
            "UserNotifications",
        ] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
    }
    tauri_build::build()
}
