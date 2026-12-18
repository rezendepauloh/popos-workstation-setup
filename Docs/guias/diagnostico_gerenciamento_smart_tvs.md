🌐 **Language / Idioma:** **English** | [Português (PT-BR)](diagnostico_gerenciamento_smart_tvs.pt-BR.md)

# 📺 Smart TVs & Projectors Diagnostics & Management (CLI + Workstation Hub)

> Complete technical guide for monitoring, app analysis, sideloading, and preventive maintenance of **Samsung Smart TVs (Tizen)**, **Samsung The Freestyle Projector (Tizen)**, and **SEMP Smart TV (Google TV / Android TV)** via CLI ([`util/remote-devices/tv_diagnostics.py`](../../util/remote-devices/tv_diagnostics.py)) and the **📺 TVs & Diagnostics** tab of [`workstation-hub`](../../workstation-hub).

---

## 🎯 1. Architecture Overview

Following this repository's principle of **strict decoupling (CLI ↔ GUI)**:
- **Standalone CLI Engine:** [`util/remote-devices/tv_diagnostics.py`](../../util/remote-devices/tv_diagnostics.py) — implemented using the Python 3 standard library (zero external dependencies), natively speaking:
  - **Samsung Tizen:** REST API (`:8001/api/v2/`), RFC6455 WebSocket (remote control), **native Python SDB (`:26101`)** for capabilities, `vd_applist`, `was_execute`, `kill`, `vd_appinstall`, and `vd_appuninstall`, plus Wake-on-LAN (UDP port 9).
  - **Google TV / Android TV (SEMP):** Google Cast Eureka (`:8008/setup/eureka_info`), Android TV Remote port probing (`:6466`/`:6467`), **ADB Wi-Fi (`:5555`)** for RAM, `/data` storage, app list, `am force-stop`, `pm trim-caches`, `adb install`/`uninstall`, and `input keyevent`, plus Wake-on-LAN.
- **COSMIC Graphical Interface:** **📺 TVs & Diagnostics** tab ([`views/tvs.rs`](../../workstation-hub/src/views/tvs.rs) + [`services/tv_diag_service.rs`](../../workstation-hub/src/services/tv_diag_service.rs)), which consumes the CLI utility's `--json` output and renders:
  - Overview of all 3 TVs (online/offline, LAN latency, `0..100` health score, and selector cards);
  - **Native COSMIC Charts (`charts.rs`):** *Donut Gauges* for Health and Active Apps/Disk, *Segmented Bar* for distribution (Official Store vs. Dev Mode vs. Unused), *Usage Bars* for **Top Most-Used Apps** and **Largest Apps by Storage**, plus RAM and `/data` bars (Android TV via ADB);
  - **Smart automatic alerts:** detection of duplicate apps, accumulation of 0-use apps, Developer Mode `Host PC IP` mismatch, critical storage, and SDB/ADB activation instructions;
  - **App Manager + Package Installer:** search/filters (*All / Most used / Unused / Dev Mode*), remote app launch, termination (`kill`/`force-stop`), Dev Mode app uninstallation, and local package installer (signed `.wgt` for Tizen / `.apk` for Android TV).

---

## ⚙️ 2. Configuration in `.env` (Zero Hardcoded Data)

All TVs are configured in the `.env` file at the repository root (also safely editable via the **Settings** tab of `workstation-hub` with `chmod 0600`):

```bash
# Primary Samsung Smart TV (Tizen)
REMOTE_TV_LABEL="Smart TV Samsung"
REMOTE_TV_IP="192.168.0.x"
REMOTE_TV_MAC="AA:BB:CC:DD:EE:FF"

# Samsung The Freestyle Projector (Tizen)
REMOTE_PROJECTOR_LABEL="Projetor Samsung"
REMOTE_PROJECTOR_IP="192.168.0.y"
REMOTE_PROJECTOR_MAC="AA:BB:CC:DD:EE:FF"

# SEMP Smart TV / Secondary Monitor (Google TV / Android TV)
SEMP_REMOTE_TV_LABEL="Smart TV SEMP (Google TV)"
SEMP_REMOTE_TV_IP="192.168.0.z"
SEMP_REMOTE_TV_MAC="AA:BB:CC:DD:EE:FF"
SEMP_REMOTE_TV_ADB_PORT="5555"
```

---

## 🖥️ 3. Terminal Usage (CLI)

```bash
# Complete human-readable diagnostics of all 3 TVs in parallel
./util/remote-devices/tv_diagnostics.py --target all

# Structured JSON diagnostics (consumed by workstation-hub)
./util/remote-devices/tv_diagnostics.py --target all --json

# Diagnose only a specific TV (tv | projector | semp)
./util/remote-devices/tv_diagnostics.py --target projector
./util/remote-devices/tv_diagnostics.py --target semp

# Launch an app remotely (numeric hub_id via REST :8001 or tizen_id/package)
./util/remote-devices/tv_diagnostics.py --target projector --action launch --app 111299001912

# Kill a frozen app (SDB on Tizen / ADB on SEMP)
./util/remote-devices/tv_diagnostics.py --target projector --action kill --app AprZAARz4r

# Install local package (signed .wgt on Tizen / .apk on SEMP)
./util/remote-devices/tv_diagnostics.py --target projector --action install --package /caminho/app.wgt
./util/remote-devices/tv_diagnostics.py --target semp --action install --package /caminho/app.apk

# Uninstall Developer Mode app (SDB) or Android app (ADB)
./util/remote-devices/tv_diagnostics.py --target projector --action uninstall --app FreeMyTVio

# Clear global cache on SEMP (via ADB pm trim-caches)
./util/remote-devices/tv_diagnostics.py --target semp --action clear-cache

# Wake-on-LAN and remote keys
./util/remote-devices/tv_diagnostics.py --target tv --action wol
./util/remote-devices/tv_diagnostics.py --target tv --action key --key KEY_MUTE
```

---

## 🔐 4. Capabilities and Limitations by Platform

| Feature | Samsung Tizen (without Dev Mode) | Samsung Tizen (with Dev Mode / SDB) | SEMP Google TV (without ADB) | SEMP Google TV (with ADB `:5555`) |
| :--- | :---: | :---: | :---: | :---: |
| Ping, latency, model, OS, and ports | ✅ (`:8001`) | ✅ (`:8001` + `:26101`) | ✅ (`:8008` / `:6466`) | ✅ |
| Wake-on-LAN | ✅ | ✅ | ✅ | ✅ |
| Remote control (Power, Vol, Home...) | ✅ (`:8001`) | ✅ (`:8001`) | ⚠️ (requires Remote v2 pairing) | ✅ (`input keyevent`) |
| List apps, sizes, and usage | ❌ | ✅ (`0 vd_applist`) | ❌ | ✅ (`pm list packages -3`) |
| Monitor RAM & `/data` Disk | ❌ | ❌ *(blocked by sdbd)* | ❌ | ✅ |
| Launch apps remotely | ✅ *(via REST `hub_id`)* | ✅ *(REST + SDB)* | ❌ | ✅ (`monkey`) |
| Install / Uninstall Dev Mode apps | ❌ | ✅ (signed `.wgt`) | ❌ | ✅ (`.apk`) |
| Uninstall official store apps | ❌ *(use remote)* | ❌ *(blocked by Tizen)* | ❌ | ✅ (`adb uninstall`) |
| Clear cache remotely | ❌ *(use Device Care)* | ❌ *(blocked by Tizen)* | ❌ | ✅ (`pm trim-caches`) |

---

## 🧹 5. Preventive Maintenance & Enabling Developer Mode

### Samsung Tizen (Smart TV & The Freestyle)
1. **Enable Developer Mode (optional, for deep diagnostics):** open **Apps** → enter `1 2 3 4 5` on the remote → enable **Developer Mode** → enter **this workstation's LAN IP** in *Host PC IP* → reboot the TV.
2. **Clear cache without losing logins:** *Settings → Support → Device Care → Start Device Care* and *Manage Storage → App → View Details → Clear Cache*.
3. **Cold Reboot (clears 100% of RAM):** while the TV/projector is on, hold the **Power** button on the remote control for **~5 seconds** until it reboots showing the Samsung logo.

### SEMP (Google TV / Android TV)
1. **Enable ADB Wi-Fi (`:5555`):** *Settings → Device Preferences → About* → click **7 times** on *Build/Version* → go back to *Developer options* → enable **USB debugging** (accept the *"Always allow from this computer"* prompt on first connection).
2. **Cache cleanup:** use the **Clear Cache (ADB)** button in the **TVs & Diagnostics** tab (runs `pm trim-caches`), or manually in *Settings → Storage → Cached data*.
