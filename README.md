# OprekHP 🤖

**Android Tune-Up & Troubleshooting Toolkit** — desktop app (Rust + Tauri v2) untuk mendiagnosa, mengaudit keamanan, debloat, dan tuning HP Android lewat ADB. Dibuat biar tiap ada masalah gak perlu ngetik ulang perintah `adb`.

> Dibangun dari sesi "oprek HP" nyata: diagnosis lag/WiFi, audit malware, debloat Transsion, tuning refresh rate, dan analisa crash.

## ✨ Fitur

| Tab | Fungsi |
|-----|--------|
| **Diagnosa** | Storage, RAM, suhu/termal, WiFi, proses terberat — plus verdict otomatis (ok/warn/bad) |
| **Audit** | Deteksi app sideload, Accessibility Service, Device Admin, overlay, VPN, notif listener |
| **Debloat** | Katalog bloatware (Transsion/HiOS + umum), status per-app, **sikat** & **restore** (reversible) |
| **Tuning** | Skala animasi, refresh rate (60/90/120Hz), batasi background app |
| **Crash** | Baca buffer `logcat -b crash`, jelaskan `FATAL EXCEPTION` + stack trace |
| **APK** | Inspeksi APK: label, versi, minSdk, **signature** (deteksi repack) |
| **Console** | Jalankan perintah `adb shell` bebas |

## 🧱 Tech Stack

- **Backend**: Rust + [Tauri v2](https://v2.tauri.app) — spawn `adb`, parsing output, `spawn_blocking` biar UI gak freeze
- **Frontend**: React 18 + TypeScript + Vite + Tailwind CSS
- **Tools**: `aapt2` & `apksigner` (Android build-tools) untuk inspeksi APK

## 📋 Prasyarat

1. **Rust** (stable) — https://rustup.rs
2. **Node.js** 18+ & npm
3. **Android platform-tools** (`adb` ada di `PATH`)
4. **Android build-tools** (`aapt2`, `apksigner`) — lewat Android Studio/SDK, atau set `ANDROID_HOME`
5. Di Linux: `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`

## 🚀 Menjalankan (dev)

```bash
npm install
npm run tauri dev
```

## 📦 Build release

```bash
npm run tauri build
```

Hasil installer ada di `src-tauri/target/release/bundle/`.

## 🗂️ Struktur

```
├── src/                  # Frontend React
│   ├── App.tsx           # UI + semua tab
│   └── api.ts            # wrapper invoke + tipe
├── src-tauri/
│   ├── src/
│   │   ├── main.rs       # entry + daftar command
│   │   ├── adb.rs        # runner adb & parsing device
│   │   ├── diag.rs       # diagnosa
│   │   ├── audit.rs      # audit keamanan
│   │   ├── debloat.rs    # katalog + apply/restore
│   │   ├── perf.rs       # animasi/refresh/bg restrict
│   │   ├── crash.rs      # parser logcat crash
│   │   ├── apk.rs        # inspeksi APK (aapt2/apksigner)
│   │   └── models.rs     # tipe data
│   ├── Cargo.toml
│   └── tauri.conf.json
└── package.json
```

## 🔒 Catatan keamanan & etika

- Semua aksi **reversible** (debloat pakai `pm disable-user`, bisa `restore`).
- App **tidak** mengirim data ke mana pun — semua jalan lokal via ADB.
- Gunakan **hanya di perangkat milik sendiri** atau yang lo punya izin.
- Beberapa aksi (disable app sistem) bisa memengaruhi fitur HP — baca dulu apa yang dipilih.

## 📄 Lisensi

MIT — bebas dipakai & dimodifikasi. (Tambahkan file `LICENSE` kalau mau publish.)