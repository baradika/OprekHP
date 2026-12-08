#!/usr/bin/env bash
# diag.sh — Diagnosa Tecno Spark 20 Pro (HiOS / Android) via ADB
# Usage: ./diag.sh            -> semua diagnosa
#        ./diag.sh logcat     -> streaming logcat WiFi (Ctrl+C buat stop)

set -uo pipefail
OUT="./diag-report-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$OUT"
log(){ printf '\n\033[1;36m=== %s ===\033[0m\n' "$1"; }
run(){ local name="$1"; shift; log "$name"; "$@" 2>&1 | tee "$OUT/$name.txt"; }

if ! adb get-state >/dev/null 2>&1; then
  echo "HP belum kedeteksi di ADB. Cek: kabel data, USB debugging nyala, popup 'Allow' di HP."
  exit 1
fi

if [ "${1:-}" = "logcat" ]; then
  echo ">> Streaming logcat (WiFi). Cabut/nyalain WiFi di HP buat trigger errornya. Ctrl+C stop."
  exec adb logcat -v time | grep -iE 'wifi|wlan|wpa|supplicant|netd|connectivity|hang|timeout|error|fatal'
fi

echo "Device: $(adb shell getprop ro.product.model | tr -d '\r') | Serial: $(adb get-serialno)"

run "device-info" bash -c '
  echo "Model        : $(adb shell getprop ro.product.model | tr -d "\r")"
  echo "Brand        : $(adb shell getprop ro.product.brand | tr -d "\r")"
  echo "Product      : $(adb shell getprop ro.product.name | tr -d "\r")"
  echo "Android      : $(adb shell getprop ro.build.version.release | tr -d "\r")  (SDK $(adb shell getprop ro.build.version.sdk | tr -d "\r"))"
  echo "HiOS         : $(adb shell getprop ro.build.display.id | tr -d "\r")"
  echo "Build type   : $(adb shell getprop ro.build.type | tr -d "\r")"
  echo "Patch level  : $(adb shell getprop ro.build.version.security_patch | tr -d "\r")"
  echo "Fingerprint  : $(adb shell getprop ro.build.fingerprint | tr -d "\r")"
  echo "Uptime       : $(adb shell uptime | tr -d "\r")"
'

run "storage" bash -c 'adb shell df -h | grep -vE "^Filesystem" | head -40'
run "meminfo" bash -c 'adb shell cat /proc/meminfo | head -12'

run "top-cpu" bash -c 'adb shell top -b -n 1 -o %CPU,RES,%MEM,ARGS 2>/dev/null | head -25'
run "running-apps"  bash -c 'adb shell ps -A -o PID,PPID,VSZ,RSS,%CPU,NAME 2>/dev/null | sort -k5 -nr | head -30'

run "battery-temp" bash -c 'adb shell dumpsys battery | grep -iE "level|temperature|health|status"'

run "wifi-status" bash -c 'adb shell dumpsys wifi | grep -iE "Wi-Fi is|mWifi|state=|supplicant|enabled|curState" | head -30'

run "gservices" bash -c 'adb shell getprop | grep -iE "mediatek|wlan|wifi" | head -30'

run "cached-errors" bash -c 'adb logcat -d -t 800 2>/dev/null | grep -iE "wifi|wlan|fatal|anr|watchdog|lowmemory|Killed|GC " | tail -60'

echo
echo ">> Selesai. Semua hasil ada di folder: $OUT"
echo ">> Kalau mau lihat error WiFi live: ./diag.sh logcat"
