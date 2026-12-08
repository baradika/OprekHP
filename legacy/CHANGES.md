# Oprek HP — Tecno Spark 20 Pro (TECNO KJ6, Android 13 / HiOS)

Serial ADB: 1156037414000370 | Chipset: MediaTek MT6789 (Helio G99)

## Hasil diagnosa
- Storage 38% (142GB kosong) → BUKAN penyebab lemot
- RAM 12GB, ~6GB available → cukup
- Suhu CPU 44°C, throttling status 0 → BUKAN panas
- **Penyebab lemot:** tumpukan service bloat Transsion + banyak app background
- Firmware build 2025-09-08, patch 2025-10-01 → firmware relatif baru (basis Android 13)

## WiFi "starting up"/"Something went wrong"
- Bug stack WiFi HiOS: interface muter `INTERFACE_DISABLED → DISCONNECTED → scan`
- Error HAL berulang: `wifi_get_link_stats: result=-1`, `err=-14`, hostapd HAL absen
- Firmware WiFi 2024-07-15 vs ROM 2025-09 (jomplang)

## Audit keamanan (hasil: BERSIH)
- Device Admin: kosong
- Accessibility Service: TIDAK ada yang aktif
- Notification listener: hanya Google/Transsion resmi
- VPN aktif: tidak ada
- Sideload: hanya tool sendiri (MT Manager, Termux, app ujian)
- **Perlu dicek user:** `com.pallo.passiontimerscoped` = app "YPT" (izin overlay, package aneh)

## Yang sudah dilakuin
1. `am force-stop com.bytedance.snail` (app "Whee", pemakan 1GB RAM)
2. Animasi → 0.5x (window/transition/animator)
3. Debloat: 32 app dinonaktifkan (`pm disable-user`) + 2 di-uninstall-user
   (total disabled di HP = 36, karena 4 sudah disabled bawaan: chrome, voicecommand,
    scorpio, gms.supervision — BUKAN gw)
4. Whee di-restrict: `appops RUN_ANY_IN_BACKGROUND ignore` + standby bucket `restricted`
5. Force 120Hz: min_refresh_rate=120, peak_refresh_rate=120, tran_refresh_mode=120
6. Reboot + verifikasi: bloat TIDAK balik, security (lockscreen/applock/faceid) tetap ON
7. Buang app "YPT" (`com.pallo.passiontimerscoped`): `pm uninstall --user 0`
8. WiFi clean restart stack: `svc wifi disable/enable`
9. Restrict background (appops ignore + standby restricted): Instagram, Threads,
   Facebook, TikTok, TikTok livewallpaper, Whee

### Cara BALIKIN restrict background app
```
adb shell cmd appops set <pkg> RUN_ANY_IN_BACKGROUND allow
adb shell am set-standby-bucket <pkg> active
```
App yg di-restrict: com.bytedance.snail, com.instagram.android, com.instagram.barcelona,
com.facebook.katana, com.ss.android.ugc.trill, com.ss.android.ugc.tiktok.livewallpaper

### Cara BALIKIN semua
```
./debloat.sh restore          # aktifkan lagi 36 app bloat
adb shell pm install-existing --user 0 com.transsion.aivoiceassistant
adb shell pm install-existing --user 0 com.transsion.manualguide
```
Restore animasi: `adb shell settings put global window_animation_scale 1.0` (dst.)

## Tindak lanjut
- **Reboot** → `adb reboot` (wajib biar proses bloat hilang total)
- Tentukan app "YPT" (`com.pallo.passiontimerscoped`): simpen atau buang
- Opsi WiFi: `./diag.sh` + reset network / clean restart stack
- Opsi layar: force 120Hz (matiin smart switch)
- Opsi: restrict background app berat (Instagram/Threads/FB/TikTok)

## Tema HyperOS (launcher)
- POCO Launcher (com.mi.android.globallauncher, v5.39.35, minSdk33, signed miui@xiaomi.com)
  di-download via Aptoide (APKMirror/APKPure diblok di jaringan ini; apkeep Google Play
  butuh AAS token). File: /tmp/opencode/pochp/poco-launcher.apk
- Sudah di-set sebagai launcher default.
- BALIKIN ke HiOS: adb shell cmd package set-home-activity \
    com.transsion.hilauncher/com.android.quickstep.src.com.android.launcher3.uioverrides.QuickstepLauncher

## File di folder ini
- `diag.sh`      — diagnosa cepat HP (device, RAM, storage, thermal, wifi)
- `audit.sh`     — audit keamanan + inventaris app
- `debloat.sh`   — disable/restore bloatware
- `diag-report-*/`, `audit-*/` — hasil snapshot
