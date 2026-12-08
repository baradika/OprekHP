use std::collections::HashSet;

use serde::Serialize;

use crate::adb;
use crate::models::{BloatItem, DebloatResult};

/// Status satu item bloat relatif terhadap perangkat.
#[derive(Debug, Clone, Serialize)]
pub struct BloatStatus {
    pub package: String,
    pub label: String,
    pub category: String,
    pub vendor: String,
    pub installed: bool,
    pub disabled: bool,
}

/// Katalog bloatware bawaan (terkurasi; aman & reversible).
pub fn catalog() -> Vec<BloatItem> {
    let rows: &[(&str, &str, &str)] = &[
        // package, label, category
        ("com.transsnet.store", "Palm Store", "Store"),
        ("com.afmobi.palmplay", "Palm Play", "Store"),
        ("com.transsion.magazineservice.hios", "Lockscreen Magazine", "Konten"),
        ("com.transsion.tabe", "Tabe", "Konten"),
        ("com.transsion.trancare", "TranCare", "Konten"),
        ("com.transsion.tranengine", "TranEngine", "Konten"),
        ("com.transsion.tecnospot", "Tecno Spot", "Konten"),
        ("com.transsion.kolun.assistant", "Kolun Assistant", "AI/Asisten"),
        ("com.transsion.kolun.aiservice", "Kolun AI Service", "AI/Asisten"),
        ("com.transsion.aivoiceassistant", "AI Voice Assistant", "AI/Asisten"),
        ("com.hoffnung", "Transsion AiBox", "AI/Asisten"),
        ("com.transsion.uxdetector", "UX Detector", "Telemetry"),
        ("com.transsion.statisticalsales", "Analytics (StatisticalSales)", "Telemetry"),
        ("com.idea.questionnaire", "Survey / Telemetry", "Telemetry"),
        ("com.transsion.agingfunction", "Aging Function", "Telemetry"),
        ("com.debug.loggerui", "Debug Logger UI", "Telemetry"),
        ("com.mediatek.mdmlsample", "MTK MDM Sample", "Telemetry"),
        ("com.transsion.smartpanel", "Smart Panel", "Panel/Cleaner"),
        ("com.transsion.phonemaster", "Phone Master", "Panel/Cleaner"),
        ("com.transsion.phonemanager", "Phone Manager", "Panel/Cleaner"),
        ("com.transsion.videocallenhancer", "Video Call Enhancer", "Panel/Cleaner"),
        ("com.transsion.dynamicbar", "Dynamic Bar", "Panel/Cleaner"),
        ("com.transsion.aiwallpaper", "AI Wallpaper", "Tema"),
        ("com.transsion.avatar", "Avatar", "Tema"),
        ("com.transsion.magicfont", "Magic Font", "Tema"),
        ("com.transsion.childmode", "Child Mode", "Utility"),
        ("com.transsion.iotservice", "IoT Service", "Utility"),
        ("com.transsion.zahooc", "Zahooc", "Utility"),
        ("com.transsion.manualguide", "Manual Guide", "Utility"),
        ("com.transsion.guideservice", "Guide Service", "Utility"),
        ("com.transsion.batterylab", "Battery Lab", "Utility"),
        ("com.mediatek.engineermode", "MTK Engineer Mode", "Utility"),
        ("com.skyroam.silverhelper", "Skyroam Helper", "Utility"),
        ("com.rlk.weathers", "Weather (OEM)", "Utility"),
        ("com.xui.xhide", "XHide", "Utility"),
    ];
    rows.iter()
        .map(|(p, l, c)| BloatItem {
            package: p.to_string(),
            label: l.to_string(),
            category: c.to_string(),
            vendor: "Transsion".to_string(),
        })
        .collect()
}

fn parse_pkg_set(raw: &str) -> HashSet<String> {
    raw.lines()
        .filter_map(|l| l.trim().strip_prefix("package:"))
        .map(|s| s.trim().to_string())
        .collect()
}

/// Katalog + status terpasang/disabled di perangkat.
pub fn catalog_status(serial: &str) -> Result<Vec<BloatStatus>, String> {
    let all = parse_pkg_set(&adb::shell(serial, "pm list packages").unwrap_or_default());
    let disabled = parse_pkg_set(&adb::shell(serial, "pm list packages -d").unwrap_or_default());
    Ok(catalog()
        .into_iter()
        .map(|b| BloatStatus {
            installed: all.contains(&b.package),
            disabled: disabled.contains(&b.package),
            package: b.package,
            label: b.label,
            category: b.category,
            vendor: b.vendor,
        })
        .collect())
}

/// Nonaktifkan paket (disable-user, fallback uninstall-user).
pub fn apply(serial: &str, packages: &[String]) -> Vec<DebloatResult> {
    let mut results = Vec::new();
    for pkg in packages {
        let pkg = pkg.trim();
        if pkg.is_empty() {
            continue;
        }
        let exists = adb::shell(serial, &format!("pm list packages {pkg}"))
            .unwrap_or_default()
            .contains(pkg);
        if !exists {
            results.push(DebloatResult {
                package: pkg.to_string(),
                ok: false,
                message: "tidak terpasang".into(),
            });
            continue;
        }
        let out = adb::shell(serial, &format!("pm disable-user --user 0 {pkg}")).unwrap_or_default();
        if out.to_lowercase().contains("disabled") {
            results.push(DebloatResult {
                package: pkg.to_string(),
                ok: true,
                message: "disabled".into(),
            });
            continue;
        }
        let out2 = adb::shell(serial, &format!("pm uninstall --user 0 {pkg}")).unwrap_or_default();
        let ok = out2.contains("Success");
        results.push(DebloatResult {
            package: pkg.to_string(),
            ok,
            message: if ok {
                "uninstalled (user 0)".into()
            } else {
                format!("gagal: {}", out2.trim())
            },
        });
    }
    results
}

/// Hidupkan kembali paket.
pub fn restore(serial: &str, packages: &[String]) -> Vec<DebloatResult> {
    let mut results = Vec::new();
    for pkg in packages {
        let pkg = pkg.trim();
        if pkg.is_empty() {
            continue;
        }
        let enable = adb::shell(serial, &format!("pm enable --user 0 {pkg}")).unwrap_or_default();
        let install = adb::shell(serial, &format!("cmd package install-existing --user 0 {pkg}"))
            .unwrap_or_default();
        let ok = enable.to_lowercase().contains("enabled")
            || install.contains("installed")
            || install.contains("Success");
        results.push(DebloatResult {
            package: pkg.to_string(),
            ok,
            message: format!("{}{}", enable.trim(), if install.trim().is_empty() { String::new() } else { format!(" | {}", install.trim()) }),
        });
    }
    results
}