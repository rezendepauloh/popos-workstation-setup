🌐 **Language / Idioma:** **English** | [Português (PT-BR)](controle_remoto_dispositivos_rede.pt-BR.md)

# 🌐 Guide: Remote Control & Maintenance of Network Devices (`util/remote-devices/`)

> Local network (LAN + Tailscale) automation and remote control hub directly from **Pop!_OS 24.04 LTS**, via standard terminal or the **Devices (Network)** tab of **Workstation & Homelab Hub**.

---

## 🔒 1. Secure Configuration (`.env`)

All IPs, hostnames, MACs, and tokens live exclusively in the local `.env` file (protected with `chmod 600` and ignored by Git). Use the **Settings → `.env` Editor** tab in the Hub or fill in the devices section based on [`.env.example`](../../.env.example):

- `REMOTE_WIN_LAN_HOST` / `REMOTE_WIN_TS_HOST` / `REMOTE_WIN_USER` / `REMOTE_WIN_MAC`
- `REMOTE_ANDROID_LAN_HOST` / `REMOTE_ANDROID_TS_HOST` / `REMOTE_ANDROID_PORT` (default `5555`)
- `REMOTE_TV_IP` / `REMOTE_TV_MAC` / `REMOTE_PROJECTOR_IP` / `REMOTE_PROJECTOR_MAC`
- `HA_URL` / `HA_TOKEN` / `HA_ALEXA_NOTIFY_SERVICE`

---

## 💻 2. Remote Windows 11 (`win_remote.sh`)

### One-time setup on Windows 11 (PowerShell as Administrator)
Run the command below on Pop!_OS to generate the exact snippet with this machine's SSH public key:

```bash
./util/remote-devices/win_remote.sh --setup-ssh-cmd
```

In Windows 11 **Administrator PowerShell**, also make sure to set the network profile to **Private** and open the ports in the Firewall (using universal SIDs `*S-1-5-32-544` and `*S-1-5-18` so it works on Portuguese Windows):

```powershell
# Perfil de rede Particular + Firewall OpenSSH (porta 22)
Get-NetConnectionProfile | Set-NetConnectionProfile -NetworkCategory Private
New-NetFirewallRule -Name 'OpenSSH-Server-In-TCP' -DisplayName 'OpenSSH Server (sshd)' -Enabled True -Direction Inbound -Protocol TCP -Action Allow -LocalPort 22 -Profile Any -ErrorAction SilentlyContinue

# Habilitar RDP (porta 3389 — requer Windows 11 Pro/Enterprise; no Home use RustDesk ou Sunshine)
Set-ItemProperty -Path 'HKLM:\System\CurrentControlSet\Control\Terminal Server' -Name "fDenyTSConnections" -Value 0
Set-Service -Name TermService -StartupType Automatic
Start-Service TermService
New-NetFirewallRule -Name 'RDP-3389-TCP' -DisplayName 'RDP TCP 3389' -Enabled True -Direction Inbound -Protocol TCP -Action Allow -LocalPort 3389 -Profile Any -ErrorAction SilentlyContinue
```

### Available operations (LAN or Tailscale)
```bash
./util/remote-devices/win_remote.sh --mode lan --check          # Test Ping, port 22, and 3389
./util/remote-devices/win_remote.sh --mode lan --status         # OS, Uptime, RAM, and disk space
./util/remote-devices/win_remote.sh --mode lan --clean          # Clean %TEMP%, Windows\Temp, and Recycle Bin
./util/remote-devices/win_remote.sh --mode lan --winget-upgrade # Update programs via winget
./util/remote-devices/win_remote.sh --mode lan --moonlight      # Open remote screen via Moonlight/Sunshine (installs Flatpak if needed)
./util/remote-devices/win_remote.sh --mode lan --rdp            # Open remote RDP screen (xfreerdp3/remmina)
./util/remote-devices/win_remote.sh --wol                       # Send Wake-on-LAN (via REMOTE_WIN_MAC)
```

---

## 📱 3. Android via Wi-Fi / Tailscale (`android_remote.sh`)

### Prerequisites
1. On the phone, enable **Wireless debugging** (or connect once via USB and run `adb tcpip 5555`).
2. For interactive screen mirroring, the `04_pacotes_base_dev.sh` module installs the latest official `scrcpy` to `/opt/scrcpy` (`/usr/local/bin/scrcpy`). To install manually (recommended on Android 14+, as APT's `1.25` package is outdated):
   ```bash
   SCRCPY_URL=$(curl -fsSL https://api.github.com/repos/Genymobile/scrcpy/releases/latest | jq -r '.assets[] | select(.name | test("scrcpy-linux-x86_64-.*\\.tar\\.gz$")) | .browser_download_url')
   curl -fSL "$SCRCPY_URL" -o /tmp/scrcpy.tar.gz
   sudo rm -rf /opt/scrcpy && sudo mkdir -p /opt/scrcpy
   sudo tar -xzf /tmp/scrcpy.tar.gz -C /opt/scrcpy --strip-components=1
   sudo ln -sf /opt/scrcpy/scrcpy /usr/local/bin/scrcpy && rm -f /tmp/scrcpy.tar.gz
   ```

### Available operations
```bash
./util/remote-devices/android_remote.sh --mode lan --connect      # Connect ADB Wi-Fi
./util/remote-devices/android_remote.sh --mode lan --status       # Model, battery, and df -h
./util/remote-devices/android_remote.sh --mode lan --clean-cache  # Run pm trim-caches (no root)
./util/remote-devices/android_remote.sh --mode lan --scrcpy       # Mirror and control screen over the network
```

---

## 📺 4. Samsung Smart TV & Projector (`samsung_tv_remote.py`)

Local communication via Tizen API (`:8001` REST/WebSocket) and UDP Wake-on-LAN:

```bash
./util/remote-devices/samsung_tv_remote.py --target tv --status
./util/remote-devices/samsung_tv_remote.py --target tv --wol
./util/remote-devices/samsung_tv_remote.py --target tv --key KEY_VOLUP
./util/remote-devices/samsung_tv_remote.py --target projector --key KEY_POWER
```

> [!NOTE]
> Tizen TVs and projectors accept remote control, status queries, and Wake-on-LAN over the network, but do not expose an open API for clearing app caches.

---

## 🔊 5. Alexa (via Home Assistant) & 🍏 Apple (iPhone/iPad)

- **Alexa (`ha_alexa_remote.sh`):** uses the **Home Assistant** REST API running on the Homelab (`HA_URL` + `HA_TOKEN`) to test the API or trigger TTS announcements/routines (`--notify "Message"`).
- **iPhone & iPad:** due to Apple's sandbox restrictions, they do not allow SSH/RDP or remote cache clearing over the network. Use `./util/remote-devices/network_scan.sh` to check mDNS/ARP presence, **LocalSend** for file transfers, and USB connection (`libimobiledevice`) if you want local backups.
