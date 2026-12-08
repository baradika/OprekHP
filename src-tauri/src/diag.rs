use regex::Regex;

use crate::adb;
use crate::models::{DeviceInfo, DiagnosticReport, Metric, Section};

/// Read the device summary from `getprop` and `/proc/meminfo`.
pub fn device_info(serial: &str) -> Result<DeviceInfo, String> {
    let props = adb::get_props(serial)?;

    let ram_total_kb = adb::shell(serial, "grep MemTotal /proc/meminfo")
        .ok()
        .and_then(|out| {
            out.split_whitespace()
                .nth(1)
                .and_then(|v| v.parse::<u64>().ok())
        })
        .unwrap_or(0);

    let chipset = {
        let vendor_platform = adb::prop(&props, "ro.vendor.mediatek.platform");
        if vendor_platform.is_empty() {
            adb::prop(&props, "ro.hardware")
        } else {
            vendor_platform
        }
    };

    Ok(DeviceInfo {
        model: adb::prop(&props, "ro.product.model"),
        brand: adb::prop(&props, "ro.product.brand"),
        product: adb::prop(&props, "ro.product.name"),
        android: adb::prop(&props, "ro.build.version.release"),
        sdk: adb::prop(&props, "ro.build.version.sdk"),
        build_display: adb::prop(&props, "ro.build.display.id"),
        security_patch: adb::prop(&props, "ro.build.version.security_patch"),
        fingerprint: adb::prop(&props, "ro.build.fingerprint"),
        uptime: adb::shell(serial, "uptime")
            .unwrap_or_default()
            .trim()
            .to_string(),
        chipset,
        soc_manufacturer: adb::prop(&props, "ro.soc.manufacturer"),
        ram_total_kb,
    })
}

/// Map a usage percentage to a status. `warn`/`bad` are the thresholds.
fn usage_status(percent: f64, warn: f64, bad: f64) -> &'static str {
    if percent >= bad {
        "bad"
    } else if percent >= warn {
        "warn"
    } else {
        "ok"
    }
}

fn info_metric(label: &str, value: &str) -> Metric {
    Metric {
        label: label.to_string(),
        value: value.to_string(),
        status: "info".to_string(),
        note: None,
    }
}

fn unavailable_section(title: &str, label: &str) -> Section {
    Section {
        title: title.to_string(),
        status: "info".to_string(),
        metrics: vec![info_metric(label, "unavailable")],
    }
}

fn storage_section(serial: &str) -> Section {
    let mut metrics = Vec::new();
    let mut status = "ok".to_string();

    if let Ok(raw) = adb::shell(serial, "df -h /data") {
        for line in raw.lines() {
            if !line.contains("/data") || line.starts_with("Filesystem") {
                continue;
            }
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 5 {
                continue;
            }
            let size = fields[1];
            let used = fields[2];
            let avail = fields[3];
            let percent: f64 = fields[4].trim_end_matches('%').parse().unwrap_or(0.0);
            let metric_status = usage_status(percent, 80.0, 90.0);
            status = metric_status.to_string();
            metrics.push(Metric {
                label: "Internal storage (/data)".to_string(),
                value: format!("{used} of {size} ({percent:.0}%)"),
                status: metric_status.to_string(),
                note: Some(format!("{avail} free")),
            });
        }
    }

    if metrics.is_empty() {
        return unavailable_section("Storage", "Internal storage");
    }
    Section {
        title: "Storage".to_string(),
        status,
        metrics,
    }
}

fn memory_section(serial: &str) -> Section {
    let mut metrics = Vec::new();
    let mut status = "ok".to_string();

    if let Ok(raw) = adb::shell(serial, "cat /proc/meminfo") {
        let mut total = 0u64;
        let mut available = 0u64;
        let mut free = 0u64;

        for line in raw.lines() {
            let mut it = line.split_whitespace();
            match it.next() {
                Some("MemTotal:") => total = it.next().and_then(|v| v.parse().ok()).unwrap_or(0),
                Some("MemAvailable:") => {
                    available = it.next().and_then(|v| v.parse().ok()).unwrap_or(0)
                }
                Some("MemFree:") => free = it.next().and_then(|v| v.parse().ok()).unwrap_or(0),
                _ => {}
            }
        }

        if total > 0 {
            let available_percent = available as f64 / total as f64 * 100.0;
            let metric_status = if available_percent < 10.0 {
                "bad"
            } else if available_percent < 20.0 {
                "warn"
            } else {
                "ok"
            };
            status = metric_status.to_string();
            metrics.push(Metric {
                label: "Available RAM".to_string(),
                value: format!(
                    "{:.0} MB of {:.0} MB ({:.0}%)",
                    available as f64 / 1024.0,
                    total as f64 / 1024.0,
                    available_percent
                ),
                status: metric_status.to_string(),
                note: Some(format!("{:.0} MB free", free as f64 / 1024.0)),
            });
        }
    }

    if metrics.is_empty() {
        return unavailable_section("Memory (RAM)", "RAM");
    }
    Section {
        title: "Memory (RAM)".to_string(),
        status,
        metrics,
    }
}

fn thermal_section(serial: &str) -> Section {
    let mut metrics = Vec::new();
    let mut status = "ok".to_string();

    if let Ok(raw) = adb::shell(serial, "dumpsys battery") {
        for line in raw.lines() {
            if let Some(value) = line.trim().strip_prefix("temperature:") {
                if let Ok(tenths) = value.trim().parse::<f64>() {
                    metrics.push(info_metric(
                        "Battery temperature",
                        &format!("{:.1}\u{00B0}C", tenths / 10.0),
                    ));
                }
            }
        }
    }

    if let Ok(raw) = adb::shell(serial, "dumpsys thermalservice") {
        let zone_re =
            Regex::new(r"Temperature\{mValue=([\d.]+),\s*mType=\d+,\s*mName=([A-Za-z0-9_]+)")
                .unwrap();
        for cap in zone_re.captures_iter(&raw) {
            let value: f64 = cap[1].parse().unwrap_or(0.0);
            let name = cap[2].to_string();
            let metric_status = if value >= 70.0 {
                "bad"
            } else if value >= 60.0 {
                "warn"
            } else {
                "ok"
            };
            if value >= 60.0 {
                status = metric_status.to_string();
            }
            metrics.push(Metric {
                label: format!("{name} temperature"),
                value: format!("{value:.1}\u{00B0}C"),
                status: metric_status.to_string(),
                note: None,
            });
        }

        for line in raw.lines() {
            if let Some(code) = line.trim().strip_prefix("Thermal Status:") {
                let code = code.trim();
                let label = match code {
                    "0" => "Nominal",
                    "1" => "Light",
                    "2" => "Moderate",
                    "3" => "Severe (throttling)",
                    "4" => "Critical",
                    "5" => "Emergency",
                    "6" => "Shutdown",
                    _ => "Unknown",
                };
                if code != "0" {
                    status = if code == "1" { "warn" } else { "bad" }.to_string();
                }
                metrics.push(Metric {
                    label: "Thermal status".to_string(),
                    value: label.to_string(),
                    status: if code == "0" { "ok" } else { "warn" }.to_string(),
                    note: Some(format!("code {code}")),
                });
            }
        }
    }

    if metrics.is_empty() {
        return unavailable_section("Temperature & Thermal", "Temperature");
    }
    Section {
        title: "Temperature & Thermal".to_string(),
        status,
        metrics,
    }
}

fn wifi_section(serial: &str) -> Section {
    let mut metrics = Vec::new();
    let mut status = "info".to_string();

    let wifi = adb::shell(serial, "dumpsys wifi").unwrap_or_default();
    let enabled = wifi.contains("Wi-Fi is enabled");

    metrics.push(Metric {
        label: "Wi-Fi enabled".to_string(),
        value: if enabled { "Yes" } else { "No" }.to_string(),
        status: if enabled { "ok" } else { "warn" }.to_string(),
        note: None,
    });

    if enabled {
        let ssid_re = Regex::new(r#"SSID:\s*"?([^"\n,]+)"?"#).unwrap();
        if let Some(cap) = ssid_re.captures(&wifi) {
            let ssid = cap[1].trim().to_string();
            if !ssid.is_empty() && ssid != "<unknown ssid>" {
                metrics.push(Metric {
                    label: "Connected to".to_string(),
                    value: ssid,
                    status: "ok".to_string(),
                    note: None,
                });
            }
        }

        let rssi_re = Regex::new(r"RSSI:\s*(-?\d+)").unwrap();
        if let Some(cap) = rssi_re.captures(&wifi) {
            if let Ok(rssi) = cap[1].parse::<i32>() {
                let metric_status = if rssi >= -60 {
                    "ok"
                } else if rssi >= -70 {
                    "warn"
                } else {
                    "bad"
                };
                status = metric_status.to_string();
                metrics.push(Metric {
                    label: "Signal (RSSI)".to_string(),
                    value: format!("{rssi} dBm"),
                    status: metric_status.to_string(),
                    note: None,
                });
            }
        }

        // Heuristic: the WiFi HAL logs these repeatedly when the driver
        // stalls, which users typically observe as "WiFi stuck".
        if wifi.contains("INTERFACE_DISABLED") || wifi.contains("wifi_get_link_stats: result=-1") {
            status = "warn".to_string();
            metrics.push(Metric {
                label: "Wi-Fi stack health".to_string(),
                value: "Repeated errors".to_string(),
                status: "warn".to_string(),
                note: Some("Possible driver/HAL issue".to_string()),
            });
        }
    }

    Section {
        title: "Wi-Fi".to_string(),
        status,
        metrics,
    }
}

fn processes_section(serial: &str) -> Section {
    let raw = adb::shell(serial, "dumpsys cpuinfo").unwrap_or_default();
    let re = Regex::new(r"(?m)^\s*([\d.]+)%\s+\d+/([^:\n]+):").unwrap();

    let mut items: Vec<(f64, String)> = re
        .captures_iter(&raw)
        .map(|cap| (cap[1].parse().unwrap_or(0.0), cap[2].trim().to_string()))
        .collect();

    items.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    items.dedup_by(|a, b| a.1 == b.1);

    let metrics: Vec<Metric> = items
        .into_iter()
        .take(8)
        .map(|(cpu, name)| {
            let status = if cpu >= 30.0 {
                "bad"
            } else if cpu >= 10.0 {
                "warn"
            } else {
                "ok"
            };
            Metric {
                label: name,
                value: format!("{cpu:.1}% CPU"),
                status: status.to_string(),
                note: None,
            }
        })
        .collect();

    if metrics.is_empty() {
        return unavailable_section("Top Processes (CPU)", "Processes");
    }
    Section {
        title: "Top Processes (CPU)".to_string(),
        status: "info".to_string(),
        metrics,
    }
}

/// Build the full diagnostic report for a device.
pub fn diagnose(serial: &str) -> Result<DiagnosticReport, String> {
    let device = device_info(serial)?;
    let sections = vec![
        storage_section(serial),
        memory_section(serial),
        thermal_section(serial),
        wifi_section(serial),
        processes_section(serial),
    ];
    Ok(DiagnosticReport { device, sections })
}
