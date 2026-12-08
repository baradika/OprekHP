#!/usr/bin/env bash
# audit.sh — Audit keamanan ringan + inventaris app (Tecno HiOS, tanpa root)
set -uo pipefail
OUT="./audit-$(date +%Y%m%d-%H%M%S)"; mkdir -p "$OUT"
log(){ printf '\n\033[1;36m=== %s ===\033[0m\n' "$1"; }

log "Dump semua metadata paket (1x, agak besar)"
adb shell dumpsys package > "$OUT/packages_dump.txt" 2>/dev/null
adb shell dumpsys activity services > "$OUT/services_dump.txt" 2>/dev/null
adb shell pm list packages -3 > "$OUT/third_party.txt"
adb shell pm list packages -s > "$OUT/system.txt"
adb shell pm list packages -d > "$OUT/disabled.txt"
adb shell pm list packages -u > "$OUT/all_incl_uninstalled.txt"
echo "  packages_dump.txt: $(wc -l < "$OUT/packages_dump.txt") baris"

log "1) App yang DI-SIDELOAD (installer null/kosong) — kandidat virus"
awk '
  /^  Package \[/ { name=$2; sub(/^\[/,"",name); sub(/\]$/,"",name); inst="(belum)" }
  /installerPackageName=/ { inst=$0; sub(/.*installerPackageName=/,"",inst) }
  /^  Package \[/ { if (prev!="" && prev_inst=="null") print prev; prev=name; prev_inst="?" }
  { }
' "$OUT/packages_dump.txt" >/dev/null
# parse sederhana & andal: pair Package[] dgn installerPackageName berikutnya
python3 - "$OUT/packages_dump.txt" <<'PY'
import sys,re
txt=open(sys.argv[1],errors='ignore').read()
blocks=re.split(r'\n  Package \[', txt)
rows=[]
for b in blocks[1:]:
    name=b.split(']',1)[0]
    m=re.search(r'installerPackageName=(\S+)', b)
    inst=m.group(1) if m else None
    m2=re.search(r'versionName=(\S+)', b)
    ver=m2.group(1) if m2 else '?'
    m3=re.search(r'(?:firstInstallTime|firstInstallTime)=(\S+ \S+)', b)
    fit=m3.group(1) if m3 else '?'
    sysf='SYSTEM' if re.search(r'flags=\[[^\]]*SYSTEM', b) else ''
    rows.append((name,inst,ver,fit,sysf))
nul=[r for r in rows if r[1] in (None,'null')]
print(f"  Total paket: {len(rows)} | installer null (sideload/aneh): {len(nul)}")
print("  --- installer NULL (perhatiin!) ---")
for n,i,v,f,s in nul: print(f"    {n:55} ver={v:12} install={f} {s}")
PY

log "2) App sideloaded TAPI installer normal (pernah update via store) — daftar third-party"
cat "$OUT/third_party.txt"

log "3) Device Admin aktif (sering dipakai malware kunci-kunci)"
adb shell dumpsys device_policy 2>/dev/null | grep -iE "Admin|Active|package" | head -20

log "4) Accessibility Service aktif (BIG red flag kalau asing)"
adb shell settings get secure enabled_accessibility_services
echo "--- default:"
adb shell settings get secure accessibility_enabled

log "5) Notification Listener aktif"
adb shell settings get secure enabled_notification_listeners

log "6) VPN aktif / always-on"
adb shell settings get secure always_on_vpn_app
adb shell dumpsys connectivity 2>/dev/null | grep -iE "vpn" | head -10

log "7) App yang pegang izin SYSTEM_ALERT_WINDOW (overlay iklan)"
adb shell cmd appops query-op SYSTEM_ALERT_WINDOW allow 2>/dev/null

log "8) App yang bisa INSTALL paket lain (REQUEST_INSTALL_PACKAGES)"
grep -B30 "android.permission.REQUEST_INSTALL_PACKAGES: granted=true" "$OUT/packages_dump.txt" | grep -E "Package \[" | sed 's/.*Package \[//;s/\].*//' | sort -u

log "9) Service background yang lagi jalan (top-level)"
grep -oE "ServiceRecord\{[^}]* u0 [^ }]+" "$OUT/services_dump.txt" | sed 's/.*u0 //' | sort | uniq -c | sort -rn | head -30

echo; echo ">> Hasil di: $OUT"
