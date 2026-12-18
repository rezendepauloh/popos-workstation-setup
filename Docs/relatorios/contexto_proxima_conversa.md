🌐 **Language / Idioma:** **English** | [Português (PT-BR)](contexto_proxima_conversa.pt-BR.md)

# 📝 Context and Guidelines for the Next Conversation

## 📌 1. Recent Achievements (Status: Completed and Stable)
1. **Repository Architectural Restructuring**:
   - `setup_popos_v2.sh` permanently renamed to [`setup_popos.sh`](../../setup_popos.sh).
   - `test_in_docker.sh` moved to [`tests/test_in_docker.sh`](../../tests/test_in_docker.sh).
   - `mpms_ca.crt` moved to [`config/ssl/mpms_ca.crt`](../../config/ssl/mpms_ca.crt).
   - `.setup_progress.log` moved to [`Logs/.setup_progress.log`](../../Logs/.setup_progress.log).
   - `rclone.conf` moved to `config/rclone/rclone.conf`.
   - Created [`Docs/README.md`](../README.md) as the central documentation and links portal.
   - Updated and revamped [`README.md`](../../README.md) with official badges, expanded open-source table, and directory trees.
   - Automated test suite (`./setup_popos.sh --test`) at **100% success (22/22 tests passing)**.
2. **ArtCraft Suite as Default Productivity Suite**:
   - WordCraft, GridCraft, and DeckCraft configured as default MIME handlers in `~/.config/mimeapps.list` and `~/.config/cosmic-mimeapps.list`.
3. **Corporate OneDrive Integrated into Nautilus & COSMIC Indicator**:
   - Native file access via SMB/GVFS without depending on the Windows VM window.
   - Official status indicator in the top bar via the StatusNotifierItem daemon [`scripts/daemons/onedrive-indicator.py`](../../scripts/daemons/onedrive-indicator.py).
   - Flatpak permissions adjusted to attach files in ZapZap without empty-file errors.
4. **WinApps & Windows 11 KVM**:
   - AutoLogon configured (automatic login without password prompt).
   - RDP connection saved and configured in Remmina.

---

## 🎯 2. Priority Agenda for the Next Session (Tomorrow)

### 🎧 1. Smart Audio Automation (QCY H3S Bluetooth vs Speakers)
* **Goal:**
  - When the **QCY H3S** Bluetooth headphones are turned on/connected, the sound system must automatically and immediately switch to them as the default output device (*Default Audio Sink*).
  - When the **QCY H3S** are turned off/disconnected, the sound system must automatically fall back to the default speakers (**Built-in Audio Analog Stereo** or G733, as preferred).
* **Current Technical Stack Identified via `wpctl` / PipeWire / WirePlumber**:
  - Server: **PipeWire 1.6.8** with **WirePlumber 1.6.8** session manager.
  - Bluetooth Headphones Device: `QCY H3S` (`bluez5`, MAC configured via `MAC_QCY_H3S` in `.env`, sink node `bluez_output.<MAC>.1`).
  - Speakers Device: `Áudio interno Estéreo analógico` (ALSA sink node `alsa_output.pci-0000_00_1f.3.analog-stereo`).
  - Other sinks present: `G733 Gaming Headset`, `HDA NVidia HDMI`.
* **Planned Approach**:
  - Implement a priority rule or switching policy in WirePlumber (`~/.config/wireplumber/wireplumber.conf.d/` or udev/bluetoothd / `pipewire-pulse` script) that automatically grants maximum priority to dynamically connected Bluetooth sinks (`bluez_output.*`), ensuring a smooth and deterministic fallback to built-in analog audio upon disconnection.

---

### 🐳 2. WinApps Docker Container Update (`dockurr/windows`)
* **Goal:**
  - Dozzle reported that a newer version of the `dockurr/windows` Docker image is available.
  - Safely update the image without losing data from the installed Windows VM (preserving the persistent storage/KVM volume where the configured Windows 11, Office, and OneDrive reside).
* **Technical Actions**:
  - Verify the volume mounts of the `winapps-windows` container.
  - Pull the updated image: `docker pull dockurr/windows:latest`.
  - Recreate the container keeping the exact same port mappings (`3389`, `8006`), persistent volumes, environment variables, and KVM flags (`/dev/kvm`).
  - Validate that AutoLogon and startup remain 100% intact.
