🌐 **Language / Idioma:** **English** | [Português (PT-BR)](README.pt-BR.md)

# 🚀 Pop!_OS 24.04 LTS (COSMIC) - Automated Workstation Setup

[![OS](https://img.shields.io/badge/OS-Pop!__OS%2024.04%20LTS-48B9C7.svg)](https://system76.com/pop)
[![Desktop](https://img.shields.io/badge/Desktop-COSMIC%20(Wayland%20Native)-orange.svg)](https://github.com/pop-os/cosmic-epoch)
[![Display](https://img.shields.io/badge/Display-Ultrawide%203440x1440-9cf.svg)](#)
[![FreeRDP](https://img.shields.io/badge/FreeRDP-v3.x%20WinApps-blue.svg)](https://freerdp.com)
[![Docker](https://img.shields.io/badge/Docker-KVM%20%2B%20Services-2496ED.svg)](https://www.docker.com)
[![License](https://img.shields.io/badge/License-MIT-yellow.svg)](#)

> Complete post-install automation ecosystem, Infrastructure as Code (IaC), and idempotent provisioning to transform a high-performance Linux workstation running **COSMIC Desktop (`cosmic-comp` / native Wayland)** into an integrated environment for software development, productivity suites, engineering, remote work, and gaming.

---

## 📋 Table of Contents
1. [Highlights & What the Project Automates](#-highlights--what-the-project-automates)
   - [1. System, Kernel & I/O](#1-system-kernel--io)
   - [2. Peripherals, Ergonomics & Native Wayland](#2-peripherals-ergonomics--native-wayland)
   - [3. ArtCraft Suite & Office Productivity](#3-artcraft-suite--office-productivity)
   - [4. Advanced PDF Tools](#4-advanced-pdf-tools)
   - [5. Typing Automations, Clipboard & Kando](#5-typing-automations-clipboard--kando)
   - [6. Storage, Cloud & Local Network](#6-storage-cloud--local-network)
   - [7. Remote Work (MPMS), WinApps & Integrated OneDrive](#7-remote-work-mpms-winapps--integrated-onedrive)
   - [8. Gaming, Streaming & Media](#8-gaming-streaming--media)
2. [Repository Structure & Modules](#️-repository-structure--modules)
3. [Usage & Execution Guide](#️-usage--execution-guide)
   - [Full Automated Execution](#-full-automated-execution)
   - [List All Modules](#-list-all-modules)
   - [Run a Single Module](#-run-a-single-module)
   - [Run the Automated Test Suite](#-run-the-automated-test-suite)
   - [Quick IDE Repair (Wayland/GPU)](#-quick-ide-repair-google-antigravity--vs-code)
4. [Credits & Open-Source Projects](#-credits--open-source-projects)
5. [License & Disclaimer](#-license--disclaimer)

---

## 🚀 Highlights & What the Project Automates

### 1. System, Kernel & I/O
* **Optimized Swappiness (`vm.swappiness=10`):** Leverages 32 GB of RAM for maximum responsiveness, keeping the kernel focused on retaining active pages in cache.
* **Increased File Watchers (`fs.inotify.max_user_watches=524288`):** Prevents real-time file monitoring failures on large monorepos in Google Antigravity IDE, VS Code, and build tools.
* **Permanent Local DNS & Routing Domain (`~pk.local`):** `systemd-resolved` drop-in (`/etc/systemd/resolved.conf.d/99-local-dns.conf`) pointing to the local DNS server (`192.168.0.8`) with safe fallback to `1.1.1.1` and `~pk.local` resolution without mDNS conflicts.
* **Compressed ZRAM Swap (`zstd`):** Ultra-fast memory compression with top priority.
* **Automated Weekly TRIM (`fstrim.timer`):** Continuous preservation of NVMe SSD lifespan and read/write performance.

### 2. Peripherals, Ergonomics & Native Wayland
* **Surgical Binary Patch for Cedilla & Quotes in Electron/Chromium:**
  * Under native Wayland (`--ozone-platform=wayland`), Chromium/Electron engines use static tables where `' + c` resulted in `ć` (U+0107) and pressing `"` (<kbd>Shift</kbd>+<kbd>'</kbd>) twice produced the diaeresis `¨` (U+00A8).
  * The `/usr/local/bin/patch-cedilla-electron` utility ([scripts/daemons/patch_cedilla_electron.py](scripts/daemons/patch_cedilla_electron.py)) applies atomic byte replacement to **Google Antigravity IDE**, **VS Code**, **Google Chrome**, and **Brave**:
    * <kbd>'</kbd> + <kbd>c</kbd> = **`ç`** and <kbd>'</kbd> + <kbd>C</kbd> = **`Ç`**
    * <kbd>"</kbd> 2x = **`"`** (instead of `¨`)
    * <kbd>'</kbd> 2x = **`'`** (instead of `´`)
  * **APT Post-Invoke Hook** (`/etc/apt/apt.conf.d/99-patch-cedilla-electron`) ensuring transparent reapplication on every system update ([Docs/issues/issue_chromium_electron_cedilha_wayland.md](Docs/issues/issue_chromium_electron_cedilha_wayland.md)).
* **NumLock at Boot & LED Synchronization:**
  * COSMIC XKB layout configured with `options: Some("numpad:mac")` and evdev/uinput script `/usr/local/bin/numlock-on` to light up the physical keyboard LED at login ([Docs/issues/issue_cosmic_numlock_boot.md](Docs/issues/issue_cosmic_numlock_boot.md)).
* **Windows Alt Codes on Numpad (Native Wayland):**
  * Systemd-managed user daemon (`alt-numpad.service`) capturing key events via evdev/uinput:
    * <kbd>Alt</kbd> + <kbd>1</kbd><kbd>6</kbd><kbd>7</kbd> = **`º`** | <kbd>Alt</kbd> + <kbd>1</kbd><kbd>6</kbd><kbd>6</kbd> = **`ª`**
    * <kbd>Alt</kbd> + <kbd>0</kbd><kbd>1</kbd><kbd>6</kbd><kbd>7</kbd> = **`§`** | <kbd>Alt</kbd> + <kbd>0</kbd><kbd>1</kbd><kbd>7</kbd><kbd>6</kbd> = **`°`**
    * <kbd>Alt</kbd> + <kbd>0</kbd><kbd>1</kbd><kbd>5</kbd><kbd>3</kbd> = **`™`** | <kbd>Alt</kbd> + <kbd>0</kbd><kbd>1</kbd><kbd>6</kbd><kbd>9</kbd> = **`©`** | <kbd>Alt</kbd> + <kbd>0</kbd><kbd>1</kbd><kbd>7</kbd><kbd>4</kbd> = **`®`**
    * <kbd>Alt</kbd> + <kbd>0</kbd><kbd>1</kbd><kbd>5</kbd><kbd>1</kbd> = **`—`** | <kbd>Alt</kbd> + <kbd>0</kbd><kbd>1</kbd><kbd>4</kbd><kbd>9</kbd> = **`•`**
    * <kbd>Alt</kbd> + <kbd>8</kbd><kbd>8</kbd> = **`⭡`** | <kbd>Alt</kbd> + <kbd>6</kbd><kbd>6</kbd> = **`⭢`** | <kbd>Alt</kbd> + <kbd>2</kbd><kbd>2</kbd> = **`⭣`** | <kbd>Alt</kbd> + <kbd>4</kbd><kbd>4</kbd> = **`⭠`**
    * <kbd>Alt</kbd> + <kbd>2</kbd><kbd>4</kbd> = **`↑`** | <kbd>Alt</kbd> + <kbd>2</kbd><kbd>6</kbd> = **`→`** | <kbd>Alt</kbd> + <kbd>2</kbd><kbd>5</kbd> = **`↓`** | <kbd>Alt</kbd> + <kbd>2</kbd><kbd>7</kbd> = **`←`**
* **Logitech G502 X Gaming Mouse:**
  * 1000Hz polling rate, linear 1:1 `flat` profile without pointer acceleration via `ratbagctl`.
  * Onboard EEPROM programming: Button 3 = Paste, Button 4 = Kando Trigger (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F10</kbd>), Button 5 = Copy, Buttons 6 & 7 = Horizontal Scroll (Tilt Wheel).
* **Wacom Intuos Pro S (PTH-460) Pen Tablet:**
  * Native `wacom.ko` kernel driver with udev permissions and reliable Bluetooth pairing.
  * Ultrawide aspect ratio mapping (`DP-1`), Left-Handed 180° Mode configured natively in the COSMIC compositor.
  * Python/uinput ExpressKeys and Touch Ring daemon with zoom in/out and custom shortcuts.
* **Smart Audio Switching (QCY H3S Bluetooth & Logitech G733 HID++ 2.0):**
  * User daemon (`bt-audio-switcher.service` — [scripts/daemons/bt-audio-switcher.py](scripts/daemons/bt-audio-switcher.py)) monitoring the QCY H3S via BlueZ D-Bus and the real power state of the Logitech G733 wireless headset via HID++ 2.0 (`0x1F20` ADC Measurement), automatically switching the PipeWire output and migrating active streams to the powered-on headset or back to speakers ([Docs/guias/comutacao_inteligente_audio_bt_g733.md](Docs/guias/comutacao_inteligente_audio_bt_g733.md)).

### 3. ArtCraft Suite & Office Productivity
* **ArtCraft Suite as Operating System Default:**
  * **WordCraft (`ai.storyteller.wordcraft`)**: Modern default text editor for `.docx`, `.doc`, `.odt`, `.rtf`, and templates.
  * **GridCraft (`ai.storyteller.gridcraft`)**: High-productivity default spreadsheet app for `.xlsx`, `.xls`, `.ods`, `.csv`, and `.tsv`.
  * **DeckCraft (`ai.storyteller.deckcraft`)**: Modern default presentation app for `.pptx`, `.ppt`, `.odp`, and slides.
  * **ArtCraft Launcher**: Unified hub for updates and launching applications.
  * Automated synchronization in `~/.config/mimeapps.list` and `~/.config/cosmic-mimeapps.list`.

### 4. Advanced PDF Tools
* **PDFsam (Basic & Visual):**
  * Visual splitting, merging, rotation, and page reorganization for PDF documents integrated into the productivity menu.
* **Master PDF Editor 5 & Okular:**
  * Technical reading with complex bookmarks (Okular) and direct editing of text, fields, and signatures in PDFs (Master PDF Editor 5).

### 5. Typing Automations, Clipboard & Kando
* **Espanso v2.4.1 (Wayland Edition):**
  * Modern text expander integrated with a private snippet repository (`espanso-automacoes-sti`), native `EVDEV` backend, and interactive GTK3 graphical forms ([scripts/daemons/form_runner.py](scripts/daemons/form_runner.py)).
  * **Native COSMIC Panel Indicator (StatusNotifierItem):** Dedicated daemon [scripts/daemons/espanso-indicator.py](scripts/daemons/espanso-indicator.py) providing an interactive menu (Search Snippets, Pause/Resume, Open Config, and Restart) without creating ghost windows.
* **Kando v3.0.0 (Pie Menu):**
  * Radial pie menu triggered via <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F10</kbd> and the G502 X thumb button.
  * Centered mode disabled (`useFixedPosition: false`), opening directly under the mouse cursor on the ultrawide display.
* **CopyQ:** Advanced clipboard manager with history, tabs, and `StatusNotifierWatcher` bus integration.

### 6. Storage, Cloud & Local Network
* **Fixed Mount Points (`/etc/fstab`):**
  * NVMe SSD 01 (System): `/`
  * NVMe SSD 02 (Games): `/mnt/nvme_01`
  * Storage HDD 930: `/mnt/storage_930`
  * Storage HDD 700: `/mnt/storage_700` (with automatic anchoring of `~/Downloads`)
* **Synced Clouds (Rclone VFS) & Tray Indicators:**
  * Personal Google Drive (`~/GoogleDrive_Pessoal`), Personal OneDrive (`~/OneDrive_Pessoal`), and Personal MEGA (`~/Mega_Pessoal`) mounted as systemd services with on-demand VFS cache.
  * **Native COSMIC Panel Indicators (StatusNotifierItem):** Unified daemon [scripts/daemons/rclone-cloud-indicator.py](scripts/daemons/rclone-cloud-indicator.py) (`gdrive-indicator.service`, `onedrive-pessoal-indicator.service`, and `mega-indicator.service`) with dedicated SVG/PNG icons, real-time mount/space/VFS cache monitoring, cache flush (`SIGHUP`), service remount, and shortcuts to TExplorer (Nautilus fallback) and Web ([Docs/guias/indicadores_bandeja_rclone_cosmic.md](Docs/guias/indicadores_bandeja_rclone_cosmic.md)).
* **Local Samba Server (`/mnt/storage_700/samba`):**
  * Network share (`192.168.0.0/24`) with the `[Storage700]` share compatible with the UmbrelOS network.
* **Tailscale (WireGuard Mesh VPN):** Secure peer-to-peer VPN between computers, phones, and servers.
* **Android Device Backup & Restore via ADB ([util/android-backup/backup_android.sh](util/android-backup/backup_android.sh) & [util/android-backup/restore_android.sh](util/android-backup/restore_android.sh)):**
  * High-speed extraction and restoration of photos, documents, media, and installed apps with immediate re-indexing on Android.

### 7. Remote Work (MPMS), WinApps & Integrated OneDrive
* **Corporate OneDrive (MPMS) Natively Accessible on Linux:**
  * Direct access to corporate files via TExplorer (with Nautilus fallback) through local SMB/GVFS mount, without needing to open the Windows VM.
  * **Official Tray Indicator:** Daemon [scripts/daemons/onedrive-indicator.py](scripts/daemons/onedrive-indicator.py) (`onedrive-indicator.service`) with official SVG icon in the COSMIC top status bar and quick shortcuts to open the local folder, sync, SharePoint web, and virtual machine.
  * Flatpak overrides applied so sandboxed apps (such as ZapZap) can access and attach files directly from the OneDrive mount.
* **WinApps & Windows 11 KVM:**
  * KVM-accelerated Windows container provisioning (`dockurr/windows`) and application integration via FreeRDP 3 with transparent AutoLogon.
  * Saved RDP connection integrated into Remmina for one-click VM support and maintenance.
* **Corporate VPN MPMS (`openfortivpn`) & A3 Smartcard (SafeNet eToken / PKCS#11):**
  * SSL-VPN connection with two-factor authentication (2FA/OTP) without heavy proprietary clients.
  * Complete A3 Digital Certificate infrastructure (`pcscd`, `libccid`, `opensc`, `opensc-pkcs11`, `p11-kit-proxy.so` registered in the NSS vault `~/.pki/nssdb` for Chrome/Brave, and optional `libeTPkcs11.so` support via `config/safenet/`).
  * Native Smartcard redirection (`sharesmartcard=1`) in the **Remmina** RDP profile for transparent use of the USB token (`0529:0620` SafeNet Token JC) on the remote Windows workstation ([Docs/guias/smartcard_safenet_etoken_remmina.md](Docs/guias/smartcard_safenet_etoken_remmina.md)).

### 8. Gaming, Streaming & Media
* **Epic Games Launcher & Heroic:** Epic Games launcher integrated into the "Games" category of the COSMIC App Library with initialized Proton prefix.
* **Steam, Gamemode & MangoHud:** Maximum gaming acceleration and real-time FPS/hardware metrics overlay.
* **Sunshine Game Streamer (GameStream Host):** Ultra-low-latency self-hosted streaming server paired with Samsung Smart TVs (Moonlight Tizen) with automatic 21:9 to 16:9 switching ([Docs/guias/como-parear-sunshine-moonlight-samsung-tv.md](Docs/guias/como-parear-sunshine-moonlight-samsung-tv.md)).
* **VLC Media Player:** Custom profile with dark theme and Qt Style Sheets button fix ([Docs/guias/tema_escuro_botoes_vlc.md](Docs/guias/tema_escuro_botoes_vlc.md)).
* **GIMP with PhotoGIMP:** Graphical interface mirrored after Adobe Photoshop with all classic shortcuts.
* **Native Screen Recorder (Kooha):** High-frame-rate capture (MP4/WebM) via global shortcut and Kando integration.

### 9. Printer & Scanner (Workstation Hub)
* **Driverless Network Printing & Scanning (Epson EcoTank L4360):** Automatic detection via CUPS / IPP Everywhere (`cups-browsed`, fallback `printer-driver-escpr`) and SANE / eSCL (`sane-airscan`, **Document Scanner** / `simple-scan`).
* **Workstation Hub — Printer Tab:** Native COSMIC tab ([`workstation-hub/src/views/printer.rs`](workstation-hub/src/views/printer.rs)) featuring real-time ink levels via IPP (`marker-names`, `marker-colors`, `marker-levels`, `marker-low-levels`), active CUPS print queue with one-click cancel, SANE scanner list, and quick actions (set default printer, test page, printer web panel, and CUPS UI).
* **Configuration & Docs:** Optional `.env` overrides (`PRINTER_LABEL`, `PRINTER_QUEUE`, `PRINTER_HOST`, `PRINTER_IPP_URI`), documented in [`Docs/guias/printer-and-scanner.md`](Docs/guias/printer-and-scanner.md), with tests in `tests/unit/test_printer_service.py` and `workstation-hub/tests/printer_service.rs`.

---

## 🏗️ Repository Structure & Modules

```text
.
├── AGENTS.md                           # AI Agent & Autonomous Engineering Guidelines
├── setup_popos.sh                      # Modular Central Orchestrator (--list, --test, --force, --repair-ides)
├── Dockerfile                          # Headless test & sandbox environment
├── .dockerignore                       # Exclusion of secrets (.env, rclone.conf, keys) from Docker build
├── config/                             # Centralized Configuration Files
│   ├── icons/                          # Dedicated SVG icons (Google Drive, Personal OneDrive, MEGA)
│   ├── rclone/                         # Rclone profiles and credentials
│   ├── ssl/                            # Corporate CA certificates (MPMS)
│   └── systemd/                        # Systemd drop-ins and user units
├── scripts/                            # Independent Provisioning Modules
│   ├── 00_comum.sh                     # Base library (colors, checkpoints, REAL_USER, utility functions)
│   ├── 01_otimizacao_sistema.sh        # Swappiness=10, inotify=524288, and local DNS (~pk.local)
│   ├── 02_teclado_cedilha_numlock.sh   # US-Intl layout, Cedilla ('+c = ç), and permanent NumLock
│   ├── 03_atualizacao_sistema.sh       # APT upgrade, Pop Recovery, and firmware
│   ├── 04_pacotes_base_dev.sh          # CLI tools, compilers, NVM, Node.js, and Rust
│   ├── 05_rclone_storage.sh            # Rclone FUSE mounts (GDrive, OneDrive, MEGA)
│   ├── 06_softwares_workflow.sh        # Essential apps, Espanso v2.4.1, Kando v3.0.0, and Flatpaks
│   ├── 07_powershell7.sh               # Official Microsoft PowerShell 7 (pwsh) and Oh My Posh
│   ├── 08_antigravity_ide.sh           # Google Antigravity IDE (AppArmor, Wayland flags, shortcuts)
│   ├── 09_onlyoffice_padrao.sh         # ArtCraft Suite (WordCraft, GridCraft, DeckCraft) & TExplorer as default
│   ├── 10_cosmic_applets_custom.sh     # COSMIC Applets (Now Playing, Sysmon, Status Hub, Weather, YapCap, Drives)
│   ├── 11_mouse_gaming.sh              # Logitech G502 X (1000Hz, flat profile, onboard macros)
│   ├── 12_wacom_tablet.sh              # wacom.ko kernel driver, Left-Handed mode, and ExpressKeys daemon
│   ├── 13_kando_restore.sh             # Kando v3 menu restoration & conversion (under-cursor mode)
│   ├── 14_cosmic_theme_restore.sh      # COSMIC/GTK/Qt themes, floating window rules, and VLC fix
│   ├── 15_cosmic_menu_dock.sh          # Smart App Library categories and pinned Dock items
│   ├── 16_ide_config_restore.sh        # VS Code and Antigravity settings synchronization
│   ├── 17_zsh_p10k_setup.sh            # Zsh, Oh-My-Zsh, Powerlevel10k, and MesloLGS NF fonts
│   ├── 18_jogos_performance.sh         # Steam, Heroic, Epic Games, Gamemode, MangoHud, and Sunshine
│   ├── 19_flatpak_permissions.sh       # Filesystem overrides (/run/user/gvfs) and D-Bus
│   ├── 20_manutencao_ssds.sh           # Weekly fstrim.timer activation
│   ├── 21_autostart_config.sh          # Staggered login autostart management
│   ├── 22_openrgb_iluminacao.sh        # OpenRGB and udev rules for ASUS Aura
│   ├── 23_trabalho_remoto_vpn_rdp.sh   # MPMS VPN (openfortivpn 2FA), Remmina, and Office PWAs
│   ├── 24_pdf_editors.sh               # Master PDF Editor 5 and Okular
│   ├── 25_samba_storage.sh             # Local Samba server (/mnt/storage_700/samba)
│   ├── 26_winapps_office.sh            # WinApps (KVM-accelerated Windows, FreeRDP 3, and OneDrive SMB)
│   ├── 27_tailscale.sh                 # Tailscale Mesh VPN (WireGuard)
│   ├── 28_limpeza_otimizacao.sh        # Cleanup, on-demand Docker socket, PipeWire low-latency, and backups
│   ├── docs/                           # Documentation Validators
│   │   └── check-docs-i18n.sh          # Bilingual documentation (EN + PT-BR) parity validator
│   └── daemons/                        # Python Daemons & Utilities (Background Services)
│       ├── alt-numpad-daemon.py        # Windows Alt Codes daemon under Wayland (evdev/uinput)
│       ├── bt-audio-switcher.py        # Automatic audio switching (QCY H3S Bluetooth, Logitech G733 HID++ 2.0, speakers)
│       ├── espanso-indicator.py        # Native StatusNotifierItem tray indicator for Espanso
│       ├── form_runner.py              # GTK3 graphical forms with focus injection for Espanso
│       ├── onedrive-indicator.py       # Official tray indicator with menu for corporate OneDrive
│       ├── patch_cedilla_electron.py   # Cedilla and quotes binary patch for Chromium/Electron
│       ├── rclone-cloud-indicator.py   # StatusNotifierItem tray indicator (GDrive, Personal OneDrive, MEGA)
│       └── wacom-expresskeys-daemon.py # ExpressKeys and Touch Ring daemon for Wacom Intuos Pro S
├── tests/                              # Automated Test Suite (Unit & Integration)
│   ├── run_all.py                      # Unified runner with ANSI color report
│   ├── test_in_docker.sh               # Full Docker container sandbox with mocks
│   ├── unit/                           # Bash/Python syntax, 00_comum.sh, and daemon tests
│   └── integration/                    # CLI orchestrator and module rule tests
├── util/                               # Maintenance & Hardware Utilities
│   ├── android-backup/
│   │   ├── backup_android.sh           # Automated Android phone backup via ADB
│   │   └── restore_android.sh          # Assisted restoration on formatted phone via ADB
│   ├── docker-update/
│   │   └── update_containers.sh        # Automated Docker container updates (Compose & Standalone)
│   ├── remote-devices/                 # Remote control & maintenance of network devices
│   │   ├── android_remote.sh           # ADB Wi-Fi/Tailscale, trim-caches, and scrcpy
│   │   ├── ha_alexa_remote.sh          # Home Assistant / Alexa TTS integration
│   │   ├── network_scan.sh             # LAN (ARP), mDNS, and Tailscale discovery
│   │   ├── samsung_tv_remote.py        # Samsung Tizen LAN control (:8001) and Wake-on-LAN
│   │   ├── tv_diagnostics.py           # Diagnostics, apps, SDB/ADB, and sideload (Samsung Tizen + SEMP Google TV)
│   │   └── win_remote.sh               # Windows 11 via OpenSSH, RDP, and Wake-on-LAN
│   ├── texplorer/
│   │   └── install_texplorer.sh        # Patched TExplorer install & build (Wayland app_id + SMB GVFS)
│   ├── update-antigravity/
│   │   └── update_antigravity.sh       # Google Antigravity IDE update with cedilla/Wayland patch
│   └── winapps/                        # Debloat, AutoLogon, and OneDrive sync scripts for Windows VM (WinApps)
│       ├── onedrive.svg                # Official Microsoft OneDrive vector icon
│       ├── otimizar_winapps_vm.cmd     # Launcher with automatic Administrator elevation
│       ├── otimizar_winapps_vm.ps1     # Telemetry, bloatware, and service removal script
│       ├── setup_autologon.bat         # AutoLogon and lock screen bypass setup
│       ├── sync_onedrive.ps1           # Silent corporate OneDrive sync inside VM
│       └── sync_onedrive.vbs           # Silent no-console wrapper for sync_onedrive.ps1
├── workstation-hub/                    # Native COSMIC GUI (Rust + libcosmic) decoupled from CLI scripts
│   ├── Cargo.toml                      # Cargo manifest (libcosmic, portable-pty, tokio)
│   ├── justfile                        # Recipes: build-release, test, install, uninstall
│   ├── res/                            # .desktop shortcut, metainfo, and SVG icon for COSMIC menu
│   ├── src/                            # Rust source code (models/, services/, views/)
│   └── tests/                          # Rust unit and integration tests
├── Logs/                               # Execution Logs and Setup Checkpoints
│   └── .setup_progress.log             # Completed modules history
└── Docs/                               # Technical Reports and Specialized Manuals (EN + PT-BR)
    ├── README.md                       # Unified central documentation index
    ├── guias/                          # Practical Manuals and Configuration Guides
    │   ├── compilar_e_instalar_workstation_hub.md
    │   ├── daemons_hub.md
    │   ├── workstation_homelab_hub_gui.md
    │   ├── como-fazer-backup-android.md
    │   ├── como-atualizar-containers-docker.md
    │   ├── como-atualizar-antigravity.md
    │   ├── como-parear-sunshine-moonlight-samsung-tv.md
    │   ├── comutacao_inteligente_audio_bt_g733.md
    │   ├── controle_remoto_dispositivos_rede.md
    │   ├── diagnostico_gerenciamento_smart_tvs.md
    │   ├── gravacao_de_tela_cosmic_kooha.md
    │   ├── guia_testes_automatizados.md
    │   ├── indicadores_bandeja_rclone_cosmic.md
    │   ├── nautilus_gerenciador_arquivos_padrao.md
    │   ├── texplorer_gerenciador_arquivos_padrao.md
    │   ├── onedrive_winapps_mpms_guia.md
    │   ├── otimizacao_debloat_winapps_vm.md
    │   ├── sincronizacao_backups_homelab.md
    │   ├── smartcard_safenet_etoken_remmina.md
    │   └── tema_escuro_botoes_vlc.md
    ├── issues/                         # Bug Diagnostics and Solutions (Wayland/Hardware/Upstream)
    │   ├── issue_alt_codes_numpad_wayland.md
    │   ├── issue_antigravity_dock_cosmic_launch.md
    │   ├── issue_chromium_electron_cedilha_wayland.md
    │   ├── issue_cosmic_files_fuse_freeze.md
    │   ├── issue_cosmic_numlock_boot.md
    │   ├── issue_cursor_blurry_gtk4_wayland.md
    │   ├── issue_edf_espanso_kando_cosmic.md
    │   ├── issue_espanso_wayland_tray_cosmic.md
    │   ├── issue_opentabletdriver_wacom_bluetooth.md
    │   └── issue_windows11_home_rdp_bloqueado.md
    ├── planejamento/                   # Roadmaps and Future Improvements
    │   └── melhorias_futuras_workstation.md
    └── relatorios/                     # Session Histories, Audits, and Context
        ├── auditoria_seguranca_workstation.md
        └── contexto_proxima_conversa.md
```

---

## ⚙️ Usage & Execution Guide

### 🚀 Full Automated Execution:
Runs all modules sequentially and idempotently, automatically skipping already completed ones:
```bash
sudo ./setup_popos.sh
```

### 📋 List All Modules:
```bash
./setup_popos.sh --list
```

### 🧪 Run the Automated Test Suite:
Validates syntax of all Bash scripts and Python daemons, idempotency library, binary patches, bilingual docs parity, and module coherence (runs in ~0.4s):
```bash
./setup_popos.sh --test
```

### 🎯 Run a Single Module:
```bash
# By number or name via orchestrator:
sudo ./setup_popos.sh 06
sudo ./setup_popos.sh 12

# Or by calling the script directly:
sudo ./scripts/06_softwares_workflow.sh
sudo ./scripts/12_wacom_tablet.sh
```

### 🔄 Force Re-execution (Clear Checkpoints):
```bash
sudo ./setup_popos.sh --force
```

### 🔧 Quick IDE Repair (Google Antigravity & VS Code):
Clears residual locks (`code.lock`), corrupted Wayland GPU/Dawn caches, and reapplies stability flags:
```bash
./setup_popos.sh --repair-ides
# (or via alias: ./setup_popos.sh --fix-ides)
```

### 🖥️ Native COSMIC GUI (`workstation-hub`):
Desktop application in **Rust + `libcosmic`** (completely decoupled from the CLI) to manage post-install modules, utilities (`util/`), tests (`tests/`), PTY logs, `.env` vault (`0600`), and Homelab SSH operations (`umbrelos-scripts`):
```bash
cd workstation-hub
just test      # Rust unit tests
just install   # Builds release and registers in the Pop!_OS main menu
```
See the full guide in [Docs/guias/compilar_e_instalar_workstation_hub.md](Docs/guias/compilar_e_instalar_workstation_hub.md) and the daemons tab documentation in [Docs/guias/daemons_hub.md](Docs/guias/daemons_hub.md).

---

## 🌟 Credits & Open-Source Projects

This provisioning ecosystem is built on top of outstanding open-source projects and the Linux community. We extend our thanks to the original authors:

| Software / Project | Description / Usage in Setup | Repository / Official Link |
| :--- | :--- | :--- |
| **System76 COSMIC Desktop** | Next-generation desktop environment in Rust (`cosmic-comp`, `cosmic-settings`, `cosmic-panel`, `cosmic-files`) | [pop-os/cosmic-epoch](https://github.com/pop-os/cosmic-epoch) |
| **ArtCraft Suite** | Modern document productivity suite (WordCraft, GridCraft, DeckCraft, and Launcher) | [ArtCraft Suite](https://getartcraft.com/) |
| **PDFsam (Basic & Visual)** | Intuitive visual splitting, merging, and rotation of PDF pages | [torakiki/pdfsam](https://github.com/torakiki/pdfsam) |
| **Master PDF Editor** | Advanced editor for creating and directly modifying PDF content and annotations | [Code Industry Master PDF](https://code-industry.net/masterpdfeditor/) |
| **Okular** | Universal document reader from the KDE community with advanced bookmark support | [KDE/okular](https://invent.kde.org/graphics/okular) |
| **Espanso** | Privacy-focused Rust text expander used for typing automations | [espanso/espanso](https://github.com/espanso/espanso) |
| **Kando** | High-performance cross-platform radial pie menu | [kando-menu/kando](https://github.com/kando-menu/kando) |
| **WinApps** | Running Windows apps (Microsoft 365) via KVM-accelerated container with FreeRDP | [winapps-org/winapps](https://github.com/winapps-org/winapps) |
| **Dockurr Windows** | Docker image for Windows virtualization on Linux with KVM support | [dockur/windows](https://github.com/dockur/windows) |
| **FreeRDP 3** | High-speed open-source implementation of the RDP protocol | [FreeRDP/FreeRDP](https://github.com/FreeRDP/FreeRDP) |
| **Sunshine Game Streamer** | Low-latency self-hosted streaming server for Moonlight | [LizardByte/Sunshine](https://github.com/LizardByte/Sunshine) |
| **Moonlight Game Streaming** | High-performance game streaming client | [moonlight-stream/moonlight-qt](https://github.com/moonlight-stream/moonlight-qt) |
| **Moonlight Tizen** | Moonlight client port for Samsung Tizen OS TVs | [brightcraft/moonlight-tizen](https://github.com/brightcraft/moonlight-tizen) |
| **Apps2Samsung** | Tizen package installer and manager for Samsung Smart TVs | [Apps2Samsung/Apps2Samsung](https://github.com/Apps2Samsung/Apps2Samsung) |
| **CopyQ** | Advanced clipboard manager with history and scripting | [hluk/CopyQ](https://github.com/hluk/CopyQ) |
| **Rclone** | Ultimate utility for cloud synchronization and FUSE mounting | [rclone/rclone](https://github.com/rclone/rclone) |
| **PhotoGIMP** | GIMP customization patch for an Adobe Photoshop-like interface | [Diolinux/PhotoGIMP](https://github.com/Diolinux/PhotoGIMP) |
| **Kooha** | Modern, elegant, native Wayland screen recorder | [SeaDve/Kooha](https://github.com/SeaDve/Kooha) |
| **LocalSend** | Cross-platform local file sharing over Wi-Fi | [localsend/localsend](https://github.com/localsend/localsend) |
| **Jellyfin Desktop** | Desktop streaming client for the Jellyfin media center | [jellyfin/jellyfin-media-player](https://github.com/jellyfin/jellyfin-media-player) |
| **Libratbag & Piper** | Hardware configuration and onboard memory programming for gaming mice (G502 X) | [libratbag/libratbag](https://github.com/libratbag/libratbag) |
| **Libwacom & Linux Wacom** | Native drivers and identification libraries for Wacom pen tablets | [linuxwacom/libwacom](https://github.com/linuxwacom/libwacom) |
| **OpenFortiVPN** | Open-source client for Fortinet SSL-VPN connections with 2FA | [adrienverge/openfortivpn](https://github.com/adrienverge/openfortivpn) |
| **Remmina** | Full-featured Remote Desktop client (RDP, VNC, SSH) for Linux | [FreeRDP/Remmina](https://github.com/FreeRDP/Remmina) |
| **OpenRGB** | Universal hardware RGB lighting control and synchronization | [CalcProgrammer1/OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB) |
| **Flatseal** | Graphical permissions manager for Flatpak applications | [tchx84/Flatseal](https://github.com/tchx84/Flatseal) |
| **Bitwarden** | Open-source cross-platform password manager (Flatpak) | [bitwarden/clients](https://github.com/bitwarden/clients) |
| **Tailscale** | Secure mesh VPN built on the WireGuard protocol | [tailscale/tailscale](https://github.com/tailscale/tailscale) |
| **RustDesk** | Low-latency open-source remote access (TeamViewer/AnyDesk alternative) | [rustdesk/rustdesk](https://github.com/rustdesk/rustdesk) |
| **balenaEtcher** | Graphical ISO/IMG image writer for USB drives and SD cards | [balena-io/etcher](https://github.com/balena-io/etcher) |
| **scrcpy** | High-definition Android screen mirroring and control via USB/Wi-Fi | [Genymobile/scrcpy](https://github.com/Genymobile/scrcpy) |
| **RcloneUI & Celeste** | Modern graphical interfaces for cloud management and sync via Rclone | [RcloneUI](https://github.com/rclone/rclone-ui) & [Celeste](https://github.com/hwittenborn/celeste) |
| **COSMIC Tweaks & Camera** | Advanced tuning tools and native camera for COSMIC Desktop | [cosmic-utils](https://github.com/cosmic-utils) |
| **Heroic Games Launcher** | Open-source launcher for Epic Games, GOG, and Amazon Games with Proton support | [Heroic-Games-Launcher/HeroicGamesLauncher](https://github.com/Heroic-Games-Launcher/HeroicGamesLauncher) |
| **AntiMicroX** | Graphical mapping of gamepads and controllers to keyboard and mouse | [AntiMicroX/antimicrox](https://github.com/AntiMicroX/antimicrox) |
| **GameMode & MangoHud** | Automatic CPU/GPU optimization for games and real-time metrics overlay | [GameMode](https://github.com/FeralInteractive/gamemode) & [MangoHud](https://github.com/flightlessmango/MangoHud) |
| **Nextcloud Desktop** | File synchronization client for private Nextcloud servers | [nextcloud/desktop](https://github.com/nextcloud/desktop) |
| **VLC Media Player** | Universal media player with custom dark theme via QSS | [videolan/vlc](https://code.videolan.org/videolan/vlc) |
| **GIMP** | Advanced image editor and graphics manipulation (with PhotoGIMP patch) | [GNOME/gimp](https://gitlab.gnome.org/GNOME/gimp) |
| **qView & Loupe** | Fast and minimalist image viewers for Linux desktop | [qView](https://github.com/jurplel/qView) & [Loupe](https://gitlab.gnome.org/GNOME/loupe) |
| **Mozilla Firefox** | Open-source web browser focused on privacy and open standards | [mozilla/gecko-dev](https://github.com/mozilla/gecko-dev) |
| **Telegram Desktop** | Official instant messaging client (Flatpak) | [telegramdesktop/tdesktop](https://github.com/telegramdesktop/tdesktop) |
| **PowerShell 7 & Oh My Posh** | Microsoft cross-platform shell and prompt theme engine | [PowerShell](https://github.com/PowerShell/PowerShell) & [Oh My Posh](https://github.com/JanDeDobbeleer/oh-my-posh) |
| **fzf & zoxide** | Interactive fuzzy terminal search and smart directory navigation | [fzf](https://github.com/junegunn/fzf) & [zoxide](https://github.com/ajeetdsouza/zoxide) |
| **Bibata Cursor Theme** | Modern and accessible open-source cursor theme | [ful1e5/Bibata_Cursor](https://github.com/ful1e5/Bibata_Cursor) |
| **OpenSC & p11-kit** | PKCS#11 libraries for Smartcards and A3 digital tokens | [OpenSC/OpenSC](https://github.com/OpenSC/OpenSC) |
| **Powerlevel10k** | High-performance Zsh theme with instant prompt and git status | [romkatv/powerlevel10k](https://github.com/romkatv/powerlevel10k) |
| **COSMIC Status Hub** | Native tray applet (`StatusNotifierItem`) with compact drawer, pinning, and live reordering | [marcelogomes90/cosmic-ext-applet-status-hub](https://github.com/marcelogomes90/cosmic-ext-applet-status-hub) |
| **COSMIC Sysmon** | Minimalist monochrome CPU, RAM, GPU, disk, and network monitor for the COSMIC panel | [leonardo-panseri/cosmic-ext-applet-sysmon](https://github.com/leonardo-panseri/cosmic-ext-applet-sysmon) |
| **ZapZap** | Native WhatsApp Desktop client for Linux (Flatpak) | [rafatosta/zapzap](https://github.com/rafatosta/zapzap) |
| **Community COSMIC Applets** | Mini-apps for the COSMIC panel and dock: Now Playing, Weather, YapCap, and Drives | [cosmic-utils](https://github.com/cosmic-utils) & [DiegoMMR](https://github.com/DiegoMMR) |

---

## 📄 License & Disclaimer

This project is released under the **[MIT](LICENSE)** license. All scripts are designed with a focus on idempotency, data integrity, and compatibility with Pop!_OS 24.04 LTS under the COSMIC Desktop ecosystem.
