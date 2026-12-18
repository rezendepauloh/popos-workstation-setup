🌐 **Language / Idioma:** **English** | [Português (PT-BR)](texplorer_gerenciador_arquivos_padrao.pt-BR.md)

# ⚡ Configuration Guide: TExplorer as Default File Manager (COSMIC Wayland)

This document describes the migration of the default file manager on **Pop!_OS 24.04 LTS (COSMIC Desktop)** to **TExplorer** (`Textic/TExplorer`, written in Rust + GPUI with GPU acceleration), while keeping **Nautilus** (`org.gnome.Nautilus`) and `gvfs-backends` installed in the background as a fallback.

---

## 🎯 Integrated Upstream (v1.4.1+) & Contributed Fixes

**TExplorer** offers GPU-accelerated navigation, tabs, *dual-pane* (split) mode, QuickLook, Disk Space Analyzer, native `GTK Bookmarks` synchronization, native **Brazilian Portuguese (`pt-BR`)** support, and GVFS/SMB/SFTP mounts.

Three fixes developed on this workstation for **COSMIC Wayland** and **SMB on Linux** were accepted upstream in `Textic/TExplorer` (PR #38, starting from `v1.2.1`), and i18n + `pt-BR` support was integrated starting from `v1.3.0` (Issue #39 / PR #41), eliminating the need for local patches in **`v1.4.1+`**:

1. **Remmina icon on the Dock & failure to restore after minimizing:**
   * **Root cause:** In `crates/texplorer-app/src/main.rs` (`resolve_window_options`), GPUI's `WindowOptions` did not set `app_id` (sending `app_id = ""` to the Wayland compositor). Since `/var/lib/flatpak/exports/share/applications/org.remmina.Remmina.desktop` declares an empty `StartupWMClass=`, COSMIC App List associated the TExplorer window with Remmina, breaking the icon and the minimize/restore cycle on the Dock.
   * **Applied fix:** Patch in `main.rs` setting `app_id: Some("texplorer".into())` + defensive override in `~/.local/share/applications/org.remmina.Remmina.desktop` with `StartupWMClass=org.remmina.Remmina`.
2. **Reopening SMB shares (OneDrive MPMS) attempting to open a Windows UNC path:**
   * **Root cause:** In `crates/texplorer-app/src/ui/workspace.rs` (`open_network_connection_target`), on the first connection TExplorer mounts the share via `gio mount` and opens `/run/user/$UID/gvfs/smb-share:...`. On the second attempt (`already_connected == true`), the code passed `conn.host` (`\\172.20.0.2\onedrive-mpms`) directly to `Location::local(...)`, resulting in `No such file or directory (os error 2)`.
   * **Applied fix:** Added the `resolve_smb_local_path()` function in `crates/texplorer-platform/src/network_share.rs`, which resolves the GVFS-mounted path on Linux whenever the share is already connected.
3. **SMB authentication with username/password failing in `gio mount`:**
   * **Root cause:** In `gvfs_connect()`, TExplorer embeds `user@` in the URI (`smb://user@server/share`). In this format, `gio mount` only prompts for `Domain [WORKGROUP]:` and `Password:`, but TExplorer sent `user\n\npass\n` on `stdin` (putting the username in the *Domain* field and an empty password in *Password*).
   * **Applied fix:** Patch in `gvfs_connect()` sending only `\n` (default Domain) followed by `{pass}\n` when `user@` is already present in the URI.

---

## 🛠️ Architecture Integrated into the Scripts

1. **`util/texplorer/install_texplorer.sh`**:
   * Installs the official `Textic/TExplorer` `.deb` (providing icons and `.desktop` base).
   * Clones tag `v1.2.0`, applies the patches above automatically, compiles `--release` via Cargo, and installs the patched binary to `/usr/local/bin/texplorer`.
   * Generates `~/.local/share/applications/texplorer.desktop` pointing to `/usr/local/bin/texplorer %F` and fixes the Remmina Flatpak override.
2. **`scripts/06_softwares_workflow.sh`**:
   * Invokes `util/texplorer/install_texplorer.sh` during workflow provisioning.
3. **`scripts/09_onlyoffice_padrao.sh`**:
   * Sets `texplorer.desktop` as the default for `inode/directory` via `xdg-mime`, `gio mime`, `~/.config/mimeapps.list`, and `~/.config/cosmic-mimeapps.list`.
4. **`scripts/13_kando_restore.sh`**:
   * Maps Kando's `Navegador de Arquivos` and `explorer` shortcuts to `texplorer`.
5. **`scripts/14_cosmic_theme_restore.sh`**:
   * Adds `(appid: "texplorer", titles: [".*"])` to `tiling_exception_custom` (alongside Nautilus and COSMIC Files as fallback).
6. **`scripts/15_cosmic_menu_dock.sh`**:
   * Pins `"texplorer"` in the COSMIC Dock favorites (`com.system76.CosmicAppList/v1/favorites`) and excludes it from the generic utilities folder.
7. **`scripts/26_winapps_office.sh` & Daemons (`onedrive-indicator.py`, `rclone-cloud-indicator.py`)**:
   * Prioritize `texplorer` (with fallback to `nautilus` / `xdg-open`) when opening `~/OneDrive_MPMS` and Rclone folders.
   * Ensure the `file://$HOME/OneDrive_MPMS OneDrive-MPMS` bookmark in `~/.config/gtk-3.0/bookmarks` (automatically synced in TExplorer's *Quick Access*).

---

## 🚀 Useful Commands

```bash
# Recompile and reinstall patched TExplorer
./util/texplorer/install_texplorer.sh --force

# Sync only Homelab SMB shares (.env -> ~/.config/texplorer/config.toml)
./util/texplorer/install_texplorer.sh --sync-smb-only

# Validate the system's default file manager
xdg-mime query default inode/directory
# Expected output: texplorer.desktop

# Validate which binary is in use
which texplorer
# Expected output: /usr/local/bin/texplorer
```
