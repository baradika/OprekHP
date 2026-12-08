# OprekHP

**Android tune-up and troubleshooting toolkit** — a desktop app for diagnosing, auditing, debloating, and tuning Android devices over ADB. Built with **Rust + Tauri v2** and a **React** front end.

![Rust](https://img.shields.io/badge/Rust-1.77%2B-orange)
![Tauri](https://img.shields.io/badge/Tauri-2.x-24C8DB)
![React](https://img.shields.io/badge/React-18-61DAFB)
![License](https://img.shields.io/badge/License-MIT-green)

OprekHP was born from a real troubleshooting session: a sluggish phone with a flaky Wi-Fi stack, a pile of carrier/OEM bloatware, and an app silently hogging RAM. Instead of memorizing a dozen `adb` incantations every time, this app puts those workflows behind a clean interface.

## Features

| Tab | What it does |
|-----|--------------|
| **Diagnose** | Storage, RAM, thermal zones, Wi-Fi, and top CPU processes with automatic `ok` / `warn` / `bad` verdicts |
| **Audit** | Detects sideloaded apps, enabled accessibility services, device admins, overlay permissions, and always-on VPNs |
| **Debloat** | Curated catalog of preinstalled OEM packages with live status, one-click **clean** and reversible **restore** |
| **Tune** | Animation scale, display refresh rate (60/90/120 Hz), and per-app background restriction |
| **Crash** | Parses the logcat crash buffer into readable `FATAL EXCEPTION` reports with causes and stack traces |
| **APK** | Inspects label, version, min/target SDK, and the signing certificate (repack detection) |
| **Console** | Run arbitrary `adb shell` commands |

## Tech stack

- **Backend:** Rust + [Tauri v2](https://v2.tauri.app) — spawns `adb`, parses output, and runs blocking work on a worker thread so the UI stays responsive.
- **Frontend:** React 18, TypeScript, Vite, Tailwind CSS.
- **APK inspection:** Android build-tools (`aapt2`, `apksigner`).

## Prerequisites

1. **Rust** (stable) — https://rustup.rs
2. **Node.js** 18+ and npm
3. **Android platform-tools** — `adb` available on `PATH`
4. **Android build-tools** — `aapt2` and `apksigner`. Either put them on `PATH` or set `ANDROID_HOME`
5. **Linux system libraries** (for the Tauri webview):
   ```bash
   sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev \
     libayatana-appindicator3-dev librsvg2-dev
   ```

## Getting started

```bash
# install frontend dependencies
npm install

# run in development (hot reload)
npm run tauri dev
```

### Build a release bundle

```bash
npm run tauri build
```

Installers are written to `src-tauri/target/release/bundle/`.

## Usage

1. Enable **USB debugging** on the phone (Developer options).
2. Connect it with a USB data cable and accept the authorization prompt.
3. Open OprekHP and press **⟳** to detect the device.
4. Use the tabs to diagnose, audit, debloat, or tune.

## Project structure

```
├── src/                     # React front end
│   ├── App.tsx              # UI and all tabs
│   ├── api.ts               # typed Tauri command wrappers
│   └── main.tsx
├── src-tauri/               # Rust backend
│   ├── src/
│   │   ├── main.rs          # entry point + command registry
│   │   ├── adb.rs           # adb runner and device parsing
│   │   ├── diag.rs          # diagnostics
│   │   ├── audit.rs         # security audit
│   │   ├── debloat.rs       # catalog, apply, restore
│   │   ├── perf.rs          # animation / refresh / background
│   │   ├── crash.rs         # logcat crash parser (+ tests)
│   │   ├── apk.rs           # APK inspection via aapt2/apksigner
│   │   └── models.rs        # shared data types
│   ├── capabilities/        # Tauri v2 permissions
│   ├── Cargo.toml
│   └── tauri.conf.json
└── package.json
```

## How it works

OprekHP never bundles or re-implements the Android stack. Each action maps to a well-known ADB command (`pm disable-user`, `dumpsys thermalservice`, `cmd appops set`, `logcat -b crash`, …). The Rust layer runs these commands, parses their output into typed structs, and the React UI renders the result.

## Safety and reversibility

- Debloating uses `pm disable-user`, which is fully reversible from the **Debloat** tab (`Restore selected`).
- Nothing is sent anywhere; every command runs locally through `adb`.
- Use this only on devices you own or are authorized to manage. Disabling system packages can affect device features — review your selection first.

## Contributing

Contributions are welcome. Please run the checks before opening a PR:

```bash
npm run build
cd src-tauri && cargo fmt --all -- --check && cargo clippy --all-targets && cargo test
```

## License

Distributed under the MIT License. See [`LICENSE`](LICENSE) for details.