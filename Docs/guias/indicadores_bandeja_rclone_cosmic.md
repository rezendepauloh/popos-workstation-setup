🌐 **Language / Idioma:** **English** | [Português (PT-BR)](indicadores_bandeja_rclone_cosmic.pt-BR.md)

# ☁️ Native Tray Indicators for Rclone Clouds (COSMIC / Wayland)

This guide documents the architecture and operation of the **StatusNotifierItem** (`AyatanaAppIndicator3`) tray indicators integrated into the top panel of **Pop!_OS 24.04 (COSMIC)** for personal Rclone mounts (**Google Drive**, **Personal OneDrive**, and **MEGA**).

---

## 🏗️ Architecture

Following the pattern established by [`scripts/daemons/onedrive-indicator.py`](../../scripts/daemons/onedrive-indicator.py) (dedicated to corporate OneDrive MPMS), the three personal services share a single parameterized daemon:

- **Daemon:** [`scripts/daemons/rclone-cloud-indicator.py`](../../scripts/daemons/rclone-cloud-indicator.py) (installed at `~/.local/bin/rclone-cloud-indicator.py`)
- **Provisioning:** [`scripts/05_rclone_storage.sh`](../../scripts/05_rclone_storage.sh)

| Cloud | Profile (`--profile`) | Indicator Unit (`systemd --user`) | Rclone Service | Mount Point | Dedicated Icon |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Google Drive** | `gdrive-pessoal` | `gdrive-indicator.service` | `gdrive-pessoal.service` | `~/GoogleDrive_Pessoal` | `google-drive.svg` |
| **Personal OneDrive** | `onedrive-pessoal` | `onedrive-pessoal-indicator.service` | `onedrive-pessoal.service` | `~/OneDrive_Pessoal` | `onedrive-pessoal.svg` |
| **MEGA** | `mega-pessoal` | `mega-indicator.service` | `mega-pessoal.service` | `~/Mega_Pessoal` | `mega.svg` |

> [!NOTE]
> The **Personal OneDrive** icon (`onedrive-pessoal.svg`) uses the official Microsoft cloud with a personal green badge in the bottom-right corner to visually differentiate it from **OneDrive MPMS** (`onedrive.svg`) in the COSMIC top bar.

---

## 📊 Real-Time Status & Quick Actions

Every **15 seconds** (in a background thread, without blocking the GTK/Wayland UI), each indicator collects:
1. **Mount & Systemd State:** checks `/proc/mounts` and `systemctl --user is-active <service>`.
2. **Cloud Space:** queries `df -B1` on the FUSE mount (used, total, percentage, and available space).
3. **VFS Cache & Upload Queue:** sums files in `~/.cache/rclone/vfs/<remote>` and reads periodic `vfs cache: cleaned:` entries via `journalctl --user`.

### Menu Actions
- **📂 Open Local Folder:** opens the mounted folder directly in **Nautilus** (with `xdg-open` fallback).
- **🌐 Open on Web:** opens the official web interface of the respective cloud in the default browser.
- **🔄 Sync / Refresh Cache (SIGHUP):** sends `systemctl --user kill --signal=SIGHUP <service>`, forcing `rclone mount` to discard the directory cache and fetch remote changes immediately without unmounting open files. If the service is stopped, it starts it.
- **♻️ Remount / Restart Service:** runs `systemctl --user restart <service>` and updates the status immediately afterward.
- **🧹 Check Status & Cache Now:** triggers an immediate on-demand check.
- **❌ Close Indicator:** terminates the indicator instance in the tray.

---

## 🛠️ Manual Management

```bash
# Check status of indicators and mounts
systemctl --user status gdrive-indicator.service onedrive-pessoal-indicator.service mega-indicator.service

# Restart a specific indicator
systemctl --user restart gdrive-indicator.service

# Re-provision icons, daemon, and services via module 05
sudo ./scripts/05_rclone_storage.sh --force
```

---

## 🧩 Status Hub Integration & OneDrive Visual Differentiation

- **Status Hub Flatpak Permissions (`scripts/10_cosmic_applets_custom.sh`):** so that `io.github.marcelogomes90.cosmic-ext-applet-status-hub` can render host icons (`Google Drive`, `Espanso`, `OneDrive`, `MEGA`, and `RustDesk`), provisioning automatically applies:
  ```bash
  flatpak override --user \
    --filesystem=xdg-data/icons:ro \
    --filesystem=xdg-run/tray-icon:ro \
    io.github.marcelogomes90.cosmic-ext-applet-status-hub
  ```
  And `espanso-indicator.py` uses `~/.local/share/icons/hicolor/48x48/apps/espanso.png` (accessible by the Flatpak sandbox).
- **Visual differentiation of OneDrive icons (`scripts/26_winapps_office.sh`):**
  - **Personal OneDrive (`onedrive-pessoal.png`):** blue cloud with a **green badge**.
  - **OneDrive MPMS (`onedrive.png`):** blue cloud with a **red badge + white letter `M`** (generated via Cairo in all sizes from `16x16` to `256x256`).
- **System Monitor (`COSMIC Sysmon`):** `Minimon` was replaced by `io.github.leonardo_panseri.cosmic-ext-applet-sysmon` (installed via `cosmic` Flatpak) for a more compact monochrome look on the panel.
