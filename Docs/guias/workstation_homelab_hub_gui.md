🌐 **Language / Idioma:** **English** | [Português (PT-BR)](workstation_homelab_hub_gui.pt-BR.md)

# 🖥️ Architecture & Operation Guide — Workstation & Homelab Hub (COSMIC GUI)

> Technical documentation for the native graphical interface in **Rust + `libcosmic`** ([`workstation-hub/`](../../workstation-hub)), inspired by the modular organization of the `AmbientesHub` project and designed to operate **completely decoupled** from the CLI scripts.

---

## 🎯 1. Principle of Independence (CLI ↔ GUI)

- **Zero terminal interference:** All scripts in [`setup_popos.sh`](../../setup_popos.sh), [`scripts/`](../../scripts), [`util/`](../../util), and `umbrelos-scripts/` continue working in the exact same way when run manually in the terminal.
- The GUI acts exclusively as a **visual orchestrator** over existing scripts, without altering default terminal behavior.
- The only shared adjustment in [`scripts/00_comum.sh`](../../scripts/00_comum.sh) is additional support for `PKEXEC_UID` as a fallback only when `SUDO_USER` is empty (keeping `sudo` and normal execution identical).

---

## 🧭 2. Interface Tab Map

| Tab | Scope | Key Features |
| :--- | :--- | :--- |
| **🏠 Overview** | Telemetry & shortcuts | Progress (`X/28` modules), high-frequency telemetry with charts (automatically paused when the window loses focus), Homelab SSH status, Android ADB, Docker/WinApps, Antigravity version, and quick actions. |
| **🚀 Post-Format** | `scripts/01..28` | Search, filters (*All/Pending/Completed*), category presets, `--force`, checkpoint clearing, and batch execution with **single `pkexec` elevation**. |
| **🧰 Utilities** | `util/` + IDEs | Android Backup/Restore (ADB), local Docker analyzer and updater (`--dry-run` and standalone), Antigravity IDE update, `--repair-ides`, RustDesk installation, and WinApps OneDrive shortcut/silent sync. |
| **🎛️ Panel & Tray** | COSMIC Panel, Dock & Status Hub | Interactive drag-and-drop preview to reorder Panel and **COSMIC Dock** applets, pinned item management (`pin`), and **COSMIC Status Hub** ordering with automatic `.desktop` icon resolution. |
| **🖥️ Homelab (umbrelOS)** | `umbrelos-scripts` | Real-time SSH status (LAN or Tailscale), Web selector (`*.pk.local` DNS or IP), 22 WebUIs, SSH shortcut in `cosmic-term`, remote utilities, rollback, and `setup/01..07` modules. |
| **🌐 Devices (Network)** | `util/remote-devices/` | Remote control for Windows 11 (SSH/RDP/WoL/cleanup), Android (ADB Wi-Fi/trim-caches/scrcpy), Samsung Smart TV & Projector (Tizen/WoL), SEMP Smart TV (Google TV), network scanner, and Alexa via Home Assistant. |
| **📺 TVs & Diagnostics** | `util/remote-devices/tv_diagnostics.py` | Dedicated dashboard for the 3 TVs (Samsung Smart TV, The Freestyle Projector, and SEMP Google TV Smart TV) with health score (*Donut Gauges*), charts of most-used and largest apps on disk, segmented distribution bar, smart alerts (duplicates, 0 uses, Host PC IP), app manager (launch/kill/uninstall Dev Mode), `.wgt`/`.apk` sideloading, and maintenance checklist. |
| **🔐 VPN** | MPMS & Tailscale | Corporate MPMS VPN connection with 2FA Token input (`cosmic-term`) and quick Tailscale control (`pkexec`). |
| **🧪 Tests** | `tests/` + `cargo test` | Runs `popos-workstation-setup/tests/run_all.py`, `tests/test_in_docker.sh`, `cargo test` (Rust), and `umbrelos-scripts/tests/run_all.py` (All, `--unit`, `--integration`). |
| **📜 Console & Logs** | PTY + `Logs/` + rotating | Real-time ANSI output, interactive `stdin` input, visual running indicator, adjustable height, `3 MB × 3` rotation, pagination, and colorized preview. |
| **📚 Documentation (Wiki)** | `Docs/` (Pop!_OS + Homelab) | Indexed catalog with rich cards (source, category, emoji, H1 title, summary, and path), **full-text** search (title and content), dual filters (*Source* + *Category*), history (`◀` / `▶`), zoom with reset (`A-` / `100%` / `A+`), GitHub alerts (`NOTE`/`TIP`/`IMPORTANT`/`WARNING`/`CAUTION`), ordered/nested lists/checkboxes, inline local images, attachment cards, **📦 Export offline HTML** (with Base64 images), and **Selection Mode**. |
| **⚙️ Settings** | `.env` & `config.env` | Repository path configuration (`0600`) and secure `.env` / `config.env` editor with secret masking and automatic merge of new keys from `.example`. |

---

## 🛡️ 3. Security & Hardening

1. **Zero hardcoded sensitive data:** All Homelab addresses, usernames, tokens, and passwords are read dynamically from `config.env` / `.env` at runtime.
2. **Fail-Closed Validation ([`input_validator.rs`](../../workstation-hub/src/services/input_validator.rs)):**
   - Modules validated against pattern `^[0-9]{2}_[A-Za-z0-9_]+\.sh$`.
   - Script paths canonicalized (`canonicalize()`) ensuring they are strictly inside the corresponding repository root.
   - Process invocation via argument arrays (`CommandBuilder` / `Command::args`), blocking shell injection.
3. **`.env` / `config.env` File Protection ([`env_service.rs`](../../workstation-hub/src/services/env_service.rs)):**
   - Refuses to read or write if the target is a symlink (`!is_symlink()`).
   - Rejects newlines/null bytes in values.
   - Writes atomically via temporary file with `chmod 0600` before `rename`.
4. **Batch Administrative Execution (`pkexec`):**
   - When running multiple selected modules, generates a `0700` temporary script inside `$XDG_RUNTIME_DIR` containing only validated canonical paths and removes it immediately upon completion.

---

## 🔨 4. Compilation and Installation

See the dedicated step-by-step guide at:
👉 [`Docs/guias/compilar_e_instalar_workstation_hub.md`](compilar_e_instalar_workstation_hub.md)

---

## 🎛️ Top Panel, Status Hub & MIT License in the App

- **Interactive COSMIC Panel Preview (Drag & Drop):** in the **Panel & Tray** tab, all visible panel applets (`Start`, `Center`, and `End` — including `Sysmon`, `YapCap`, `Weather`, `Status Hub`, etc.) can be reordered via **drag and drop** or the `↑` / `↓` buttons, updating `plugins_wings` and `plugins_center` live.
- **COSMIC Status Hub Integration (`io.github.marcelogomes90.cosmic-ext-applet-status-hub`):**
  - Replaces the default `Status Area` with a compact Windows-style drawer in the panel.
  - Supports **drag and drop** to reorder all tray apps (`ZapZap`, `CopyQ`, `Espanso`, `Google Drive`, `OneDrive`, `MEGA`, `RustDesk`, etc.), writing directly to `~/.config/cosmic/io.github.marcelogomes90.cosmic-ext-applet-status-hub/v1/order`.
  - **`📌 On bar` / `Drawer (Pin)`** button synced live with `v1/pinned`.
  - Automatic icon resolution via installed `.desktop` files (system, user, and Flatpak) for apps that register on D-Bus with an empty `IconName` (such as `ZapZap`).
- **Embedded MIT License in the About (Help) panel:** clicking **MIT License** in the *About* drawer displays the full license text directly inside the app (`ContextPage::License`), with *Back* and *Copy License* buttons.
