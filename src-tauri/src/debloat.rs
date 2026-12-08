use std::collections::HashSet;

use serde::Serialize;

use crate::adb;
use crate::models::{BloatItem, DebloatResult};

/// A catalog entry annotated with its state on the device.
#[derive(Debug, Clone, Serialize)]
pub struct BloatStatus {
    pub package: String,
    pub label: String,
    pub category: String,
    pub vendor: String,
    pub installed: bool,
    pub disabled: bool,
}

/// Curated catalog of preinstalled Transsion/HiOS packages.
///
/// Everything listed here is safe to disable and fully reversible via
/// [`restore`].
pub fn catalog() -> Vec<BloatItem> {
    const ROWS: &[(&str, &str, &str)] = &[
        // package, label, category
        ("com.transsnet.store", "Palm Store", "Store"),
        ("com.afmobi.palmplay", "Palm Play", "Store"),
        (
            "com.transsion.magazineservice.hios",
            "Lockscreen Magazine",
            "Content",
        ),
        ("com.transsion.tabe", "Tabe", "Content"),
        ("com.transsion.trancare", "TranCare", "Content"),
        ("com.transsion.tranengine", "TranEngine", "Content"),
        ("com.transsion.tecnospot", "Tecno Spot", "Content"),
        (
            "com.transsion.kolun.assistant",
            "Kolun Assistant",
            "AI & Assistant",
        ),
        (
            "com.transsion.kolun.aiservice",
            "Kolun AI Service",
            "AI & Assistant",
        ),
        (
            "com.transsion.aivoiceassistant",
            "AI Voice Assistant",
            "AI & Assistant",
        ),
        ("com.hoffnung", "Transsion AiBox", "AI & Assistant"),
        ("com.transsion.uxdetector", "UX Detector", "Telemetry"),
        (
            "com.transsion.statisticalsales",
            "Analytics (StatisticalSales)",
            "Telemetry",
        ),
        ("com.idea.questionnaire", "Survey / Telemetry", "Telemetry"),
        ("com.transsion.agingfunction", "Aging Function", "Telemetry"),
        ("com.debug.loggerui", "Debug Logger UI", "Telemetry"),
        ("com.mediatek.mdmlsample", "MTK MDM Sample", "Telemetry"),
        ("com.transsion.smartpanel", "Smart Panel", "Panel & Cleaner"),
        (
            "com.transsion.phonemaster",
            "Phone Master",
            "Panel & Cleaner",
        ),
        (
            "com.transsion.phonemanager",
            "Phone Manager",
            "Panel & Cleaner",
        ),
        (
            "com.transsion.videocallenhancer",
            "Video Call Enhancer",
            "Panel & Cleaner",
        ),
        ("com.transsion.dynamicbar", "Dynamic Bar", "Panel & Cleaner"),
        ("com.transsion.aiwallpaper", "AI Wallpaper", "Themes"),
        ("com.transsion.avatar", "Avatar", "Themes"),
        ("com.transsion.magicfont", "Magic Font", "Themes"),
        ("com.transsion.childmode", "Child Mode", "Utilities"),
        ("com.transsion.iotservice", "IoT Service", "Utilities"),
        ("com.transsion.zahooc", "Zahooc", "Utilities"),
        ("com.transsion.manualguide", "Manual Guide", "Utilities"),
        ("com.transsion.guideservice", "Guide Service", "Utilities"),
        ("com.transsion.batterylab", "Battery Lab", "Utilities"),
        (
            "com.mediatek.engineermode",
            "MTK Engineer Mode",
            "Utilities",
        ),
        ("com.skyroam.silverhelper", "Skyroam Helper", "Utilities"),
        ("com.rlk.weathers", "Weather (OEM)", "Utilities"),
        ("com.xui.xhide", "XHide", "Utilities"),
    ];

    ROWS.iter()
        .map(|(package, label, category)| BloatItem {
            package: package.to_string(),
            label: label.to_string(),
            category: category.to_string(),
            vendor: "Transsion".to_string(),
        })
        .collect()
}

fn parse_package_set(raw: &str) -> HashSet<String> {
    raw.lines()
        .filter_map(|line| line.trim().strip_prefix("package:"))
        .map(|value| value.trim().to_string())
        .collect()
}

/// Return the catalog annotated with installed/disabled state.
pub fn catalog_status(serial: &str) -> Result<Vec<BloatStatus>, String> {
    let all = parse_package_set(&adb::shell(serial, "pm list packages").unwrap_or_default());
    let disabled =
        parse_package_set(&adb::shell(serial, "pm list packages -d").unwrap_or_default());

    Ok(catalog()
        .into_iter()
        .map(|item| BloatStatus {
            installed: all.contains(&item.package),
            disabled: disabled.contains(&item.package),
            package: item.package,
            label: item.label,
            category: item.category,
            vendor: item.vendor,
        })
        .collect())
}

/// Disable the given packages for the current user.
///
/// Tries `pm disable-user` first and falls back to `pm uninstall --user 0`
/// for packages that cannot be disabled.
pub fn apply(serial: &str, packages: &[String]) -> Vec<DebloatResult> {
    let mut results = Vec::new();

    for package in packages {
        let package = package.trim();
        if package.is_empty() {
            continue;
        }

        let installed = adb::shell(serial, &format!("pm list packages {package}"))
            .unwrap_or_default()
            .contains(package);
        if !installed {
            results.push(DebloatResult {
                package: package.to_string(),
                ok: false,
                message: "not installed".into(),
            });
            continue;
        }

        let disable =
            adb::shell(serial, &format!("pm disable-user --user 0 {package}")).unwrap_or_default();
        if disable.to_lowercase().contains("disabled") {
            results.push(DebloatResult {
                package: package.to_string(),
                ok: true,
                message: "disabled".into(),
            });
            continue;
        }

        let uninstall =
            adb::shell(serial, &format!("pm uninstall --user 0 {package}")).unwrap_or_default();
        let ok = uninstall.contains("Success");
        results.push(DebloatResult {
            package: package.to_string(),
            ok,
            message: if ok {
                "uninstalled for user 0".into()
            } else {
                format!("failed: {}", uninstall.trim())
            },
        });
    }

    results
}

/// Re-enable the given packages, restoring any user-0 uninstalls.
pub fn restore(serial: &str, packages: &[String]) -> Vec<DebloatResult> {
    let mut results = Vec::new();

    for package in packages {
        let package = package.trim();
        if package.is_empty() {
            continue;
        }

        let enable =
            adb::shell(serial, &format!("pm enable --user 0 {package}")).unwrap_or_default();
        let reinstall = adb::shell(
            serial,
            &format!("cmd package install-existing --user 0 {package}"),
        )
        .unwrap_or_default();

        let ok = enable.to_lowercase().contains("enabled")
            || reinstall.contains("installed")
            || reinstall.contains("Success");

        results.push(DebloatResult {
            package: package.to_string(),
            ok,
            message: if ok {
                "restored".into()
            } else {
                "restore failed".into()
            },
        });
    }

    results
}
