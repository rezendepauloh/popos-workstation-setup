🌐 **Language / Idioma:** **English** | [Português (PT-BR)](melhorias_futuras_workstation.pt-BR.md)

# 🚀 Future Improvements & Optimizations Roadmap (Pop!_OS Workstation)

This document gathers a comprehensive analysis of recommended technical improvements for the workstation, divided by categories (Performance, Audio/Multimedia, Backup, Dev & Containers, Security, and Storage).

These are high practical-value suggestions to be evaluated and implemented in the future on demand.

---

## ⚡ 1. Kernel, Memory & I/O Performance

### 🔹 A. ZRAM with Zstandard Compression (`systemd-zram-generator`)
* **What it is:** Creates a dynamically compressed swap device directly in RAM using the ultra-fast **zstd** algorithm.
* **Benefit:** Drastically reduces swap writes to the NVMe SSD, extends drive lifespan, and prevents freezes when multiple heavy environments are open simultaneously (Antigravity IDE + VS Code + Docker + spaCy AI/NLP models).
* **How to implement:**
  ```bash
  sudo apt install -y systemd-zram-generator
  # Configure in /etc/systemd/zram-generator.conf
  ```

### 🔹 B. Increasing Inotify and File Descriptor Limits (`sysctl.d`)
* **What it is:** Kernel limits for real-time file monitoring.
* **Benefit:** Prevents errors such as *"ENOSPC: System limit for number of file watchers reached"* common in VS Code, Antigravity, Espanso, Vite/Node.js, and Rust Analyzer in projects with many files.
* **Suggested values (`/etc/sysctl.d/99-dev-limits.conf`):**
  ```ini
  fs.inotify.max_user_watches = 524288
  fs.inotify.max_user_instances = 1024
  fs.file-max = 2097152
  vm.dirty_ratio = 10
  vm.dirty_background_ratio = 5
  ```

---

## 🎧 2. Low-Latency Audio & High-Fidelity Bluetooth (PipeWire)

### 🔹 A. PipeWire Quantum Tuning
* **What it is:** Audio buffer optimization for the PipeWire server.
* **Benefit:** Reduces audio latency to under 10ms in games, calls, and media playback, eliminating micro-crackles (*pops/crackles*).
* **Configuration:** Set `default.clock.quantum = 512` in `~/.config/pipewire/pipewire.conf.d/latency.conf`.

### 🔹 B. Audiophile Bluetooth Codecs (LDAC / AAC / aptX HD)
* **What it is:** Full enablement of high-definition codecs in the `libspa-0.2-bluetooth` module.
* **Benefit:** Maximum sound quality when connecting modern Bluetooth headphones and speakers.

---

## 🛡️ 3. Security, Firewall & Local Network

### 🔹 A. Enabling UFW (System Firewall)
* **What it is:** Enabling the native Linux firewall with controlled rules.
* **Benefit:** Protects the machine against port scans on public/external Wi-Fi networks without blocking essential local development connections:
  * Allow: Private local network, LocalSend (`53317`), KDE Connect (`1714:1764`), development ports (`3000`, `5173`, `8000`, `8080`).
  * Block: All other unsolicited external incoming connections.

---

## 🐳 4. Dev, Docker & Container Maintenance

### 🔹 B. On-Demand Activation of the Docker Daemon (`docker.socket`)
* **What it is:** Configuring systemd to start the heavy Docker daemon only when the first `docker` or `docker compose` command is executed in the terminal.
* **Benefit:** Saves up to 500MB of RAM and CPU cycles during system startup, making login even faster.

### 🔹 C. Orphaned Image Cleanup Routine
* **What it is:** Integrating a `docker system prune -f --volumes` command (with confirmation or verification) into the `22_limpeza_otimizacao.sh` script to prevent gigabytes of old layers and images from accumulating on the SSD.

---

## 💾 5. Configuration Backup Automation (Dotfiles & Automations)

### 🔹 A. Scheduled Backup Script to Cloud / Storage HDD
* **What it is:** A simple script run weekly via Systemd Timer to compress and send an encrypted snapshot of vital folders:
  * `~/.config/espanso/` (STI automations and scripts)
  * `~/.config/copyq/` (Clipboard history)
  * `~/.config/kando/` (Radial menus)
  * `~/Documentos/Scripts/` (Post-installation suite)
  * SSH and GPG keys (`~/.ssh`)
* **Destination:** Automatically send to `~/GoogleDrive_Pessoal/Backups_Workstation/` or `/mnt/storage_930/Backups/`.

---

## 📊 6. Implementation Summary Table

All improvements below have been natively and declaratively integrated into the [`scripts/28_limpeza_otimizacao.sh`](../../scripts/28_limpeza_otimizacao.sh) module:

| Implemented Improvement | Status | Configuration Location |
| :--- | :---: | :--- |
| **ZRAM (Memory Compression)** | ✅ Active | Native Pop!_OS package (`zstd`, 16GB in RAM) |
| **Inotify / File Watcher Limits** | ✅ Integrated | `/etc/sysctl.d/99-dev-limits.conf` (`524288` watches, dirty ratios) |
| **On-Demand Docker Socket** | ✅ Integrated | `systemctl enable docker.socket` (daemon sleeps until called) |
| **Automatic Dotfiles Backup** | ✅ Integrated | `/usr/local/bin/backup-workstation` + weekly `backup-workstation.timer` |
| **UFW (Firewall with Dev Rules)** | ✅ Integrated | UFW with local ports allowed (Jellyfin, KDE Connect, Dev 3000/5173/8080) |
| **PipeWire Buffer Optimization** | ✅ Integrated | `~/.config/pipewire/pipewire.conf.d/99-low-latency.conf` (quantum 512) |
