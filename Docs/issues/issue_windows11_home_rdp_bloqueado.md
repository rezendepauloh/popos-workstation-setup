🌐 **Language / Idioma:** **English** | [Português (PT-BR)](issue_windows11_home_rdp_bloqueado.pt-BR.md)

# 🖥️ Issue: RDP Port (3389) Unreachable on Remote Windows 11 (Home Edition) — ✅ Resolved

## 📌 Context & Symptoms

- **Scenario:** Remote access from Pop!_OS to the local network Windows 11 laptop/PC via `util/remote-devices/win_remote.sh` and the **Devices (Network)** tab in `workstation-hub`.
- **Observed Behavior:**
  - ICMP Ping and **OpenSSH (port 22)** work normally after setting the network profile to `Private`, configuring `administrators_authorized_keys` with universal SIDs (`*S-1-5-32-544` / `*S-1-5-18`), and allowing the rule in the Firewall.
  - Even after enabling `fDenyTSConnections = 0`, starting `TermService`, and creating the Firewall rule for port `3389`, the **RDP (3389)** port remains closed/unreachable.

---

## 🔍 Root Cause

- **Windows 11 Home** editions do not include the native Remote Desktop server (RDP host) enabled for incoming connections — the feature is restricted to **Pro / Enterprise** editions.

---

## ✅ Applied Solution (Resolved)

1. **Maintenance & Cleanup (100% operational via SSH):**
   - All status, disk, `%TEMP%`/Recycle Bin cleanup, `winget upgrade`, and Wake-on-LAN routines work normally via OpenSSH (port `22`).
2. **Graphical Screen Control via Sunshine + Moonlight (in use):**
   - Installed **Sunshine** on Windows 11 (`winget install LizardByte.Sunshine`) and the **Moonlight** client (`com.moonlight_stream.Moonlight`) on Pop!_OS (integrated into [`scripts/18_jogos_performance.sh`](../../scripts/18_jogos_performance.sh), [`util/remote-devices/win_remote.sh`](../../util/remote-devices/win_remote.sh) with `--moonlight`, and the **Open Screen (Moonlight)** button in `workstation-hub`).
