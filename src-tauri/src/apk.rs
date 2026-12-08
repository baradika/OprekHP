use std::path::{Path, PathBuf};
use std::process::Command;

use crate::models::ApkInfo;

fn find_tool(name: &str) -> Option<String> {
    // 1) PATH
    if Command::new(name)
        .arg("version")
        .output()
        .map(|o| o.status.code().is_some())
        .unwrap_or(false)
    {
        return Some(name.to_string());
    }
    // 2) Android SDK env
    for env in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Ok(root) = std::env::var(env) {
            if let Some(p) = scan_build_tools(Path::new(&root), name) {
                return Some(p.to_string_lossy().to_string());
            }
        }
    }
    // 3) lokasi umum
    for root in ["/opt/android-sdk", "/usr/lib/android-sdk"] {
        if let Some(p) = scan_build_tools(Path::new(root), name) {
            return Some(p.to_string_lossy().to_string());
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if let Some(p) = scan_build_tools(&PathBuf::from(home).join("Android/Sdk"), name) {
            return Some(p.to_string_lossy().to_string());
        }
    }
    None
}

fn scan_build_tools(root: &Path, name: &str) -> Option<PathBuf> {
    let bt = root.join("build-tools");
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&bt) {
        for e in rd.flatten() {
            let p = e.path().join(name);
            if p.exists() {
                candidates.push(p);
            }
        }
    }
    candidates.sort();
    candidates.pop()
}

pub fn inspect(path: &str) -> Result<ApkInfo, String> {
    let p = Path::new(path);
    if !p.exists() {
        return Err(format!("File tidak ditemukan: {path}"));
    }
    let size_mb = std::fs::metadata(p).map(|m| m.len() as f64 / 1e6).unwrap_or(0.0);

    let aapt2 = find_tool("aapt2")
        .ok_or("aapt2 tidak ditemukan. Install Android build-tools atau set ANDROID_HOME.")?;
    let out = Command::new(&aapt2)
        .args(["dump", "badging", path])
        .output()
        .map_err(|e| format!("gagal menjalankan aapt2: {e}"))?;
    let txt = String::from_utf8_lossy(&out.stdout).to_string();

    let mut package = String::new();
    let mut version = String::new();
    let mut label = String::new();
    let mut min_sdk = String::new();
    let mut target_sdk = String::new();

    for line in txt.lines() {
        if let Some(rest) = line.strip_prefix("package: name='") {
            if let Some(end) = rest.find('\'') {
                package = rest[..end].to_string();
            }
            if let Some(v) = line.split("versionName='").nth(1) {
                if let Some(e) = v.find('\'') {
                    version = v[..e].to_string();
                }
            }
        } else if let Some(s) = line.strip_prefix("sdkVersion:'") {
            min_sdk = s.trim_end_matches('\'').to_string();
        } else if let Some(s) = line.strip_prefix("targetSdkVersion:'") {
            target_sdk = s.trim_end_matches('\'').to_string();
        } else if let Some(s) = line.strip_prefix("application-label:") {
            label = s.trim().trim_matches('\'').to_string();
        }
    }

    if package.is_empty() {
        return Err("Gagal membaca APK (bukan APK valid?)".into());
    }

    let signer = find_tool("apksigner").and_then(|asg| {
        Command::new(asg)
            .args(["verify", "--print-certs", path])
            .output()
            .ok()
            .and_then(|o| {
                let t = String::from_utf8_lossy(&o.stdout).to_string();
                t.lines()
                    .find(|l| l.contains("certificate DN"))
                    .map(|l| l.split("certificate DN:").nth(1).unwrap_or("").trim().to_string())
            })
    });

    Ok(ApkInfo {
        package,
        version,
        label,
        min_sdk,
        target_sdk,
        signer,
        size_mb,
    })
}