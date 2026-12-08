use crate::adb;
use crate::models::DebloatResult;

/// Set the global animation scale (1.0 = default, 0.5 = snappier).
pub fn set_animation(serial: &str, scale: f64) -> Result<String, String> {
    for key in [
        "window_animation_scale",
        "transition_animation_scale",
        "animator_duration_scale",
    ] {
        adb::shell(serial, &format!("settings put global {key} {scale}"))?;
    }
    Ok(format!("Animation scale set to {scale}x"))
}

/// Force a display refresh rate.
///
/// Sets the AOSP `min`/`peak` refresh rates plus the HiOS-specific
/// `tran_refresh_mode` key so the value sticks across Transsion firmware.
pub fn set_refresh(serial: &str, rate: f64) -> Result<String, String> {
    adb::shell(
        serial,
        &format!("settings put system min_refresh_rate {rate}"),
    )?;
    adb::shell(
        serial,
        &format!("settings put system peak_refresh_rate {rate}"),
    )?;
    let _ = adb::shell(
        serial,
        &format!("settings put system tran_refresh_mode {rate}"),
    );
    Ok(format!("Refresh rate set to {rate} Hz"))
}

/// Restrict or restore an app's background execution.
///
/// Restricting ignores `RUN_ANY_IN_BACKGROUND`, moves the app to the
/// `restricted` standby bucket and force-stops it.
pub fn set_background(
    serial: &str,
    package: &str,
    restrict: bool,
) -> Result<DebloatResult, String> {
    let policy = if restrict { "ignore" } else { "allow" };
    let bucket = if restrict { "restricted" } else { "active" };

    adb::shell(
        serial,
        &format!("cmd appops set {package} RUN_ANY_IN_BACKGROUND {policy}"),
    )?;
    let _ = adb::shell(serial, &format!("am set-standby-bucket {package} {bucket}"));
    if restrict {
        let _ = adb::shell(serial, &format!("am force-stop {package}"));
    }

    Ok(DebloatResult {
        package: package.to_string(),
        ok: true,
        message: if restrict {
            "background restricted".into()
        } else {
            "background restored".into()
        },
    })
}

/// List installed third-party packages.
pub fn user_apps(serial: &str) -> Result<Vec<String>, String> {
    let raw = adb::shell(serial, "pm list packages -3").unwrap_or_default();
    let mut apps: Vec<String> = raw
        .lines()
        .filter_map(|line| line.trim().strip_prefix("package:"))
        .map(|value| value.trim().to_string())
        .collect();
    apps.sort();
    apps.dedup();
    Ok(apps)
}
