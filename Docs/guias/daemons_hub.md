🌐 **Language / Idioma:** **English** | [Português (PT-BR)](daemons_hub.pt-BR.md)

# Daemons & Patches Panel in Workstation Hub

<!-- doc-ref: workstation-hub/src/services/daemon_service.rs::DAEMON_CATALOG -->
<!-- doc-ref: workstation-hub/src/views/daemons.rs::view -->

The **Daemons** tab (`Page::Daemons`) in **Workstation & Homelab Hub** centralizes real-time monitoring and control of the Python workstation daemons (`scripts/daemons/`) and the Electron cedilla/quotes binary patch.

## Features

1. **Telemetry Charts (`views/charts.rs`)**:
   - **Availability (%)**: history of the ratio of active daemons to the total registered.
   - **Aggregate Memory (MB)**: sum of RSS/cgroup memory usage of running daemons.
2. **Service Control (`systemd --user` and tray processes)**:
   - `alt-numpad.service` (`alt-numpad-daemon.py`)
   - `wacom-expresskeys.service` (`wacom-expresskeys-daemon.py`)
   - `espanso-indicator.service` (`espanso-indicator.py`)
   - `bt-audio-switcher.py`, `onedrive-indicator.py`, `rclone-cloud-indicator.py`
   - Available actions for `systemd` units: **Start**, **Stop**, **Restart**, and **Logs** (`journalctl --user -u <unit> -n 15`).
3. **Binary Patches & APT Hooks**:
   - **Cedilla & Quotes Patch (Electron)** (`patch_cedilla_electron.py`): displays the status of patched binaries (detection of `.orig` backups) and allows reapplying the patch via `pkexec bash scripts/02_teclado_cedilha_numlock.sh --force`.
