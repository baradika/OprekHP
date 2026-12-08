import { useEffect, useMemo, useState } from "react";
import {
  api,
  type ApkInfo,
  type AuditReport,
  type BloatStatus,
  type CrashReport,
  type DebloatResult,
  type Device,
  type DiagnosticReport,
} from "./api";

/* ------------------------------------------------------------------ styles */

const textTone: Record<string, string> = {
  ok: "text-emerald-300",
  warn: "text-amber-300",
  bad: "text-rose-300",
  danger: "text-rose-300",
  info: "text-sky-300",
};

const dotTone: Record<string, string> = {
  ok: "bg-emerald-400",
  warn: "bg-amber-400",
  bad: "bg-rose-400",
  danger: "bg-rose-400",
  info: "bg-sky-400",
};

const btnBase =
  "px-3 py-1.5 rounded-lg text-sm font-medium transition disabled:opacity-40 disabled:cursor-not-allowed";
const btnPrimary = `${btnBase} bg-indigo-500 hover:bg-indigo-400 text-white`;
const btnGhost = `${btnBase} bg-slate-800 hover:bg-slate-700 text-slate-200`;
const cardClass = "rounded-xl border border-slate-800 bg-slate-900/60 p-4";

/* --------------------------------------------------------------- primitives */

function StatusDot({ status }: { status: string }) {
  return <span className={`inline-block h-2.5 w-2.5 rounded-full ${dotTone[status] ?? "bg-slate-500"}`} />;
}

function Spinner({ label = "Working…" }: { label?: string }) {
  return (
    <div className="flex items-center gap-2 text-sm text-slate-400">
      <span className="h-3 w-3 animate-spin rounded-full border-2 border-indigo-400 border-t-transparent" />
      {label}
    </div>
  );
}

function ErrorBanner({ message }: { message: string }) {
  if (!message) return null;
  return (
    <div className="whitespace-pre-wrap rounded-lg border border-rose-500/30 bg-rose-500/10 p-3 text-sm text-rose-300">
      {message}
    </div>
  );
}

function Field({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <div className="text-xs text-slate-500">{label}</div>
      <div className="break-all text-slate-200">{value || "—"}</div>
    </div>
  );
}

function StatCard({ label, value, tone }: { label: string; value: string; tone?: string }) {
  return (
    <div className={cardClass}>
      <div className="text-xs text-slate-500">{label}</div>
      <div className={`text-2xl font-semibold ${tone ? textTone[tone] : "text-slate-100"}`}>{value}</div>
    </div>
  );
}

/* ----------------------------------------------------------------- Diagnose */

function DiagnoseTab({ serial }: { serial: string }) {
  const [report, setReport] = useState<DiagnosticReport | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  async function run() {
    setBusy(true);
    setError("");
    try {
      setReport(await api.diagnose(serial));
    } catch (e) {
      setError(String(e));
    }
    setBusy(false);
  }

  useEffect(() => {
    setReport(null);
    void run();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [serial]);

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-3">
        <button className={btnPrimary} onClick={run} disabled={busy}>
          Run diagnostics
        </button>
        {busy && <Spinner />}
      </div>
      <ErrorBanner message={error} />

      {report && (
        <>
          <div className={cardClass}>
            <h3 className="mb-3 text-xs uppercase tracking-wide text-slate-400">Device</h3>
            <div className="grid grid-cols-2 gap-3 text-sm md:grid-cols-3">
              <Field label="Model" value={report.device.model} />
              <Field label="Brand" value={report.device.brand} />
              <Field label="Chipset" value={report.device.chipset} />
              <Field label="Android" value={`${report.device.android} (SDK ${report.device.sdk})`} />
              <Field label="Security patch" value={report.device.security_patch} />
              <Field label="Build" value={report.device.build_display} />
              <Field label="RAM" value={`${(report.device.ram_total_kb / 1024 / 1024).toFixed(1)} GB`} />
              <Field label="Uptime" value={report.device.uptime} />
            </div>
          </div>

          <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
            {report.sections.map((section) => (
              <div key={section.title} className={cardClass}>
                <div className="mb-3 flex items-center gap-2">
                  <StatusDot status={section.status} />
                  <h3 className="font-semibold">{section.title}</h3>
                </div>
                <div className="space-y-2">
                  {section.metrics.map((metric, index) => (
                    <div key={index} className="flex items-start justify-between gap-3 text-sm">
                      <div className="min-w-0">
                        <div className="truncate text-slate-300">{metric.label}</div>
                        {metric.note && <div className="text-xs text-slate-500">{metric.note}</div>}
                      </div>
                      <div className={`whitespace-nowrap text-right ${textTone[metric.status] ?? ""}`}>
                        {metric.value}
                      </div>
                    </div>
                  ))}
                </div>
              </div>
            ))}
          </div>
        </>
      )}
    </div>
  );
}

/* -------------------------------------------------------------------- Audit */

function AuditTab({ serial }: { serial: string }) {
  const [report, setReport] = useState<AuditReport | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  async function run() {
    setBusy(true);
    setError("");
    try {
      setReport(await api.securityAudit(serial));
    } catch (e) {
      setError(String(e));
    }
    setBusy(false);
  }

  useEffect(() => {
    setReport(null);
    void run();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [serial]);

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-3">
        <button className={btnPrimary} onClick={run} disabled={busy}>
          Run security audit
        </button>
        {busy && <Spinner />}
      </div>
      <ErrorBanner message={error} />

      {report && (
        <>
          <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
            <StatCard label="Third-party apps" value={String(report.app_count)} />
            <StatCard
              label="Sideloaded"
              value={String(report.sideloaded.length)}
              tone={report.sideloaded.length ? "warn" : "ok"}
            />
            <StatCard label="Overlays" value={String(report.overlays.length)} />
            <StatCard
              label="Device admins"
              value={String(report.admins.length)}
              tone={report.admins.length ? "warn" : "ok"}
            />
          </div>

          <div className="space-y-2">
            {report.findings.map((finding, index) => (
              <div key={index} className={`${cardClass} flex gap-3`}>
                <StatusDot status={finding.severity} />
                <div>
                  <div className={`font-medium ${textTone[finding.severity] ?? ""}`}>{finding.title}</div>
                  <div className="whitespace-pre-wrap text-sm text-slate-300">{finding.detail}</div>
                </div>
              </div>
            ))}
          </div>

          {report.sideloaded.length > 0 && (
            <div className={cardClass}>
              <h3 className="mb-2 text-xs uppercase tracking-wide text-slate-400">Sideloaded apps</h3>
              <div className="flex flex-wrap gap-2">
                {report.sideloaded.map((app) => (
                  <span key={app.package} className="rounded bg-slate-800 px-2 py-1 text-xs text-slate-300">
                    {app.package}
                  </span>
                ))}
              </div>
            </div>
          )}
        </>
      )}
    </div>
  );
}

/* ------------------------------------------------------------------ Debloat */

function DebloatTab({ serial }: { serial: string }) {
  const [items, setItems] = useState<BloatStatus[]>([]);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [busy, setBusy] = useState(false);
  const [results, setResults] = useState<DebloatResult[]>([]);
  const [error, setError] = useState("");

  async function load() {
    try {
      setItems(await api.debloatCatalog(serial));
    } catch (e) {
      setError(String(e));
    }
  }

  useEffect(() => {
    setSelected(new Set());
    setResults([]);
    void load();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [serial]);

  const grouped = useMemo(() => {
    const map = new Map<string, BloatStatus[]>();
    for (const item of items) {
      if (!map.has(item.category)) map.set(item.category, []);
      map.get(item.category)!.push(item);
    }
    return Array.from(map.entries());
  }, [items]);

  const toggle = (pkg: string) =>
    setSelected((current) => {
      const next = new Set(current);
      next.has(pkg) ? next.delete(pkg) : next.add(pkg);
      return next;
    });

  async function apply() {
    setBusy(true);
    setError("");
    try {
      setResults(await api.debloatApply(serial, Array.from(selected)));
      setSelected(new Set());
      await load();
    } catch (e) {
      setError(String(e));
    }
    setBusy(false);
  }

  async function restore() {
    setBusy(true);
    setError("");
    try {
      setResults(await api.debloatRestore(serial, Array.from(selected)));
      setSelected(new Set());
      await load();
    } catch (e) {
      setError(String(e));
    }
    setBusy(false);
  }

  const selectActive = () =>
    setSelected(new Set(items.filter((i) => i.installed && !i.disabled).map((i) => i.package)));
  const selectDisabled = () =>
    setSelected(new Set(items.filter((i) => i.disabled).map((i) => i.package)));

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center gap-2">
        <button className={btnPrimary} onClick={apply} disabled={busy || selected.size === 0}>
          Clean selected ({selected.size})
        </button>
        <button className={btnGhost} onClick={restore} disabled={busy || selected.size === 0}>
          Restore selected
        </button>
        <button className={btnGhost} onClick={selectActive}>
          Select all active
        </button>
        <button className={btnGhost} onClick={selectDisabled}>
          Select disabled
        </button>
        {busy && <Spinner />}
      </div>
      <ErrorBanner message={error} />

      {results.length > 0 && (
        <div className={cardClass}>
          <h3 className="mb-2 text-xs uppercase tracking-wide text-slate-400">Last run</h3>
          <div className="space-y-1 font-mono text-sm">
            {results.map((result) => (
              <div key={result.package} className={result.ok ? "text-emerald-300" : "text-rose-300"}>
                {result.ok ? "✓" : "✗"} {result.package} — {result.message}
              </div>
            ))}
          </div>
        </div>
      )}

      <div className="space-y-4">
        {grouped.map(([category, list]) => (
          <div key={category} className={cardClass}>
            <h3 className="mb-2 font-semibold">{category}</h3>
            <div className="grid grid-cols-1 gap-1 md:grid-cols-2">
              {list.map((item) => (
                <label
                  key={item.package}
                  className={`flex cursor-pointer items-center gap-3 rounded px-2 py-1.5 text-sm hover:bg-slate-800/60 ${
                    item.installed ? "" : "opacity-40"
                  }`}
                >
                  <input
                    type="checkbox"
                    className="accent-indigo-500"
                    checked={selected.has(item.package)}
                    onChange={() => toggle(item.package)}
                    disabled={!item.installed}
                  />
                  <span className="min-w-0 flex-1">
                    <span className="text-slate-200">{item.label}</span>
                    <span className="ml-2 text-xs text-slate-500">{item.package}</span>
                  </span>
                  {!item.installed ? (
                    <span className="text-xs text-slate-600">n/a</span>
                  ) : item.disabled ? (
                    <span className="text-xs text-rose-300/80">disabled</span>
                  ) : (
                    <span className="text-xs text-emerald-300/80">active</span>
                  )}
                </label>
              ))}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

/* --------------------------------------------------------------------- Tune */

function TuneTab({ serial }: { serial: string }) {
  const [apps, setApps] = useState<string[]>([]);
  const [pkg, setPkg] = useState("");
  const [log, setLog] = useState<string[]>([]);
  const [error, setError] = useState("");

  useEffect(() => {
    (async () => {
      try {
        setApps(await api.userApps(serial));
      } catch (e) {
        setError(String(e));
      }
    })();
  }, [serial]);

  const push = (entry: string) => setLog((entries) => [entry, ...entries].slice(0, 30));

  async function setAnimation(scale: number) {
    try {
      push(await api.setAnimation(serial, scale));
    } catch (e) {
      setError(String(e));
    }
  }

  async function setRefresh(rate: number) {
    try {
      push(await api.setRefresh(serial, rate));
    } catch (e) {
      setError(String(e));
    }
  }

  async function setBackground(restrict: boolean) {
    if (!pkg) return;
    try {
      const result = await api.restrictBackground(serial, pkg, restrict);
      push(`${result.ok ? "✓" : "✗"} ${result.package}: ${result.message}`);
    } catch (e) {
      setError(String(e));
    }
  }

  return (
    <div className="space-y-4">
      <ErrorBanner message={error} />

      <div className={cardClass}>
        <h3 className="mb-3 font-semibold">Animation scale</h3>
        <div className="flex gap-2">
          <button className={btnGhost} onClick={() => setAnimation(0.5)}>
            0.5x (snappy)
          </button>
          <button className={btnGhost} onClick={() => setAnimation(1.0)}>
            1.0x (default)
          </button>
        </div>
      </div>

      <div className={cardClass}>
        <h3 className="mb-3 font-semibold">Refresh rate</h3>
        <div className="flex gap-2">
          {[60, 90, 120].map((rate) => (
            <button key={rate} className={btnGhost} onClick={() => setRefresh(rate)}>
              {rate} Hz
            </button>
          ))}
        </div>
      </div>

      <div className={cardClass}>
        <h3 className="mb-3 font-semibold">Restrict background app</h3>
        <div className="flex flex-wrap items-center gap-2">
          <select
            className="min-w-[260px] rounded-lg bg-slate-800 px-3 py-2 text-sm"
            value={pkg}
            onChange={(e) => setPkg(e.target.value)}
          >
            <option value="">— select an app —</option>
            {apps.map((app) => (
              <option key={app} value={app}>
                {app}
              </option>
            ))}
          </select>
          <button className={btnPrimary} onClick={() => setBackground(true)} disabled={!pkg}>
            Restrict
          </button>
          <button className={btnGhost} onClick={() => setBackground(false)} disabled={!pkg}>
            Normal
          </button>
        </div>
      </div>

      {log.length > 0 && (
        <div className={cardClass}>
          <h3 className="mb-2 text-xs uppercase tracking-wide text-slate-400">Log</h3>
          <div className="space-y-1 font-mono text-sm text-slate-300">
            {log.map((entry, index) => (
              <div key={index}>{entry}</div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}

/* -------------------------------------------------------------------- Crash */

function CrashTab({ serial }: { serial: string }) {
  const [reports, setReports] = useState<CrashReport[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  async function run() {
    setBusy(true);
    setError("");
    try {
      setReports(await api.analyzeCrash(serial));
    } catch (e) {
      setError(String(e));
    }
    setBusy(false);
  }

  useEffect(() => {
    setReports([]);
    void run();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [serial]);

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-3">
        <button className={btnPrimary} onClick={run} disabled={busy}>
          Analyze crashes
        </button>
        {busy && <Spinner />}
      </div>
      <ErrorBanner message={error} />

      {!busy && reports.length === 0 && (
        <div className="text-sm text-slate-500">No crashes detected.</div>
      )}

      <div className="space-y-3">
        {reports.map((report, index) => (
          <div key={index} className={cardClass}>
            <div className="flex items-center justify-between gap-2">
              <div className="font-semibold text-rose-300">
                {report.process || "(unknown process)"}
              </div>
              <div className="text-xs text-slate-500">{report.time}</div>
            </div>
            <div className="mt-1 break-all text-sm text-amber-200">
              {report.exception || "(no message)"}
            </div>
            {report.cause && (
              <div className="mt-1 break-all text-sm text-rose-200">Caused by: {report.cause}</div>
            )}
            {report.stack.length > 0 && (
              <details className="mt-2">
                <summary className="cursor-pointer text-xs text-slate-400">
                  Stack trace ({report.stack.length})
                </summary>
                <pre className="mt-1 overflow-auto whitespace-pre-wrap text-xs text-slate-400">
                  {report.stack.join("\n")}
                </pre>
              </details>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}

/* ---------------------------------------------------------------------- APK */

function ApkTab() {
  const [path, setPath] = useState("");
  const [info, setInfo] = useState<ApkInfo | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  async function run() {
    setBusy(true);
    setError("");
    setInfo(null);
    try {
      setInfo(await api.inspectApk(path.trim()));
    } catch (e) {
      setError(String(e));
    }
    setBusy(false);
  }

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap gap-2">
        <input
          className="min-w-[300px] flex-1 rounded-lg bg-slate-800 px-3 py-2 text-sm"
          placeholder="/path/to/app.apk"
          value={path}
          onChange={(e) => setPath(e.target.value)}
        />
        <button className={btnPrimary} onClick={run} disabled={busy || !path.trim()}>
          Inspect
        </button>
        {busy && <Spinner />}
      </div>
      <ErrorBanner message={error} />

      {info && (
        <div className={`${cardClass} space-y-2 text-sm`}>
          <Field label="Package" value={info.package} />
          <Field label="Label" value={info.label} />
          <Field label="Version" value={info.version} />
          <Field label="minSdk / targetSdk" value={`${info.min_sdk} / ${info.target_sdk}`} />
          <Field label="Size" value={`${info.size_mb.toFixed(1)} MB`} />
          <Field label="Signer" value={info.signer || "unavailable"} />
        </div>
      )}
    </div>
  );
}

/* ------------------------------------------------------------------ Console */

function ConsoleTab({ serial }: { serial: string }) {
  const [cmd, setCmd] = useState("dumpsys battery");
  const [output, setOutput] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  async function run() {
    setBusy(true);
    setError("");
    try {
      setOutput(await api.adbShell(serial, cmd));
    } catch (e) {
      setError(String(e));
      setOutput("");
    }
    setBusy(false);
  }

  return (
    <div className="space-y-3">
      <div className="flex flex-wrap gap-2">
        <input
          className="min-w-[300px] flex-1 rounded-lg bg-slate-800 px-3 py-2 font-mono text-sm"
          value={cmd}
          onChange={(e) => setCmd(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && run()}
        />
        <button className={btnPrimary} onClick={run} disabled={busy}>
          Run
        </button>
        {busy && <Spinner />}
      </div>
      <ErrorBanner message={error} />
      <pre className="max-h-[60vh] overflow-auto whitespace-pre-wrap rounded-lg border border-slate-800 bg-slate-900 p-3 text-xs text-slate-300">
        {output || "(no output)"}
      </pre>
    </div>
  );
}

/* ---------------------------------------------------------------------- App */

const TABS = [
  { id: "diagnose", label: "Diagnose" },
  { id: "audit", label: "Audit" },
  { id: "debloat", label: "Debloat" },
  { id: "tune", label: "Tune" },
  { id: "crash", label: "Crash" },
  { id: "apk", label: "APK" },
  { id: "console", label: "Console" },
] as const;
type TabId = (typeof TABS)[number]["id"];

export default function App() {
  const [devices, setDevices] = useState<Device[]>([]);
  const [serial, setSerial] = useState("");
  const [tab, setTab] = useState<TabId>("diagnose");
  const [error, setError] = useState("");

  async function refreshDevices() {
    setError("");
    try {
      const list = await api.listDevices();
      setDevices(list);
      const ready = list.find((device) => device.state === "device");
      if (!serial && ready) setSerial(ready.serial);
      if (serial && !list.some((device) => device.serial === serial && device.state === "device")) {
        setSerial(ready ? ready.serial : "");
      }
    } catch (e) {
      setError(String(e));
    }
  }

  useEffect(() => {
    void refreshDevices();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const current = devices.find((device) => device.serial === serial);
  const online = current?.state === "device";

  return (
    <div className="flex h-full flex-col">
      <header className="flex flex-wrap items-center gap-3 border-b border-slate-800 bg-slate-950/80 px-5 py-3">
        <div className="flex items-center gap-2">
          <span className="text-xl">🤖</span>
          <div>
            <div className="font-bold leading-tight">OprekHP</div>
            <div className="text-[11px] leading-tight text-slate-500">
              Android Tune-Up &amp; Troubleshooting
            </div>
          </div>
        </div>

        <div className="ml-auto flex items-center gap-2">
          <span
            className={`rounded px-2 py-1 text-xs ${
              online ? "bg-emerald-500/15 text-emerald-300" : "bg-slate-800 text-slate-400"
            }`}
          >
            {online ? "● connected" : "○ no device"}
          </span>
          <select
            className="min-w-[220px] rounded-lg bg-slate-800 px-3 py-1.5 text-sm"
            value={serial}
            onChange={(e) => setSerial(e.target.value)}
          >
            <option value="">— select a device —</option>
            {devices.map((device) => (
              <option key={device.serial} value={device.serial}>
                {device.model || device.serial} {device.state !== "device" ? `(${device.state})` : ""}
              </option>
            ))}
          </select>
          <button className={btnGhost} onClick={() => void refreshDevices()}>
            ⟳
          </button>
        </div>
      </header>

      <nav className="flex flex-wrap gap-1 border-b border-slate-800 bg-slate-950/40 px-4 pt-3">
        {TABS.map((entry) => (
          <button
            key={entry.id}
            onClick={() => setTab(entry.id)}
            className={`rounded-t-lg px-3 py-1.5 text-sm ${
              tab === entry.id
                ? "border-x border-t border-slate-800 bg-slate-900 text-white"
                : "text-slate-400 hover:text-slate-200"
            }`}
          >
            {entry.label}
          </button>
        ))}
      </nav>

      <main className="flex-1 overflow-auto p-5">
        <ErrorBanner message={error} />
        {!online ? (
          <div className="space-y-2 text-sm text-slate-400">
            <p className="font-medium text-slate-200">No device connected.</p>
            <ol className="ml-5 list-decimal space-y-1">
              <li>Enable <b>USB debugging</b> on the phone (Developer options).</li>
              <li>Connect the phone with a USB data cable.</li>
              <li>Accept the “Allow USB debugging” prompt.</li>
              <li>Press the ⟳ button at the top right.</li>
            </ol>
            <p className="mt-3 text-xs text-slate-500">
              Make sure <code>adb</code> (Android platform-tools) is installed and on your PATH.
            </p>
          </div>
        ) : (
          <>
            {tab === "diagnose" && <DiagnoseTab serial={serial} />}
            {tab === "audit" && <AuditTab serial={serial} />}
            {tab === "debloat" && <DebloatTab serial={serial} />}
            {tab === "tune" && <TuneTab serial={serial} />}
            {tab === "crash" && <CrashTab serial={serial} />}
            {tab === "apk" && <ApkTab />}
            {tab === "console" && <ConsoleTab serial={serial} />}
          </>
        )}
      </main>

      <footer className="flex justify-between border-t border-slate-800 px-5 py-2 text-[11px] text-slate-600">
        <span>OprekHP v0.1.0 — Rust + Tauri v2</span>
        <span>All actions are reversible. Use at your own risk.</span>
      </footer>
    </div>
  );
}