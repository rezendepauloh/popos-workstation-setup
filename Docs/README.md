🌐 **Language / Idioma:** **English** | [Português (PT-BR)](README.pt-BR.md)

# 📚 Technical Documentation — Pop!_OS 24.04 LTS (COSMIC) Workstation Setup

> Welcome to the unified engineering, architecture, diagnostics, and practical manuals hub for the **Pop!_OS 24.04 LTS** workstation.  
> This documentation repository centralizes all technical decisions, solutions for **COSMIC Desktop (`cosmic-comp` / native Wayland)** quirks, hardware integrations, productivity workflows, and upstream issue reports.

---

## 🗂️ Structure and Navigation Map

```text
Docs/
├── README.md                                         # This unified central index
│
├── 📖 guias/                                         # Operational manuals and practical tutorials
│   ├── onedrive_winapps_mpms_guia.md                 # Native corporate OneDrive (SMB/GVFS) & official indicator
│   ├── otimizacao_debloat_winapps_vm.md              # Windows 11 KVM (dockurr/windows) debloat & AutoLogon
│   ├── smartcard_safenet_etoken_remmina.md           # A3 SafeNet eToken certificate (PKCS#11) & Remmina redirection
│   ├── indicadores_bandeja_rclone_cosmic.md          # StatusNotifierItem indicators (Google Drive, Personal OneDrive, MEGA)
│   ├── comutacao_inteligente_audio_bt_g733.md        # Automatic audio switching (QCY H3S Bluetooth & Logitech G733 HID++)
│   ├── como-parear-sunshine-moonlight-samsung-tv.md  # Ultrawide game streaming to Samsung Tizen Smart TV
│   ├── nautilus_gerenciador_arquivos_padrao.md       # Historical reference for Nautilus (kept as fallback)
│   ├── texplorer_gerenciador_arquivos_padrao.md      # TExplorer (Rust/GPUI) as default file manager on COSMIC + Wayland/SMB patches
│   ├── tema_escuro_botoes_vlc.md                     # Dark theme and button fix in VLC via Qt Style Sheets
│   ├── como-fazer-backup-android.md                  # High-speed automated Android phone backup via ADB
│   ├── como-atualizar-containers-docker.md           # Automated Docker container updates (Compose & Standalone)
│   ├── como-atualizar-antigravity.md                 # Google Antigravity IDE update with cedilla/Wayland patch
│   ├── sincronizacao_backups_homelab.md              # Daily systemd timer for Homelab (umbrelOS) backup sync
│   ├── gravacao_de_tela_cosmic_kooha.md              # Native Wayland screen recording via Kooha and Kando shortcuts
│   ├── compilar_e_instalar_workstation_hub.md        # Rust/libcosmic build and Pop!_OS menu registration
│   ├── workstation_homelab_hub_gui.md                # Native GUI architecture (modules, util, tests, Homelab, and .env)
│   ├── daemons_hub.md                                # Daemons & Patches panel in Workstation Hub
│   ├── controle_remoto_dispositivos_rede.md          # Remote control for Windows 11, Android (ADB/scrcpy), Samsung, and HA/Alexa
│   ├── diagnostico_gerenciamento_smart_tvs.md        # Diagnostics, apps, and sideloading for Samsung Tizen & SEMP Google TV
│   ├── printer-and-scanner.md                        # Network printer (Epson EcoTank L4360), SANE scanner & IPP ink levels
│   └── guia_testes_automatizados.md                  # Automated test suite (Python, Docker sandbox, and Rust)
│
├── 🚨 issues/                                        # Deep diagnostics, upstream bugs & solutions
│   ├── issue_chromium_electron_cedilha_wayland.md    # Cedilla ('+c = ç) and quotes in Electron Wayland via binary patch
│   ├── issue_alt_codes_numpad_wayland.md             # Windows Alt Codes emulation on Numpad (evdev/uinput)
│   ├── issue_cosmic_numlock_boot.md                  # Permanent NumLock at boot and physical LED sync
│   ├── issue_opentabletdriver_wacom_bluetooth.md     # wacom.ko kernel driver, Bluetooth, and 180° left-handed mode
│   ├── issue_espanso_wayland_tray_cosmic.md          # Native StatusNotifierItem tray for Espanso in COSMIC panel
│   ├── issue_edf_espanso_kando_cosmic.md             # Interactive graphical forms (GTK3) with focus injection
│   ├── issue_antigravity_dock_cosmic_launch.md       # AppArmor unprivileged userns & Antigravity IDE launch
│   ├── issue_cosmic_files_fuse_freeze.md             # Preventing FUSE freezes in Rclone and cosmic-files mitigation
│   ├── issue_cursor_blurry_gtk4_wayland.md           # Fixing blurry cursor in GTK4 apps under fractional Wayland
│   └── issue_windows11_home_rdp_bloqueado.md         # Blocked RDP port 3389 on Windows 11 Home (using SSH / RustDesk)
│
├── 📋 relatorios/                                    # Timeline, security audits, and checkpoints
│   ├── auditoria_seguranca_workstation.md            # Complete security audit dossier (SAST & Hardening)
│   └── contexto_proxima_conversa.md                  # Operational state summary, decisions, and recent history
│
└── 🗺️ planejamento/                                 # Technical roadmaps and future improvements
    └── melhorias_futuras_workstation.md              # Backlog of optimizations and new features
```

---

## 🚀 Quick Access by Category

### 1. 💼 Remote Work, Office & Productivity
* **Corporate OneDrive without opening a VM:** [MPMS OneDrive Integration Guide](guias/onedrive_winapps_mpms_guia.md)
* **Windows 11 KVM Debloat & Optimization:** [WinApps Debloat & AutoLogon Manual](guias/otimizacao_debloat_winapps_vm.md)
* **A3 SafeNet eToken Smartcard (PKCS#11 & Remmina):** [A3 Digital Certificate Configuration](guias/smartcard_safenet_etoken_remmina.md)
* **TExplorer as Default File Manager (with Nautilus fallback):** [Patched Installation, XDG Handlers, and COSMIC](guias/texplorer_gerenciador_arquivos_padrao.md)
* **Nautilus (Fallback):** [Historical Configuration Reference](guias/nautilus_gerenciador_arquivos_padrao.md)

### 2. ⌨️ Keyboard, Wayland & Ergonomics
* **Cedilla and Quotes in Electron Apps (Antigravity/VS Code/Chrome):** [Diagnostics & `ui::CharacterComposer` Binary Patch](issues/issue_chromium_electron_cedilha_wayland.md)
* **Classic Windows Alt Codes (º, ª, §, °, ™):** [Evdev/Uinput `alt-numpad` Daemon](issues/issue_alt_codes_numpad_wayland.md)
* **Active NumLock at Boot & Keyboard Sync:** [XKB Configuration and Evdev Helper](issues/issue_cosmic_numlock_boot.md)

### 3. 🎨 Specialized Hardware & Peripherals
* **Smart Audio Switching (QCY H3S & Logitech G733):** [BlueZ D-Bus + HID++ 2.0 Daemon](guias/comutacao_inteligente_audio_bt_g733.md)
* **Wacom Intuos Pro S Pen Tablet (Left-Handed 180°):** [Native Kernel Driver vs OpenTabletDriver](issues/issue_opentabletdriver_wacom_bluetooth.md)
* **Ultrawide Streaming to Samsung TV (Moonlight Tizen):** [Sunshine Pairing and Resolutions](guias/como-parear-sunshine-moonlight-samsung-tv.md)
* **Full Android Phone Backup:** [ADB Extraction and Restoration Script](guias/como-fazer-backup-android.md)

### 4. ⚡ Automations, Daemons & Tests on COSMIC Desktop
* **Rclone Tray Indicators (Google Drive, Personal OneDrive, MEGA):** [Unified StatusNotifierItem Daemon](guias/indicadores_bandeja_rclone_cosmic.md)
* **COSMIC Panel Tray Icon for Espanso:** [Python StatusNotifierItem Daemon](issues/issue_espanso_wayland_tray_cosmic.md)
* **Dynamic Snippet Forms (EDF):** [GTK3 Runner with Focus Injection](issues/issue_edf_espanso_kando_cosmic.md)
* **Google Antigravity Acceleration and Sandboxing:** [AppArmor Profile and Wayland Flags](issues/issue_antigravity_dock_cosmic_launch.md)
* **High-Performance Video and Audio Recording:** [Kooha & Kando Workflow](guias/gravacao_de_tela_cosmic_kooha.md)
* **VLC Media Player Dark Interface:** [Complete QSS Customization](guias/tema_escuro_botoes_vlc.md)
* **Docker Container Updates:** [Automated Script (Compose & Standalone)](guias/como-atualizar-containers-docker.md)
* **Google Antigravity IDE Updates:** [Official Script with Cedilla & Wayland Patch](guias/como-atualizar-antigravity.md)
* **Homelab Backup Synchronization (umbrelOS):** [Low-Impact Daily Systemd Timer](guias/sincronizacao_backups_homelab.md)
* **Workstation & Homelab Hub (Native COSMIC GUI):** [Interface Architecture](guias/workstation_homelab_hub_gui.md) · [How to Build & Install in Menu](guias/compilar_e_instalar_workstation_hub.md) · [Daemons & Patches Panel](guias/daemons_hub.md)
* **Remote Control of Network Devices:** [Windows 11, Android Wi-Fi/scrcpy, Samsung Tizen & Alexa](guias/controle_remoto_dispositivos_rede.md)
* **Smart TV Diagnostics & Management (CLI + Hub):** [Samsung Tizen (SDB/API) & SEMP Google TV (Cast/ADB)](guias/diagnostico_gerenciamento_smart_tvs.md)
* **Automated Test Suite:** [Unit, Integration, Docker Sandbox & Rust](guias/guia_testes_automatizados.md)

---

## 🛡️ Engineering Guidelines and Canonical Principles
Before making any code changes, creating new scripts, or modifying operating system configurations, always consult:
👉 **[`AGENTS.md`](../AGENTS.md)** (Idempotency, `root` vs `$REAL_USER` execution context, configuration preservation, and mandatory test suite).
