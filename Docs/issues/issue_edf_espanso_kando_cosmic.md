🌐 **Language / Idioma:** **English** | [Português (PT-BR)](issue_edf_espanso_kando_cosmic.pt-BR.md)

# 🐞 Issue: Espanso Dynamic Forms (EDF), Kando, and Espanso Integration on COSMIC Wayland

> **Status:** Resolved / Successfully Completed  
> **Adopted Solution:** Native dynamic forms engine in Python/GTK3 ([`scripts/daemons/form_runner.py`](../../scripts/daemons/form_runner.py)) with focus restoration and shortcut injection via `kando-cosmic-helper`  
> **Affected Components:** `espanso-dynamic-forms` (v1.6.13), `kando` (v1.4.x), `espanso` (v2.4.1), `COSMIC Desktop` (`cosmic-comp` / native Wayland)

---

## 📌 Context & Reported Problem
In the Windows environment, the workflow automation flow is structured as follows:
1. The user triggers the **Kando Pie Menu** via a mouse/keyboard shortcut.
2. Selects an **Espanso** action (e.g., *Material Transport*, *Request Transport*, *STI Support*).
3. Kando runs a PowerShell script (`chamar_*.ps1`) or invokes the **Espanso Dynamic Forms (EDF)** executable (`EDF.exe --form-config <path.yml>`).
4. EDF displays a modern visual form based on Vue/Vuetify (Electron).
5. Upon confirming ("Fill"), EDF outputs the formatted filled fields to stdout or clipboard, and Espanso / the script injects them into the active application.

On **Pop!_OS 24.04 (COSMIC Desktop / Wayland)**, we identified the following anomalous behaviors when trying to directly replicate the Electron EDF binary:
1. **EDF Interface and Behavior Differences on Linux**: The Linux binary (`Espanso-Dynamic-Forms-Linux.deb` v1.6.13) runs on Electron 30 packaged for X11/Wayland. Under native Wayland on COSMIC, modal form Electron applications suffer from a lack of automatic focus and strict dependence on the Espanso binary in the Node startup subprocess PATH (`Hi() -> espanso path`), producing windows with a different layout than Windows or background hangs if executed without explicit graphical variables (`WAYLAND_DISPLAY=wayland-1` / `DISPLAY=:1`).
2. **Kando spawning empty terminals**: Originally, Kando entries were mapped to Windows commands (`pwsh.exe` opening a Win32 console). On Linux, invoking empty terminals without passing the proper interpreter and parameters caused the terminal to open and close immediately without injecting text.
3. **X11 Keycodes vs. Linux Scancodes (`";y"`)**: `kando-cosmic-helper keys` operates with X11 keycodes (+8 offset). Sending Linux kernel keycodes (29 for Ctrl and 47 for V) literally typed the characters `;` and `y`. The correct X11 keycodes are `37` (Control_L) and `55` (v).
4. **Window Focus Loss in the Compositor**: Upon closing the modal form window, the Wayland compositor (`cosmic-comp`) was slow to restore focus to the previous application, causing the `Ctrl+V` shortcut to be emitted into the void.

---

## 🛠️ Definitive Solution Implemented

We replaced the heavy Electron binary with a 100% native Python/GTK3 solution, seamlessly integrated into the repository ecosystem:

### 1. Native Python + GTK3 Form Runner (`scripts/daemons/form_runner.py`)
- **Technology:** Developed in Python with `PyGObject` (`Gtk.3.0` / `Gdk.3.0`), 100% native Wayland.
- **Modern Visuals:** Full CSS stylesheet inspired by the **Catppuccin Mocha / Pop!_OS Dark** theme with rounded borders (`8px`), visual highlight on focused fields, and modern buttons.
- **Elimination of Dropdown Menu Bugs:** Native GTK3 comboboxes open cleanly anchored to the right field, eliminating the Tkinter-on-XWayland bug where menus flew to the top-left corner `(0, 0)`.
- **Dynamic Rules Engine (`SHOW/HIDE`):** Complete parser for JSON Forms `uischema` sections. Dependent fields (such as material items in the "Olá" ticket) remain hidden and only appear when the condition is met, recalculating the layout in real time.
- **Safe Persistence:** The script was incorporated into [`scripts/daemons/form_runner.py`](../../scripts/daemons/form_runner.py) and versioned in the `espanso-automacoes-sti` repository.

### 2. Smart Dispatcher with Focus Restoration (`~/.local/bin/chamar_espanso_acao`)
- **Caller Window Capture:** Before opening the form, saves the currently active window via `kando-cosmic-helper focused`.
- **Automatic Focus Restoration:** Upon clicking "Fill", refocuses the target window via `kando-cosmic-helper focus <app_id> <title>`.
- **Precise Keyboard Injection:** Fires `kando-cosmic-helper keys 37:down:30 55:down:30 55:up:30 37:up:30` (Control_L + V), with fallback to the virtual kernel module `evdev.UInput`.
- **Hybrid Clipboard:** Simultaneously updates **CopyQ** (supporting `text/plain` and `text/html`) and the **Wayland clipboard (`wl-copy`)**.

---

## ✅ Conclusion and Testing
The full flow `Kando -> Pie Menu -> GTK3 Form -> Fill -> Focus Injection -> Ctrl+V` was validated in real time on Pop!_OS 24.04 COSMIC Wayland, working quickly, stably, and with aesthetics seamlessly integrated into the system.
