use serde::{Deserialize, Serialize};

/// A device detected by `adb devices -l`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub serial: String,
    pub state: String,
    pub model: Option<String>,
    pub product: Option<String>,
    pub device: Option<String>,
    pub transport_id: Option<String>,
}

/// Summary of the connected device.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeviceInfo {
    pub model: String,
    pub brand: String,
    pub product: String,
    pub android: String,
    pub sdk: String,
    pub build_display: String,
    pub security_patch: String,
    pub fingerprint: String,
    pub uptime: String,
    pub chipset: String,
    pub soc_manufacturer: String,
    pub ram_total_kb: u64,
}

/// A single metric within a diagnostic section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metric {
    pub label: String,
    pub value: String,
    /// One of: `ok`, `warn`, `bad`, `info`.
    pub status: String,
    pub note: Option<String>,
}

/// A section of the diagnostic report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Section {
    pub title: String,
    /// One of: `ok`, `warn`, `bad`, `info`.
    pub status: String,
    pub metrics: Vec<Metric>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticReport {
    pub device: DeviceInfo,
    pub sections: Vec<Section>,
}

/// An installed application entry (used by the security audit).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppEntry {
    pub package: String,
    pub installer: Option<String>,
}

/// A single finding produced by the security audit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditFinding {
    /// One of: `info`, `warn`, `danger`.
    pub severity: String,
    pub title: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditReport {
    pub device: String,
    pub app_count: usize,
    pub findings: Vec<AuditFinding>,
    pub sideloaded: Vec<AppEntry>,
    pub accessibility: String,
    pub overlays: Vec<String>,
    pub admins: Vec<String>,
    pub vpn: String,
}

/// An entry in the curated debloat catalog.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BloatItem {
    pub package: String,
    pub label: String,
    pub category: String,
    pub vendor: String,
}

/// The outcome of a single debloat/restore operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebloatResult {
    pub package: String,
    pub ok: bool,
    pub message: String,
}

/// A crash parsed from the logcat crash buffer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrashReport {
    pub time: String,
    pub process: String,
    pub exception: String,
    pub cause: Option<String>,
    pub stack: Vec<String>,
}

/// Metadata extracted from an APK file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApkInfo {
    pub package: String,
    pub version: String,
    pub label: String,
    pub min_sdk: String,
    pub target_sdk: String,
    pub signer: Option<String>,
    pub size_mb: f64,
}
