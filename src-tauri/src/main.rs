#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adb;
mod apk;
mod audit;
mod crash;
mod debloat;
mod diag;
mod models;
mod perf;

use models::*;

/// Run a blocking operation on a worker thread so the UI never freezes.
async fn blocking<T, F>(task: F) -> Result<T, String>
where
    F: FnOnce() -> Result<T, String> + Send + 'static,
    T: Send + 'static,
{
    match tauri::async_runtime::spawn_blocking(task).await {
        Ok(result) => result,
        Err(err) => Err(format!("internal error: {err}")),
    }
}

#[tauri::command]
async fn list_devices() -> Result<Vec<Device>, String> {
    blocking(adb::list_devices).await
}

#[tauri::command]
async fn device_info(serial: String) -> Result<DeviceInfo, String> {
    blocking(move || diag::device_info(&serial)).await
}

#[tauri::command]
async fn diagnose(serial: String) -> Result<DiagnosticReport, String> {
    blocking(move || diag::diagnose(&serial)).await
}

#[tauri::command]
async fn security_audit(serial: String) -> Result<AuditReport, String> {
    blocking(move || audit::audit(&serial)).await
}

#[tauri::command]
async fn debloat_catalog(serial: String) -> Result<Vec<debloat::BloatStatus>, String> {
    blocking(move || debloat::catalog_status(&serial)).await
}

#[tauri::command]
async fn debloat_apply(
    serial: String,
    packages: Vec<String>,
) -> Result<Vec<DebloatResult>, String> {
    blocking(move || Ok(debloat::apply(&serial, &packages))).await
}

#[tauri::command]
async fn debloat_restore(
    serial: String,
    packages: Vec<String>,
) -> Result<Vec<DebloatResult>, String> {
    blocking(move || Ok(debloat::restore(&serial, &packages))).await
}

#[tauri::command]
async fn set_animation(serial: String, scale: f64) -> Result<String, String> {
    blocking(move || perf::set_animation(&serial, scale)).await
}

#[tauri::command]
async fn set_refresh(serial: String, rate: f64) -> Result<String, String> {
    blocking(move || perf::set_refresh(&serial, rate)).await
}

#[tauri::command]
async fn restrict_background(
    serial: String,
    package: String,
    restrict: bool,
) -> Result<DebloatResult, String> {
    blocking(move || perf::set_background(&serial, &package, restrict)).await
}

#[tauri::command]
async fn user_apps(serial: String) -> Result<Vec<String>, String> {
    blocking(move || perf::user_apps(&serial)).await
}

#[tauri::command]
async fn analyze_crash(serial: String) -> Result<Vec<CrashReport>, String> {
    blocking(move || crash::analyze(&serial)).await
}

#[tauri::command]
async fn inspect_apk(path: String) -> Result<ApkInfo, String> {
    blocking(move || apk::inspect(&path)).await
}

#[tauri::command]
async fn adb_shell(serial: String, cmd: String) -> Result<String, String> {
    blocking(move || adb::shell(&serial, &cmd)).await
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            list_devices,
            device_info,
            diagnose,
            security_audit,
            debloat_catalog,
            debloat_apply,
            debloat_restore,
            set_animation,
            set_refresh,
            restrict_background,
            user_apps,
            analyze_crash,
            inspect_apk,
            adb_shell
        ])
        .run(tauri::generate_context!())
        .expect("error while running OprekHP");
}
