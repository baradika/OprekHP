use crate::adb;
use crate::models::*;
use regex::Regex;

/// Ringkasan info perangkat (getprop).
pub fn device_info(serial: &str) -> Result<DeviceInfo, String> {
    let p = adb::get_props(serial)?;
    let ram_total = adb::shell(serial, "grep MemTotal /proc/meminfo")
        .ok()
        .and_then(|s| {
            s.split_whitespace()
                .nth(1)
                .and_then(|n| n.parse::<u64>().ok())
        })
        .unwrap_or(0);
    Ok(DeviceInfo {
        model: adb::prop(&p, "ro.product.model"),
        brand: adb::prop(&p, "ro.product.brand"),
        product: adb::prop(&p, "ro.product.name"),
        android: adb::prop(&p, "ro.build.version.release"),
        sdk: adb::prop(&p, "ro.build.version.sdk"),
        build_display: adb::prop(&p, "ro.build.display.id"),
        security_patch: adb::prop(&p, "ro.build.version.security_patch"),
        fingerprint: adb::prop(&p, "ro.build.fingerprint"),
        uptime: adb::shell(serial, "uptime").unwrap_or_default().trim().to_string(),
        chipset: {
            let hw = adb::prop(&p, "ro.hardware");
            let plat = adb::prop(&p, "ro.vendor.mediatek.platform");
            if !plat.is_empty() { plat } else { hw }
        },
        soc_manufacturer: adb::prop(&p, "ro.soc.manufacturer"),
        ram_total_kb: ram_total,
    })
}

fn status_from_pct_used(pct: f64, warn: f64, bad: f64) -> &'static str {
    if pct >= bad {
        "bad"
    } else if pct >= warn {
        "warn"
    } else {
        "ok"
    }
}

fn section_storage(serial: &str) -> Section {
    let mut metrics = Vec::new();
    let mut sec_status = "ok".to_string();
    if let Ok(raw) = adb::shell(serial, "df -h /data") {
        for line in raw.lines() {
            if line.contains("/data") && !line.starts_with("Filesystem") {
                let f: Vec<&str> = line.split_whitespace().collect();
                if f.len() >= 5 {
                    let size = f[1].to_string();
                    let used = f[2].to_string();
                    let avail = f[3].to_string();
                    let pct: f64 = f[4].trim_end_matches('%').parse().unwrap_or(0.0);
                    let st = status_from_pct_used(pct, 80.0, 90.0);
                    sec_status = st.to_string();
                    metrics.push(Metric {
                        label: "Penyimpanan /data".into(),
                        value: format!("{used} / {size} ({pct:.0}%)"),
                        status: st.into(),
                        note: Some(format!("Sisa {avail}")),
                    });
                }
            }
        }
    }
    if metrics.is_empty() {
        metrics.push(Metric {
            label: "Penyimpanan".into(),
            value: "tidak terbaca".into(),
            status: "info".into(),
            note: None,
        });
    }
    Section { title: "Penyimpanan".into(), status: sec_status, metrics }
}

fn section_memory(serial: &str) -> Section {
    let mut metrics = Vec::new();
    let mut sec_status = "ok".to_string();
    if let Ok(raw) = adb::shell(serial, "cat /proc/meminfo") {
        let mut total = 0u64;
        let mut avail = 0u64;
        let mut free = 0u64;
        for line in raw.lines() {
            let mut it = line.split_whitespace();
            match it.next() {
                Some("MemTotal:") => total = it.next().and_then(|n| n.parse().ok()).unwrap_or(0),
                Some("MemAvailable:") => avail = it.next().and_then(|n| n.parse().ok()).unwrap_or(0),
                Some("MemFree:") => free = it.next().and_then(|n| n.parse().ok()).unwrap_or(0),
                _ => {}
            }
        }
        if total > 0 {
            let avail_pct = avail as f64 / total as f64 * 100.0;
            let st = if avail_pct < 10.0 {
                "bad"
            } else if avail_pct < 20.0 {
                "warn"
            } else {
                "ok"
            };
            sec_status = st.to_string();
            metrics.push(Metric {
                label: "RAM tersedia".into(),
                value: format!("{:.0} MB / {:.0} MB ({:.0}%)", avail as f64 / 1024.0, total as f64 / 1024.0, avail_pct),
                status: st.into(),
                note: Some(format!("MemFree {:.0} MB", free as f64 / 1024.0)),
            });
        }
    }
    if metrics.is_empty() {
        metrics.push(Metric { label: "RAM".into(), value: "tidak terbaca".into(), status: "info".into(), note: None });
    }
    Section { title: "Memori (RAM)".into(), status: sec_status, metrics }
}

fn section_thermal(serial: &str) -> Section {
    let mut metrics = Vec::new();
    let mut sec_status = "ok".to_string();
    let mut battery_temp = String::new();
    if let Ok(raw) = adb::shell(serial, "dumpsys battery") {
        for line in raw.lines() {
            if let Some(t) = line.trim().strip_prefix("temperature:") {
                if let Ok(v) = t.trim().parse::<f64>() {
                    battery_temp = format!("{:.1}°C (baterai)", v / 10.0);
                }
            }
        }
    }
    if let Ok(raw) = adb::shell(serial, "dumpsys thermalservice") {
        let re = Regex::new(r"Temperature\{mValue=([\d.]+),\s*mType=\d+,\s*mName=([A-Za-z0-9_]+)").unwrap();
        for cap in re.captures_iter(&raw) {
            let val: f64 = cap[1].parse().unwrap_or(0.0);
            let name = cap[2].to_string();
            let st = if val >= 70.0 {
                "bad"
            } else if val >= 60.0 {
                "warn"
            } else {
                "ok"
            };
            if val >= 60.0 {
                sec_status = st.to_string();
            }
            metrics.push(Metric {
                label: format!("Suhu {name}"),
                value: format!("{val:.1}°C"),
                status: st.into(),
                note: None,
            });
        }
        for line in raw.lines() {
            if let Some(rest) = line.trim().strip_prefix("Thermal Status:") {
                let code = rest.trim();
                let label = match code {
                    "0" => "Normal",
                    "1" => "Ringan",
                    "2" => "Sedang",
                    "3" => "Berat (throttling)",
                    "4" => "Kritis",
                    "5" => "Darurat",
                    "6" => "Shutdown",
                    _ => "Tidak diketahui",
                };
                if code != "0" {
                    sec_status = if code == "1" { "warn" } else { "bad" }.to_string();
                }
                metrics.push(Metric {
                    label: "Status termal".into(),
                    value: label.into(),
                    status: if code == "0" { "ok".into() } else { "warn".to_string() },
                    note: Some(format!("kode {code}")),
                });
            }
        }
    }
    if !battery_temp.is_empty() {
        metrics.push(Metric { label: "Suhu baterai".into(), value: battery_temp, status: "info".into(), note: None });
    }
    if metrics.is_empty() {
        metrics.push(Metric { label: "Suhu".into(), value: "tidak terbaca".into(), status: "info".into(), note: None });
    }
    Section { title: "Suhu & Termal".into(), status: sec_status, metrics }
}

fn section_wifi(serial: &str) -> Section {
    let mut metrics = Vec::new();
    let mut sec_status = "info".to_string();
    let wifi = adb::shell(serial, "dumpsys wifi").unwrap_or_default();
    let enabled = wifi.contains("Wi-Fi is enabled");
    metrics.push(Metric {
        label: "WiFi aktif".into(),
        value: if enabled { "Ya".into() } else { "Tidak".into() },
        status: if enabled { "ok".into() } else { "warn".to_string() },
        note: None,
    });
    if enabled {
        let re_ssid = Regex::new(r#"SSID:\s*"?([^"\n,]+)"?"#).unwrap();
        if let Some(c) = re_ssid.captures(&wifi) {
            let ssid = c[1].trim().to_string();
            if !ssid.is_empty() && ssid != "<unknown ssid>" {
                metrics.push(Metric { label: "Terhubung ke".into(), value: ssid, status: "ok".into(), note: None });
            }
        }
        let re_rssi = Regex::new(r"RSSI:\s*(-?\d+)").unwrap();
        if let Some(c) = re_rssi.captures(&wifi) {
            if let Ok(r) = c[1].parse::<i32>() {
                let st = if r >= -60 { "ok" } else if r >= -70 { "warn" } else { "bad" };
                sec_status = st.to_string();
                metrics.push(Metric { label: "Sinyal (RSSI)".into(), value: format!("{r} dBm"), status: st.into(), note: None });
            }
        }
        // Heuristik error stack WiFi
        if wifi.contains("INTERFACE_DISABLED") || wifi.contains("wifi_get_link_stats: result=-1") {
            sec_status = "warn".to_string();
            metrics.push(Metric {
                label: "Kesehatan stack WiFi".into(),
                value: "Ada error berulang".into(),
                status: "warn".into(),
                note: Some("Indikasi bug driver/HAL".into()),
            });
        }
    }
    Section { title: "WiFi".into(), status: sec_status, metrics }
}

fn section_processes(serial: &str) -> Section {
    let mut metrics = Vec::new();
    let raw = adb::shell(serial, "dumpsys cpuinfo").unwrap_or_default();
    let re = Regex::new(r"(?m)^\s*([\d.]+)%\s+\d+/([^:\n]+):").unwrap();
    let mut items: Vec<(f64, String)> = Vec::new();
    for cap in re.captures_iter(&raw) {
        let cpu: f64 = cap[1].parse().unwrap_or(0.0);
        items.push((cpu, cap[2].trim().to_string()));
    }
    items.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    items.dedup_by(|a, b| a.1 == b.1);
    for (cpu, name) in items.into_iter().take(8) {
        let st = if cpu >= 30.0 { "bad" } else if cpu >= 10.0 { "warn" } else { "ok" };
        metrics.push(Metric {
            label: name,
            value: format!("{cpu:.1}% CPU"),
            status: st.into(),
            note: None,
        });
    }
    if metrics.is_empty() {
        metrics.push(Metric { label: "Proses".into(), value: "tidak terbaca".into(), status: "info".into(), note: None });
    }
    Section { title: "Proses Terberat (CPU)".into(), status: "info".into(), metrics }
}

pub fn diagnose(serial: &str) -> Result<DiagnosticReport, String> {
    let device = device_info(serial)?;
    let sections = vec![
        section_storage(serial),
        section_memory(serial),
        section_thermal(serial),
        section_wifi(serial),
        section_processes(serial),
    ];
    Ok(DiagnosticReport { device, sections })
}