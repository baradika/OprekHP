use std::path::{Path, PathBuf};
use std::process::Command;

use crate::models::ApkInfo;

/// Locate an executable on `PATH`.
fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

/// Pick the newest `name` binary under `<root>/build-tools/*/`.
fn scan_build_tools(root: &Path, name: &str) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = std::fs::read_dir(root.join("build-tools"))
        .ok()?
        .flatten()
        .map(|entry| entry.path().join(name))
        .filter(|candidate| candidate.is_file())
        .collect();
    candidates.sort();
    candidates.pop()
}

/// Resolve an Android build-tools binary, preferring `PATH` then the SDK.
fn find_tool(name: &str) -> Option<PathBuf> {
    if let Some(found) = which(name) {
        return Some(found);
    }

    let mut roots: Vec<PathBuf> = Vec::new();
    for key in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Some(value) = std::env::var_os(key) {
            roots.push(PathBuf::from(value));
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        roots.push(PathBuf::from(&home).join("Android/Sdk"));
    }
    roots.push(PathBuf::from("/opt/android-sdk"));
    roots.push(PathBuf::from("/usr/lib/android-sdk"));

    roots.iter().find_map(|root| scan_build_tools(root, name))
}

/// Read the signer certificate DN using `apksigner`, when available.
fn read_signer(path: &str) -> Option<String> {
    let apksigner = find_tool("apksigner")?;
    let output = Command::new(apksigner)
        .args(["verify", "--print-certs", path])
        .output()
        .ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .find(|line| line.contains("certificate DN"))
        .map(|line| {
            line.split("certificate DN:")
                .nth(1)
                .unwrap_or("")
                .trim()
                .to_string()
        })
}

/// Inspect an APK file and return its metadata.
pub fn inspect(path: &str) -> Result<ApkInfo, String> {
    if !Path::new(path).exists() {
        return Err(format!("file not found: {path}"));
    }

    let size_mb = std::fs::metadata(path)
        .map(|m| m.len() as f64 / 1e6)
        .unwrap_or(0.0);

    let aapt2 = find_tool("aapt2")
        .ok_or("aapt2 not found. Install Android build-tools or set ANDROID_HOME.")?;
    let output = Command::new(&aapt2)
        .args(["dump", "badging", path])
        .output()
        .map_err(|e| format!("failed to run aapt2: {e}"))?;
    let badging = String::from_utf8_lossy(&output.stdout);

    let mut package = String::new();
    let mut version = String::new();
    let mut label = String::new();
    let mut min_sdk = String::new();
    let mut target_sdk = String::new();

    for line in badging.lines() {
        if let Some(rest) = line.strip_prefix("package: name='") {
            if let Some(end) = rest.find('\'') {
                package = rest[..end].to_string();
            }
            if let Some(value) = line.split("versionName='").nth(1) {
                if let Some(end) = value.find('\'') {
                    version = value[..end].to_string();
                }
            }
        } else if let Some(value) = line.strip_prefix("sdkVersion:'") {
            min_sdk = value.trim_end_matches('\'').to_string();
        } else if let Some(value) = line.strip_prefix("targetSdkVersion:'") {
            target_sdk = value.trim_end_matches('\'').to_string();
        } else if let Some(value) = line.strip_prefix("application-label:") {
            label = value.trim().trim_matches('\'').to_string();
        }
    }

    if package.is_empty() {
        return Err("could not read APK metadata (not a valid APK?)".into());
    }

    Ok(ApkInfo {
        package,
        version,
        label,
        min_sdk,
        target_sdk,
        signer: read_signer(path),
        size_mb,
    })
}
