use std::collections::HashMap;
use std::process::Command;

use crate::models::Device;

/// Jalankan `adb` dengan argumen tertentu, kembalikan stdout.
pub fn run(args: &[&str]) -> Result<String, String> {
    let output = Command::new("adb")
        .args(args)
        .output()
        .map_err(|e| format!("adb tidak ditemukan / gagal dijalankan: {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let out = String::from_utf8_lossy(&output.stdout).trim().to_string();
        return Err(if !err.is_empty() { err } else { out });
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Jalankan shell command di perangkat.
pub fn shell(serial: &str, cmd: &str) -> Result<String, String> {
    run(&["-s", serial, "shell", cmd])
}

/// Ambil semua system property perangkat sebagai map.
pub fn get_props(serial: &str) -> Result<HashMap<String, String>, String> {
    let raw = shell(serial, "getprop")?;
    let mut map = HashMap::new();
    for line in raw.lines() {
        // format: [key]: [value]
        if let Some(rest) = line.strip_prefix('[') {
            if let Some(idx) = rest.find("]: [") {
                let key = &rest[..idx];
                let val = &rest[idx + 5..];
                let val = val.strip_suffix(']').unwrap_or(val);
                map.insert(key.to_string(), val.to_string());
            }
        }
    }
    Ok(map)
}

pub fn prop(map: &HashMap<String, String>, key: &str) -> String {
    map.get(key).cloned().unwrap_or_default()
}

/// Parse `adb devices -l`.
pub fn list_devices() -> Result<Vec<Device>, String> {
    let raw = run(&["devices", "-l"])?;
    let mut out = Vec::new();
    for line in raw.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let serial = match parts.next() {
            Some(s) => s.to_string(),
            None => continue,
        };
        let state = parts.next().unwrap_or("").to_string();
        let mut d = Device {
            serial,
            state,
            model: None,
            product: None,
            device: None,
            transport_id: None,
        };
        for p in parts {
            if let Some((k, v)) = p.split_once(':') {
                match k {
                    "model" => d.model = Some(v.to_string()),
                    "product" => d.product = Some(v.to_string()),
                    "device" => d.device = Some(v.to_string()),
                    "transport_id" => d.transport_id = Some(v.to_string()),
                    _ => {}
                }
            }
        }
        out.push(d);
    }
    Ok(out)
}