use crate::adb;
use crate::models::*;
use regex::Regex;

pub fn audit(serial: &str) -> Result<AuditReport, String> {
    // --- Aplikasi pihak ke-3 + installer ---
    let raw = adb::shell(serial, "pm list packages -i -3").unwrap_or_default();
    let mut sideloaded: Vec<AppEntry> = Vec::new();
    let mut count = 0usize;
    for line in raw.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("package:") {
            count += 1;
            let mut pkg = rest.to_string();
            let mut installer: Option<String> = None;
            if let Some(idx) = rest.find(" installer=") {
                pkg = rest[..idx].to_string();
                let inst = rest[idx + " installer=".len()..].trim().to_string();
                installer = Some(inst);
            }
            let is_sideload = match installer.as_deref() {
                Some(i) => i.is_empty() || i == "null",
                None => true,
            };
            if is_sideload {
                sideloaded.push(AppEntry { package: pkg, installer });
            }
        }
    }
    sideloaded.sort_by(|a, b| a.package.cmp(&b.package));

    // --- Accessibility service ---
    let accessibility = adb::shell(serial, "settings get secure enabled_accessibility_services")
        .unwrap_or_default()
        .trim()
        .to_string();

    // --- Overlay (SYSTEM_ALERT_WINDOW) ---
    let ov = adb::shell(serial, "cmd appops query-op SYSTEM_ALERT_WINDOW allow").unwrap_or_default();
    let overlays: Vec<String> = ov
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    // --- Device admin ---
    let dp = adb::shell(serial, "dumpsys device_policy").unwrap_or_default();
    let re_pkg = Regex::new(r"([a-zA-Z][a-zA-Z0-9_]*\.[a-zA-Z0-9_.]+)/[A-Za-z0-9_.$]+").unwrap();
    let mut admins: Vec<String> = Vec::new();
    for line in dp.lines() {
        if line.contains("Admin") || line.contains("admin") || line.contains("ComponentInfo") {
            for c in re_pkg.captures_iter(line) {
                admins.push(c[1].to_string());
            }
        }
    }
    admins.sort();
    admins.dedup();

    // --- VPN always-on ---
    let vpn = adb::shell(serial, "settings get secure always_on_vpn_app")
        .unwrap_or_default()
        .trim()
        .to_string();

    let device = adb::get_props(serial)
        .ok()
        .map(|p| adb::prop(&p, "ro.product.model"))
        .unwrap_or_default();

    // --- Findings ---
    let mut findings: Vec<AuditFinding> = Vec::new();

    let acc_clean = accessibility.is_empty() || accessibility == "null";
    if acc_clean {
        findings.push(AuditFinding {
            severity: "info".into(),
            title: "Accessibility Service".into(),
            detail: "Tidak ada yang aktif. Ini titik serangan malware paling umum, aman.".into(),
        });
    } else {
        findings.push(AuditFinding {
            severity: "danger".into(),
            title: "Accessibility Service AKTIF".into(),
            detail: format!(
                "Ada service yang aktif: {accessibility}. Pastikan lo kenal semuanya; malware sering memakai ini untuk mencuri data."
            ),
        });
    }

    if admins.is_empty() {
        findings.push(AuditFinding {
            severity: "info".into(),
            title: "Device Admin".into(),
            detail: "Tidak ada device admin aktif.".into(),
        });
    } else {
        findings.push(AuditFinding {
            severity: "warn".into(),
            title: "Device Admin aktif".into(),
            detail: format!("Admin terdeteksi: {}. Cek apakah lo kenal.", admins.join(", ")),
        });
    }

    if sideloaded.is_empty() {
        findings.push(AuditFinding {
            severity: "info".into(),
            title: "Aplikasi sideload".into(),
            detail: "Tidak ada app yang di-install manual (semua dari store).".into(),
        });
    } else {
        findings.push(AuditFinding {
            severity: "warn".into(),
            title: "Aplikasi sideload terdeteksi".into(),
            detail: format!(
                "{} app tanpa installer resmi (bisa jadi tool sendiri ATAU kandidat malware): {}",
                sideloaded.len(),
                sideloaded
                    .iter()
                    .take(12)
                    .map(|a| a.package.clone())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        });
    }

    if !overlays.is_empty() {
        findings.push(AuditFinding {
            severity: "info".into(),
            title: "Izin overlay (di atas app lain)".into(),
            detail: format!("{} app bisa menggambar overlay: {}", overlays.len(), overlays.join(", ")),
        });
    }

    let vpn_clean = vpn.is_empty() || vpn == "null";
    findings.push(AuditFinding {
        severity: "info".into(),
        title: "VPN always-on".into(),
        detail: if vpn_clean {
            "Tidak ada VPN always-on.".into()
        } else {
            format!("VPN always-on aktif: {vpn}")
        },
    });

    Ok(AuditReport {
        device,
        app_count: count,
        findings,
        sideloaded,
        accessibility,
        overlays,
        admins,
        vpn,
    })
}