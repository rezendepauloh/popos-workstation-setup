🌐 **Language / Idioma:** **English** | [Português (PT-BR)](issue_antigravity_dock_cosmic_launch.pt-BR.md)

# 🐛 Issue: Launching Antigravity IDE via COSMIC Desktop Dock (`cosmic-app-list`)

> **Environment:** Pop!_OS 24.04 LTS (COSMIC Desktop Alpha/Beta)  
> **Compositor:** `cosmic-comp` (native Wayland)  
> **Affected Component:** COSMIC Dock (`cosmic-panel` / `com.system76.CosmicAppList`)  
> **Binary / Application:** Google Antigravity IDE v1.107.0 (Electron v39.2.3)  
> **Date:** 2026-11-06  

---

## 📋 1. Problem Description
**Google Antigravity IDE** launches normally when:
1. Executed via CLI terminal (`antigravity` or `/opt/antigravity/antigravity-ide`).
2. Triggered via System Search / Launcher (`Super` and typing `antigravity`).
3. Opened from the Applications Library (`CosmicAppLibrary`).

**However, when clicking the icon pinned to the COSMIC Dock (`cosmic-app-list`):**
- The main window does not open, or the click is ignored.
- After multiple consecutive clicks, Electron displays an error dialog:
  > *"The window terminated unexpectedly (reason: 'launch-failed', code: '1002'). We are sorry for the inconvenience. You can reopen the window to continue where you left off."*

---

## 🔍 2. Technical Diagnosis and Findings

### 2.1. App Architecture on Pop!_OS
- The original binary resides at `/opt/antigravity/antigravity-ide`.
- The upstream package installs a Node CLI script at `/opt/antigravity/bin/antigravity-ide` (`ELECTRON_RUN_AS_NODE=1 "$ELECTRON" "$CLI" "$@"`). When called without arguments outside an interactive session, this CLI does not launch the standard VS Code/Antigravity GUI, waiting for stdin (`To read from stdin, append '-'`).
- A native wrapper was created at `~/.local/bin/antigravity` that executes `/opt/antigravity/antigravity-ide --ozone-platform=wayland "$@"`.
- The `.desktop` files were kept at:
  - `~/.local/share/applications/antigravity.desktop`
  - `~/.local/share/applications/antigravity-ide.desktop`

### 2.2. The COSMIC Dock (`cosmic-app-list`)
- The Dock applet reads the favorites list from `~/.config/cosmic/com.system76.CosmicAppList/v1/favorites`.
- The applet is compiled in Rust based on the `freedesktop-desktop-entry` crate and the Wayland activation protocol (`xdg_activation` and `winit_wayland`).
- Unlike the Launcher (which performs direct text matching on filenames and `Exec` fields), `cosmic-app-list` performs strict mapping between the Wayland window `app_id` (`StartupWMClass=antigravity-ide`), the Wayland activation token, and the `.desktop` file.
- When there is a token mismatch, missing activation context forwarding, or parallel invocation attempts while an Electron singleton instance is already running (such as the background agent), Electron rejects creating the second window and throws error code `launch-failed (code: 1002)`.

---

## 🛠️ 3. What Has Already Been Implemented

1. **Dual Desktop Entries:**
   - Creation of `antigravity.desktop` and `antigravity-ide.desktop` with `StartupWMClass=antigravity-ide` and `StartupNotify=true`.
2. **Dedicated Wayland Wrapper:**
   - Script `~/.local/bin/antigravity` pointing directly to `/opt/antigravity/antigravity-ide` with `--ozone-platform=wayland`.
3. **Synchronized Modules:**
   - [`scripts/08_antigravity_ide.sh`](../../scripts/08_antigravity_ide.sh)
   - [`scripts/15_cosmic_menu_dock.sh`](../../scripts/15_cosmic_menu_dock.sh)
   - [`scripts/16_ide_config_restore.sh`](../../scripts/16_ide_config_restore.sh)
4. **Cache/Lock Cleanup:**
   - `--repair-ides` routine ready to remove `code.lock` and `Crashpad/pending` dumps.

---

## 📌 4. Next Steps for Future Investigation

1. **`xdg_activation` Protocol in COSMIC:**
   - Inspect whether `cosmic-app-list` requires the `.desktop` file to contain specific D-Bus parameters or XDG keys (e.g., `DBusActivatable=true` or specific Wayland activation flags).
2. **Manual Unpin and Re-pin on the Dock:**
   - Test graphically unpinning the icon from the dock (right-click -> *Unpin*) and, with Antigravity open via the Launcher, right-clicking the active window icon on the Dock and selecting *Pin to Dock*. Check the exact string COSMIC writes to the `favorites` file.
3. **Dock Environment Variables:**
   - The `cosmic-app-list` daemon runs as a child process of `cosmic-panel` or within the systemd user scope (`user@1000.service`), and may not inherit variables such as an updated `PATH` or D-Bus tokens needed for Electron IPC communication.
4. **Electron / Antigravity Single-Instance Lock:**
   - Investigate whether passing the `--reuse-window` or `--new-window` flag in `Exec` resolves Electron's refusal to respond to dock clicks when a process is already running.
