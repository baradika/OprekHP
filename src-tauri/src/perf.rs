use crate::adb;
use crate::models::DebloatResult;

/// Set skala animasi (1.0 = normal, 0.5 = lebih ngebut).
pub fn set_animation(serial: &str, scale: f64) -> Result<String, String> {
    for key in [
        "window_animation_scale",
        "transition_animation_scale",
        "animator_duration_scale",
    ] {
        adb::shell(serial, &format!("settings put global {key} {scale}"))?;
    }
    Ok(format!("Animasi diset ke {scale}x"))
}

/// Paksa refresh rate (min & peak + key HiOS).
pub fn set_refresh(serial: &str, rate: f64) -> Result<String, String> {
    adb::shell(serial, &format!("settings put system min_refresh_rate {rate}"))?;
    adb::shell(serial, &format!("settings put system peak_refresh_rate {rate}"))?;
    // HiOS (Transsion) memakai key sendiri
    let _ = adb::shell(serial, &format!("settings put system tran_refresh_mode {rate}"));
    Ok(format!("Refresh rate diset ke {rate} Hz"))
}

/// Batasi / kembalikan eksekusi background sebuah app.
pub fn set_background(serial: &str, pkg: &str, restrict: bool) -> Result<DebloatResult, String> {
    let val = if restrict { "ignore" } else { "allow" };
    let bucket = if restrict { "restricted" } else { "active" };
    adb::shell(serial, &format!("cmd appops set {pkg} RUN_ANY_IN_BACKGROUND {val}"))?;
    let _ = adb::shell(serial, &format!("am set-standby-bucket {pkg} {bucket}"));
    if restrict {
        let _ = adb::shell(serial, &format!("am force-stop {pkg}"));
    }
    Ok(DebloatResult {
        package: pkg.to_string(),
        ok: true,
        message: if restrict {
            "background dibatasi".into()
        } else {
            "background normal".into()
        },
    })
}

/// Daftar aplikasi pihak ke-3 (untuk pilihan restrict).
pub fn user_apps(serial: &str) -> Result<Vec<String>, String> {
    let raw = adb::shell(serial, "pm list packages -3").unwrap_or_default();
    let mut v: Vec<String> = raw
        .lines()
        .filter_map(|l| l.trim().strip_prefix("package:"))
        .map(|s| s.trim().to_string())
        .collect();
    v.sort();
    v.dedup();
    Ok(v)
}