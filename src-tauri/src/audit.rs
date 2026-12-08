use regex::Regex;

use crate::adb;
use crate::models::{AppEntry, AuditFinding, AuditReport};

/// Parse `pm list packages -i -3` output into app entries.
///
/// Each line looks like `package:<id> installer=<installer>`; the installer
/// may be absent or `null` for sideloaded apps.
fn parse_apps(raw: &str) -> (usize, Vec<AppEntry>) {
    let mut count = 0usize;
    let mut sideloaded = Vec::new();

    for line in raw.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("package:") else {
            continue;
        };
        count += 1;

        let mut package = rest.to_string();
        let mut installer: Option<String> = None;

        if let Some(idx) = rest.find(" installer=") {
            package = rest[..idx].to_string();
            installer = Some(rest[idx + " installer=".len()..].trim().to_string());
        }

        let is_sideloaded = match installer.as_deref() {
            Some(value) => value.is_empty() || value == "null",
            None => true,
        };

        if is_sideloaded {
            sideloaded.push(AppEntry { package, installer });
        }
    }

    sideloaded.sort_by(|a, b| a.package.cmp(&b.package));
    (count, sideloaded)
}

/// Extract component package names from a `dumpsys device_policy` dump.
fn parse_admins(raw: &str) -> Vec<String> {
    let re = Regex::new(r"([a-zA-Z][a-zA-Z0-9_]*\.[a-zA-Z0-9_.]+)/[A-Za-z0-9_.$]+").unwrap();
    let mut admins = Vec::new();

    for line in raw.lines() {
        if line.contains("Admin") || line.contains("admin") || line.contains("ComponentInfo") {
            admins.extend(re.captures_iter(line).map(|cap| cap[1].to_string()));
        }
    }

    admins.sort();
    admins.dedup();
    admins
}

/// Run the security audit for a device.
pub fn audit(serial: &str) -> Result<AuditReport, String> {
    let (app_count, sideloaded) =
        parse_apps(&adb::shell(serial, "pm list packages -i -3").unwrap_or_default());

    let accessibility = adb::shell(serial, "settings get secure enabled_accessibility_services")
        .unwrap_or_default()
        .trim()
        .to_string();

    let overlays: Vec<String> = adb::shell(serial, "cmd appops query-op SYSTEM_ALERT_WINDOW allow")
        .unwrap_or_default()
        .lines()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect();

    let admins = parse_admins(&adb::shell(serial, "dumpsys device_policy").unwrap_or_default());

    let vpn = adb::shell(serial, "settings get secure always_on_vpn_app")
        .unwrap_or_default()
        .trim()
        .to_string();

    let device = adb::get_props(serial)
        .ok()
        .map(|props| adb::prop(&props, "ro.product.model"))
        .unwrap_or_default();

    let mut findings: Vec<AuditFinding> = Vec::new();

    // Accessibility services are the most common malware vector.
    if accessibility.is_empty() || accessibility == "null" {
        findings.push(AuditFinding {
            severity: "info".into(),
            title: "Accessibility services".into(),
            detail: "No accessibility service is enabled.".into(),
        });
    } else {
        findings.push(AuditFinding {
            severity: "danger".into(),
            title: "Accessibility service enabled".into(),
            detail: format!(
                "Enabled: {accessibility}. Verify every entry — malware commonly abuses this to read screen data."
            ),
        });
    }

    if admins.is_empty() {
        findings.push(AuditFinding {
            severity: "info".into(),
            title: "Device administrators".into(),
            detail: "No device administrator is active.".into(),
        });
    } else {
        findings.push(AuditFinding {
            severity: "warn".into(),
            title: "Device administrators active".into(),
            detail: format!(
                "Detected: {}. Confirm you trust each one.",
                admins.join(", ")
            ),
        });
    }

    if sideloaded.is_empty() {
        findings.push(AuditFinding {
            severity: "info".into(),
            title: "Sideloaded apps".into(),
            detail: "No app was installed outside a store.".into(),
        });
    } else {
        let sample: Vec<String> = sideloaded
            .iter()
            .take(12)
            .map(|a| a.package.clone())
            .collect();
        findings.push(AuditFinding {
            severity: "warn".into(),
            title: "Sideloaded apps detected".into(),
            detail: format!(
                "{} app(s) without a store installer (could be your own tools or malware): {}",
                sideloaded.len(),
                sample.join(", ")
            ),
        });
    }

    if !overlays.is_empty() {
        findings.push(AuditFinding {
            severity: "info".into(),
            title: "Overlay permission".into(),
            detail: format!(
                "{} app(s) may draw over other apps: {}",
                overlays.len(),
                overlays.join(", ")
            ),
        });
    }

    let vpn_clean = vpn.is_empty() || vpn == "null";
    findings.push(AuditFinding {
        severity: "info".into(),
        title: "Always-on VPN".into(),
        detail: if vpn_clean {
            "No always-on VPN.".into()
        } else {
            format!("Always-on VPN: {vpn}")
        },
    });

    Ok(AuditReport {
        device,
        app_count,
        findings,
        sideloaded,
        accessibility,
        overlays,
        admins,
        vpn,
    })
}
