#!/usr/bin/env bash
# debloat.sh — Disable bloatware Transsion/HiOS + telemetry (reversible: ./debloat.sh restore)
set -uo pipefail

# --- daftar bloat (SEMUA reversible dgn `pm enable`) ---
BLOAT=(
  # Toko/servis & konten Transsion
  com.transsnet.store
  com.afmobi.palmplay
  com.transsion.magazineservice.hios
  com.transsion.tabe
  com.transsion.trancare
  com.transsion.tranengine
  com.transsion.tecnospot
  # AI / asisten Transsion
  com.transsion.kolun.assistant
  com.transsion.kolun.aiservice
  com.transsion.aivoiceassistant
  com.hoffnung
  com.transsion.uxdetector
  # Panel/cleaner/UI ekstra
  com.transsion.smartpanel
  com.transsion.phonemaster
  com.transsion.videocallenhancer
  com.transsion.dynamicbar
  # Tema/avatar/iot/childmode
  com.transsion.aiwallpaper
  com.transsion.avatar
  com.transsion.magicfont
  com.transsion.childmode
  com.transsion.iotservice
  com.transsion.zahooc
  # Panduan/telemetry/logging
  com.transsion.manualguide
  com.transsion.guideservice
  com.transsion.statisticalsales
  com.idea.questionnaire
  com.transsion.agingfunction
  com.debug.loggerui
  com.mediatek.mdmlsample
  com.mediatek.engineermode
  # Helper pihak ketiga bawaan
  com.skyroam.silverhelper
  com.rlk.weathers
  com.xui.xhide
)

restore(){ echo ">> RESTORE (enable semua)"; for p in "${BLOAT[@]}"; do
  r=$(adb shell "pm enable --user 0 $p" 2>&1 | tr -d '\r'); echo "  $p -> $r"; done; adb shell "am force-stop com.transsion.hilauncher"; exit 0; }
[ "${1:-}" = "restore" ] && restore

echo "=== SEBELUM ==="
echo "  free : $(adb shell 'grep MemAvailable /proc/meminfo' | tr -d '\r')"
echo "  proc : $(adb shell 'ls /proc | grep -c ^[0-9]' | tr -d '\r') proses"
echo "  svc  : $(adb shell 'dumpsys activity services 2>/dev/null | grep -c ServiceRecord' | tr -d '\r') service aktif"

echo; echo "=== MENONAKTIFKAN ==="
ok=0; skip=0; fail=0
for p in "${BLOAT[@]}"; do
  if ! adb shell "pm list packages $p" 2>/dev/null | grep -q "$p"; then
    printf '  [lewati] %s (tidak ada)\n' "$p"; skip=$((skip+1)); continue
  fi
  out=$(adb shell "pm disable-user --user 0 $p" 2>&1 | tr -d '\r')
  if echo "$out" | grep -qiE 'new state: disabled|disabled-user'; then
    printf '  [OK]     %s\n' "$p"; ok=$((ok+1))
  else
    printf '  [GAGAL]  %s -> %s\n' "$p" "$out"; fail=$((fail+1))
  fi
done
echo "  Ringkas: OK=$ok  lewati=$skip  gagal=$fail"

# matikan proses yang masih nyangkut
for p in com.transsnet.store com.transsion.tabe com.transsion.trancare com.transsion.kolun.assistant com.transsion.magazineservice.hios com.hoffnung com.transsion.smartpanel; do adb shell "am force-stop $p" >/dev/null 2>&1; done

echo; echo "=== SESUDAH ==="
echo "  free : $(adb shell 'grep MemAvailable /proc/meminfo' | tr -d '\r')"
echo "  proc : $(adb shell 'ls /proc | grep -c ^[0-9]' | tr -d '\r') proses"
echo "  svc  : $(adb shell 'dumpsys activity services 2>/dev/null | grep -c ServiceRecord' | tr -d '\r') service aktif"
echo; echo ">> Reboot HP biar bersih total: adb reboot"
echo ">> Batalin semua: ./debloat.sh restore"
