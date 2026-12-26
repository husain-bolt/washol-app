fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=src/indicator.c");
        println!("cargo:rerun-if-changed=src/tokens.h");
        cc::Build::new()
            .file("src/indicator.c")
            .compile("washol_indicator");
        for library in ["user32", "gdi32", "shell32", "advapi32"] {
            println!("cargo:rustc-link-lib={library}");
        }
    }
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
            "CoreGraphics",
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
