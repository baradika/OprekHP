use std::collections::HashMap;
use std::process::Command;

use crate::models::Device;

/// Run `adb` with the given arguments and return its standard output.
///
/// Returns an error containing the captured stderr (or stdout) when the
/// command exits with a non-zero status.
pub fn run(args: &[&str]) -> Result<String, String> {
    let output = Command::new("adb")
        .args(args)
        .output()
        .map_err(|e| format!("failed to run adb: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        return Err(if stderr.is_empty() { stdout } else { stderr });
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Run a shell command on the device identified by `serial`.
pub fn shell(serial: &str, cmd: &str) -> Result<String, String> {
    run(&["-s", serial, "shell", cmd])
}

/// Read every system property of the device into a map.
///
/// Lines look like `[key]: [value]`.
pub fn get_props(serial: &str) -> Result<HashMap<String, String>, String> {
    let raw = shell(serial, "getprop")?;
    let mut props = HashMap::new();

    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix('[') {
            if let Some(idx) = rest.find("]: [") {
                let key = &rest[..idx];
                let value = rest[idx + 5..]
                    .strip_suffix(']')
                    .unwrap_or(&rest[idx + 5..]);
                props.insert(key.to_string(), value.to_string());
            }
        }
    }

    Ok(props)
}

/// Look up a system property, returning an empty string when absent.
pub fn prop(props: &HashMap<String, String>, key: &str) -> String {
    props.get(key).cloned().unwrap_or_default()
}

/// Parse the output of `adb devices -l`.
pub fn list_devices() -> Result<Vec<Device>, String> {
    let raw = run(&["devices", "-l"])?;
    let mut devices = Vec::new();

    for line in raw.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let mut parts = line.split_whitespace();
        let serial = match parts.next() {
            Some(value) => value.to_string(),
            None => continue,
        };
        let state = parts.next().unwrap_or("").to_string();

        let mut device = Device {
            serial,
            state,
            model: None,
            product: None,
            device: None,
            transport_id: None,
        };

        for field in parts {
            if let Some((key, value)) = field.split_once(':') {
                match key {
                    "model" => device.model = Some(value.to_string()),
                    "product" => device.product = Some(value.to_string()),
                    "device" => device.device = Some(value.to_string()),
                    "transport_id" => device.transport_id = Some(value.to_string()),
                    _ => {}
                }
            }
        }

        devices.push(device);
    }

    Ok(devices)
}
