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

/* ----------------------------- styling ---------------------------------- */
const tone: Record<string, string> = {
  ok: "text-emerald-300",
  warn: "text-amber-300",
  bad: "text-rose-300",
  danger: "text-rose-300",
  info: "text-sky-300",
};
const dot: Record<string, string> = {
  ok: "bg-emerald-400",
  warn: "bg-amber-400",
  bad: "bg-rose-400",
  danger: "bg-rose-400",
  info: "bg-sky-400",
};
const btn =
  "px-3 py-1.5 rounded-lg text-sm font-medium transition disabled:opacity-40 disabled:cursor-not-allowed";
const btnPrimary = `${btn} bg-indigo-500 hover:bg-indigo-400 text-white`;
const btnGhost = `${btn} bg-slate-800 hover:bg-slate-700 text-slate-200`;
const card = "rounded-xl border border-slate-800 bg-slate-900/60 p-4";

function Dot({ status }: { status: string }) {
  return <span className={`inline-block w-2.5 h-2.5 rounded-full ${dot[status] ?? "bg-slate-500"}`} />;
}

function Spinner({ text = "Bekerja…" }: { text?: string }) {
  return (
    <div className="flex items-center gap-2 text-sm text-slate-400">
      <span className="w-3 h-3 rounded-full border-2 border-indigo-400 border-t-transparent animate-spin" />
      {text}
    </div>
  );
}

function Err({ msg }: { msg: string }) {
  if (!msg) return null;
  return (
    <div className="rounded-lg bg-rose-500/10 border border-rose-500/30 text-rose-300 text-sm p-3 whitespace-pre-wrap">
      {msg}
    </div>
  );
}

/* ------------------------------ Diagnose -------------------------------- */
function DiagnoseTab({ serial }: { serial: string }) {
  const [rep, setRep] = useState<DiagnosticReport | null>(null);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState("");

  async function run() {
    setBusy(true);
    setErr("");
    try {
      setRep(await api.diagnose(serial));
    } catch (e) {
      setErr(String(e));
    }
    setBusy(false);
  }
  useEffect(() => {
    setRep(null);
    void run();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [serial]);

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-3">
        <button className={btnPrimary} onClick={run} disabled={busy}>
          Jalankan Diagnosa
        </button>
        {busy && <Spinner />}
      </div>
      <Err msg={err} />
      {rep && (
        <>
          <div className={card}>
            <h3 className="text-slate-400 text-xs uppercase tracking-wide mb-3">Perangkat</h3>
            <div className="grid grid-cols-2 md:grid-cols-3 gap-3 text-sm">
              <Field k="Model" v={rep.device.model} />
              <Field k="Merek" v={rep.device.brand} />
              <Field k="Chipset" v={rep.device.chipset} />
              <Field k="Android" v={`${rep.device.android} (SDK ${rep.device.sdk})`} />
              <Field k="Security patch" v={rep.device.security_patch} />
              <Field k="Build" v={rep.device.build_display} />
              <Field k="RAM" v={`${(rep.device.ram_total_kb / 1024 / 1024).toFixed(1)} GB`} />
              <Field k="Uptime" v={rep.device.uptime} />
            </div>
          </div>
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            {rep.sections.map((s) => (
              <div key={s.title} className={card}>
                <div className="flex items-center gap-2 mb-3">
                  <Dot status={s.status} />
                  <h3 className="font-semibold">{s.title}</h3>
                </div>
                <div className="space-y-2">
                  {s.metrics.map((m, i) => (
                    <div key={i} className="flex items-start justify-between gap-3 text-sm">
                      <div className="min-w-0">
                        <div className="text-slate-300 truncate">{m.label}</div>
                        {m.note && <div className="text-xs text-slate-500">{m.note}</div>}
                      </div>
                      <div className={`text-right whitespace-nowrap ${tone[m.status] ?? ""}`}>{m.value}</div>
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

function Field({ k, v }: { k: string; v: string }) {
  return (
    <div>
      <div className="text-slate-500 text-xs">{k}</div>
      <div className="text-slate-200 break-all">{v || "—"}</div>
    </div>
  );
}

/* -------------------------------- Audit --------------------------------- */
function AuditTab({ serial }: { serial: string }) {
  const [rep, setRep] = useState<AuditReport | null>(null);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState("");

  async function run() {
    setBusy(true);
    setErr("");
    try {
      setRep(await api.securityAudit(serial));
    } catch (e) {
      setErr(String(e));
    }
    setBusy(false);
  }
  useEffect(() => {
    setRep(null);
    void run();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [serial]);

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-3">
        <button className={btnPrimary} onClick={run} disabled={busy}>
          Jalankan Audit Keamanan
        </button>
        {busy && <Spinner />}
      </div>
      <Err msg={err} />
      {rep && (
        <>
          <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
            <Stat label="Aplikasi pihak ke-3" value={String(rep.app_count)} />
            <Stat label="Sideload" value={String(rep.sideloaded.length)} tone={rep.sideloaded.length ? "warn" : "ok"} />
            <Stat label="Overlay" value={String(rep.overlays.length)} />
            <Stat label="Device admin" value={String(rep.admins.length)} tone={rep.admins.length ? "warn" : "ok"} />
          </div>
          <div className="space-y-2">
            {rep.findings.map((f, i) => (
              <div key={i} className={`${card} flex gap-3`}>
                <Dot status={f.severity} />
                <div>
                  <div className={`font-medium ${tone[f.severity] ?? ""}`}>{f.title}</div>
                  <div className="text-sm text-slate-300 whitespace-pre-wrap">{f.detail}</div>
                </div>
              </div>
            ))}
          </div>
          {rep.sideloaded.length > 0 && (
            <div className={card}>
              <h3 className="text-slate-400 text-xs uppercase tracking-wide mb-2">Aplikasi Sideload</h3>
              <div className="flex flex-wrap gap-2">
                {rep.sideloaded.map((a) => (
                  <span key={a.package} className="text-xs bg-slate-800 rounded px-2 py-1 text-slate-300">
                    {a.package}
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

function Stat({ label, value, tone: t }: { label: string; value: string; tone?: string }) {
  return (
    <div className={card}>
      <div className="text-slate-500 text-xs">{label}</div>
      <div className={`text-2xl font-semibold ${t ? tone[t] : "text-slate-100"}`}>{value}</div>
    </div>
  );
}

/* ------------------------------- Debloat -------------------------------- */
function DebloatTab({ serial }: { serial: string }) {
  const [items, setItems] = useState<BloatStatus[]>([]);
  const [sel, setSel] = useState<Set<string>>(new Set());
  const [busy, setBusy] = useState(false);
  const [results, setResults] = useState<DebloatResult[]>([]);
  const [err, setErr] = useState("");

  async function load() {
    try {
      setItems(await api.debloatCatalog(serial));
    } catch (e) {
      setErr(String(e));
    }
  }
  useEffect(() => {
    setSel(new Set());
    setResults([]);
    void load();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [serial]);

  const grouped = useMemo(() => {
    const m = new Map<string, BloatStatus[]>();
    for (const it of items) {
      if (!m.has(it.category)) m.set(it.category, []);
      m.get(it.category)!.push(it);
    }
    return Array.from(m.entries());
  }, [items]);

  const toggle = (p: string) =>
    setSel((s) => {
      const n = new Set(s);
      n.has(p) ? n.delete(p) : n.add(p);
      return n;
    });

  async function apply() {
    setBusy(true);
    setErr("");
    try {
      setResults(await api.debloatApply(serial, Array.from(sel)));
      setSel(new Set());
      await load();
    } catch (e) {
      setErr(String(e));
    }
    setBusy(false);
  }
  async function restore() {
    setBusy(true);
    setErr("");
    try {
      setResults(await api.debloatRestore(serial, Array.from(sel)));
      setSel(new Set());
      await load();
    } catch (e) {
      setErr(String(e));
    }
    setBusy(false);
  }
  const selectActive = () =>
    setSel(new Set(items.filter((i) => i.installed && !i.disabled).map((i) => i.package)));
  const selectDisabled = () =>
    setSel(new Set(items.filter((i) => i.disabled).map((i) => i.package)));

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center gap-2">
        <button className={btnPrimary} onClick={apply} disabled={busy || sel.size === 0}>
          Sikat terpilih ({sel.size})
        </button>
        <button className={btnGhost} onClick={restore} disabled={busy || sel.size === 0}>
          Hidupkan lagi terpilih
        </button>
        <button className={btnGhost} onClick={selectActive}>
          Pilih semua yang aktif
        </button>
        <button className={btnGhost} onClick={selectDisabled}>
          Pilih yang sudah mati
        </button>
        {busy && <Spinner />}
      </div>
      <Err msg={err} />
      {results.length > 0 && (
        <div className={card}>
          <h3 className="text-slate-400 text-xs uppercase tracking-wide mb-2">Hasil terakhir</h3>
          <div className="space-y-1 text-sm font-mono">
            {results.map((r) => (
              <div key={r.package} className={r.ok ? "text-emerald-300" : "text-rose-300"}>
                {r.ok ? "✓" : "✗"} {r.package} — {r.message}
              </div>
            ))}
          </div>
        </div>
      )}
      <div className="space-y-4">
        {grouped.map(([cat, list]) => (
          <div key={cat} className={card}>
            <h3 className="font-semibold mb-2">{cat}</h3>
            <div className="grid grid-cols-1 md:grid-cols-2 gap-1">
              {list.map((it) => {
                const dim = !it.installed;
                return (
                  <label
                    key={it.package}
                    className={`flex items-center gap-3 text-sm rounded px-2 py-1.5 cursor-pointer hover:bg-slate-800/60 ${
                      dim ? "opacity-40" : ""
                    }`}
                  >
                    <input
                      type="checkbox"
                      className="accent-indigo-500"
                      checked={sel.has(it.package)}
                      onChange={() => toggle(it.package)}
                      disabled={!it.installed}
                    />
                    <span className="flex-1 min-w-0">
                      <span className="text-slate-200">{it.label}</span>
                      <span className="text-slate-500 text-xs ml-2">{it.package}</span>
                    </span>
                    {!it.installed ? (
                      <span className="text-xs text-slate-600">n/a</span>
                    ) : it.disabled ? (
                      <span className="text-xs text-rose-300/80">MATI</span>
                    ) : (
                      <span className="text-xs text-emerald-300/80">aktif</span>
                    )}
                  </label>
                );
              })}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

/* --------------------------------- Tune --------------------------------- */
function TuneTab({ serial }: { serial: string }) {
  const [apps, setApps] = useState<string[]>([]);
  const [pkg, setPkg] = useState("");
  const [log, setLog] = useState<string[]>([]);
  const [err, setErr] = useState("");

  useEffect(() => {
    (async () => {
      try {
        setApps(await api.userApps(serial));
      } catch (e) {
        setErr(String(e));
      }
    })();
  }, [serial]);

  const push = (s: string) => setLog((l) => [s, ...l].slice(0, 30));

  async function anim(scale: number) {
    try {
      push(await api.setAnimation(serial, scale));
    } catch (e) {
      setErr(String(e));
    }
  }
  async function refresh(rate: number) {
    try {
      push(await api.setRefresh(serial, rate));
    } catch (e) {
      setErr(String(e));
    }
  }
  async function restrict(restrict: boolean) {
    if (!pkg) return;
    try {
      const r = await api.restrictBackground(serial, pkg, restrict);
      push(`${r.ok ? "✓" : "✗"} ${r.package}: ${r.message}`);
    } catch (e) {
      setErr(String(e));
    }
  }

  return (
    <div className="space-y-4">
      <Err msg={err} />
      <div className={card}>
        <h3 className="font-semibold mb-3">Skala Animasi</h3>
        <div className="flex gap-2">
          <button className={btnGhost} onClick={() => anim(0.5)}>
            0.5x (ngebut)
          </button>
          <button className={btnGhost} onClick={() => anim(1.0)}>
            1.0x (normal)
          </button>
        </div>
      </div>
      <div className={card}>
        <h3 className="font-semibold mb-3">Refresh Rate</h3>
        <div className="flex gap-2">
          {[60, 90, 120].map((r) => (
            <button key={r} className={btnGhost} onClick={() => refresh(r)}>
              {r} Hz
            </button>
          ))}
        </div>
      </div>
      <div className={card}>
        <h3 className="font-semibold mb-3">Batasi Background App</h3>
        <div className="flex flex-wrap items-center gap-2">
          <select
            className="bg-slate-800 rounded-lg px-3 py-2 text-sm min-w-[260px]"
            value={pkg}
            onChange={(e) => setPkg(e.target.value)}
          >
            <option value="">— pilih app —</option>
            {apps.map((a) => (
              <option key={a} value={a}>
                {a}
              </option>
            ))}
          </select>
          <button className={btnPrimary} onClick={() => restrict(true)} disabled={!pkg}>
            Batasi
          </button>
          <button className={btnGhost} onClick={() => restrict(false)} disabled={!pkg}>
            Normal
          </button>
        </div>
      </div>
      {log.length > 0 && (
        <div className={card}>
          <h3 className="text-slate-400 text-xs uppercase tracking-wide mb-2">Log</h3>
          <div className="space-y-1 text-sm font-mono text-slate-300">
            {log.map((l, i) => (
              <div key={i}>{l}</div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}

/* --------------------------------- Crash -------------------------------- */
function CrashTab({ serial }: { serial: string }) {
  const [items, setItems] = useState<CrashReport[]>([]);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState("");

  async function run() {
    setBusy(true);
    setErr("");
    try {
      setItems(await api.analyzeCrash(serial));
    } catch (e) {
      setErr(String(e));
    }
    setBusy(false);
  }
  useEffect(() => {
    setItems([]);
    void run();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [serial]);

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-3">
        <button className={btnPrimary} onClick={run} disabled={busy}>
          Analisa Crash
        </button>
        {busy && <Spinner />}
      </div>
      <Err msg={err} />
      {!busy && items.length === 0 && <div className="text-slate-500 text-sm">Tidak ada crash terdeteksi.</div>}
      <div className="space-y-3">
        {items.map((c, i) => (
          <div key={i} className={card}>
            <div className="flex items-center justify-between gap-2">
              <div className="font-semibold text-rose-300">{c.process || "(proses tidak diketahui)"}</div>
              <div className="text-xs text-slate-500">{c.time}</div>
            </div>
            <div className="text-sm text-amber-200 mt-1 break-all">{c.exception || "(tanpa pesan)"}</div>
            {c.cause && <div className="text-sm text-rose-200 mt-1 break-all">Penyebab: {c.cause}</div>}
            {c.stack.length > 0 && (
              <details className="mt-2">
                <summary className="text-xs text-slate-400 cursor-pointer">Stack trace ({c.stack.length})</summary>
                <pre className="text-xs text-slate-400 mt-1 overflow-auto whitespace-pre-wrap">{c.stack.join("\n")}</pre>
              </details>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}

/* ---------------------------------- APK --------------------------------- */
function ApkTab() {
  const [path, setPath] = useState("");
  const [info, setInfo] = useState<ApkInfo | null>(null);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState("");

  async function run() {
    setBusy(true);
    setErr("");
    setInfo(null);
    try {
      setInfo(await api.inspectApk(path.trim()));
    } catch (e) {
      setErr(String(e));
    }
    setBusy(false);
  }

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap gap-2">
        <input
          className="flex-1 min-w-[300px] bg-slate-800 rounded-lg px-3 py-2 text-sm"
          placeholder="/path/ke/app.apk"
          value={path}
          onChange={(e) => setPath(e.target.value)}
        />
        <button className={btnPrimary} onClick={run} disabled={busy || !path.trim()}>
          Inspeksi
        </button>
        {busy && <Spinner />}
      </div>
      <Err msg={err} />
      {info && (
        <div className={`${card} space-y-2 text-sm`}>
          <Field k="Package" v={info.package} />
          <Field k="Nama" v={info.label} />
          <Field k="Versi" v={info.version} />
          <Field k="minSdk / targetSdk" v={`${info.min_sdk} / ${info.target_sdk}`} />
          <Field k="Ukuran" v={`${info.size_mb.toFixed(1)} MB`} />
          <Field k="Signer" v={info.signer || "tidak terbaca"} />
        </div>
      )}
    </div>
  );
}

/* -------------------------------- Console ------------------------------- */
function ConsoleTab({ serial }: { serial: string }) {
  const [cmd, setCmd] = useState("dumpsys battery");
  const [out, setOut] = useState("");
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState("");

  async function run() {
    setBusy(true);
    setErr("");
    try {
      setOut(await api.adbShell(serial, cmd));
    } catch (e) {
      setErr(String(e));
      setOut("");
    }
    setBusy(false);
  }

  return (
    <div className="space-y-3">
      <div className="flex flex-wrap gap-2">
        <input
          className="flex-1 min-w-[300px] bg-slate-800 rounded-lg px-3 py-2 text-sm font-mono"
          value={cmd}
          onChange={(e) => setCmd(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && run()}
        />
        <button className={btnPrimary} onClick={run} disabled={busy}>
          Jalankan
        </button>
        {busy && <Spinner />}
      </div>
      <Err msg={err} />
      <pre className="text-xs bg-slate-900 border border-slate-800 rounded-lg p-3 overflow-auto max-h-[60vh] whitespace-pre-wrap text-slate-300">
        {out || "(output kosong)"}
      </pre>
    </div>
  );
}

/* --------------------------------- App ---------------------------------- */
const TABS = [
  { id: "diagnose", label: "Diagnosa" },
  { id: "audit", label: "Audit" },
  { id: "debloat", label: "Debloat" },
  { id: "tune", label: "Tuning" },
  { id: "crash", label: "Crash" },
  { id: "apk", label: "APK" },
  { id: "console", label: "Console" },
] as const;
type TabId = (typeof TABS)[number]["id"];

export default function App() {
  const [devices, setDevices] = useState<Device[]>([]);
  const [serial, setSerial] = useState("");
  const [tab, setTab] = useState<TabId>("diagnose");
  const [err, setErr] = useState("");

  async function refreshDevices() {
    setErr("");
    try {
      const d = await api.listDevices();
      setDevices(d);
      const ready = d.find((x) => x.state === "device");
      if (!serial && ready) setSerial(ready.serial);
      if (serial && !d.some((x) => x.serial === serial && x.state === "device")) {
        setSerial(ready ? ready.serial : "");
      }
    } catch (e) {
      setErr(String(e));
    }
  }

  useEffect(() => {
    void refreshDevices();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const current = devices.find((d) => d.serial === serial);
  const online = current?.state === "device";

  return (
    <div className="h-full flex flex-col">
      <header className="border-b border-slate-800 bg-slate-950/80 px-5 py-3 flex flex-wrap items-center gap-3">
        <div className="flex items-center gap-2">
          <span className="text-xl">🤖</span>
          <div>
            <div className="font-bold leading-tight">OprekHP</div>
            <div className="text-[11px] text-slate-500 leading-tight">Android Tune-Up & Troubleshooting</div>
          </div>
        </div>

        <div className="flex items-center gap-2 ml-auto">
          <span className={`text-xs px-2 py-1 rounded ${online ? "bg-emerald-500/15 text-emerald-300" : "bg-slate-800 text-slate-400"}`}>
            {online ? "● terhubung" : "○ tidak ada perangkat"}
          </span>
          <select
            className="bg-slate-800 rounded-lg px-3 py-1.5 text-sm min-w-[220px]"
            value={serial}
            onChange={(e) => setSerial(e.target.value)}
          >
            <option value="">— pilih perangkat —</option>
            {devices.map((d) => (
              <option key={d.serial} value={d.serial}>
                {d.model || d.serial} {d.state !== "device" ? `(${d.state})` : ""}
              </option>
            ))}
          </select>
          <button className={btnGhost} onClick={() => void refreshDevices()}>
            ⟳
          </button>
        </div>
      </header>

      <nav className="flex gap-1 px-4 pt-3 border-b border-slate-800 bg-slate-950/40 flex-wrap">
        {TABS.map((t) => (
          <button
            key={t.id}
            onClick={() => setTab(t.id)}
            className={`px-3 py-1.5 text-sm rounded-t-lg ${
              tab === t.id ? "bg-slate-900 text-white border-x border-t border-slate-800" : "text-slate-400 hover:text-slate-200"
            }`}
          >
            {t.label}
          </button>
        ))}
      </nav>

      <main className="flex-1 overflow-auto p-5">
        <Err msg={err} />
        {!online ? (
          <div className="text-slate-400 text-sm space-y-2">
            <p className="text-slate-200 font-medium">Belum ada HP yang terhubung.</p>
            <ol className="list-decimal ml-5 space-y-1">
              <li>Nyalakan <b>USB debugging</b> di HP (Opsi Developer).</li>
              <li>Colok kabel USB data ke laptop.</li>
              <li>Terima popup “Allow USB debugging”.</li>
              <li>Tekan tombol ⟳ di kanan atas.</li>
            </ol>
            <p className="text-slate-500 text-xs mt-3">
              Pastikan `adb` terpasang di sistem (Android platform-tools).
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

      <footer className="border-t border-slate-800 px-5 py-2 text-[11px] text-slate-600 flex justify-between">
        <span>OprekHP v0.1.0 — Rust + Tauri v2</span>
        <span>Semua aksi reversible. Gunakan dengan tanggung jawab sendiri.</span>
      </footer>
    </div>
  );
}