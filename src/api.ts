import { invoke } from "@tauri-apps/api/core";

/** A device reported by `adb devices -l`. */
export type Device = {
  serial: string;
  state: string;
  model?: string | null;
  product?: string | null;
  device?: string | null;
  transport_id?: string | null;
};

export type DeviceInfo = {
  model: string;
  brand: string;
  product: string;
  android: string;
  sdk: string;
  build_display: string;
  security_patch: string;
  fingerprint: string;
  uptime: string;
  chipset: string;
  soc_manufacturer: string;
  ram_total_kb: number;
};

export type Metric = {
  label: string;
  value: string;
  status: string;
  note?: string | null;
};

export type Section = {
  title: string;
  status: string;
  metrics: Metric[];
};

export type DiagnosticReport = {
  device: DeviceInfo;
  sections: Section[];
};

export type AppEntry = { package: string; installer?: string | null };

export type AuditFinding = {
  severity: string;
  title: string;
  detail: string;
};

export type AuditReport = {
  device: string;
  app_count: number;
  findings: AuditFinding[];
  sideloaded: AppEntry[];
  accessibility: string;
  overlays: string[];
  admins: string[];
  vpn: string;
};

export type BloatStatus = {
  package: string;
  label: string;
  category: string;
  vendor: string;
  installed: boolean;
  disabled: boolean;
};

export type DebloatResult = {
  package: string;
  ok: boolean;
  message: string;
};

export type CrashReport = {
  time: string;
  process: string;
  exception: string;
  cause?: string | null;
  stack: string[];
};

export type ApkInfo = {
  package: string;
  version: string;
  label: string;
  min_sdk: string;
  target_sdk: string;
  signer?: string | null;
  size_mb: number;
};

/** Typed wrappers around the Tauri commands exposed by the Rust backend. */
export const api = {
  listDevices: () => invoke<Device[]>("list_devices"),
  deviceInfo: (serial: string) => invoke<DeviceInfo>("device_info", { serial }),
  diagnose: (serial: string) => invoke<DiagnosticReport>("diagnose", { serial }),
  securityAudit: (serial: string) => invoke<AuditReport>("security_audit", { serial }),
  debloatCatalog: (serial: string) => invoke<BloatStatus[]>("debloat_catalog", { serial }),
  debloatApply: (serial: string, packages: string[]) =>
    invoke<DebloatResult[]>("debloat_apply", { serial, packages }),
  debloatRestore: (serial: string, packages: string[]) =>
    invoke<DebloatResult[]>("debloat_restore", { serial, packages }),
  setAnimation: (serial: string, scale: number) =>
    invoke<string>("set_animation", { serial, scale }),
  setRefresh: (serial: string, rate: number) => invoke<string>("set_refresh", { serial, rate }),
  restrictBackground: (serial: string, packageName: string, restrict: boolean) =>
    invoke<DebloatResult>("restrict_background", { serial, package: packageName, restrict }),
  userApps: (serial: string) => invoke<string[]>("user_apps", { serial }),
  analyzeCrash: (serial: string) => invoke<CrashReport[]>("analyze_crash", { serial }),
  inspectApk: (path: string) => invoke<ApkInfo>("inspect_apk", { path }),
  adbShell: (serial: string, cmd: string) => invoke<string>("adb_shell", { serial, cmd }),
};