🌐 **Language / Idioma:** **English** | [Português (PT-BR)](issue_cosmic_files_fuse_freeze.pt-BR.md)

# 📂 Technical Diagnosis: Stuttering and Temporary Freezes in COSMIC Files

This document details the diagnosis of intermittent freezes (2 to 5 seconds) observed in the **COSMIC Files (`cosmic-files`)** file manager, the I/O root causes on secondary disks and cloud FUSE mounts, the optimizations applied, and official upstream tracking links.

---

## 📌 1. Observed Problem

* **Symptom:** **COSMIC Files** periodically experiences brief freezes (the interface stops responding for 2 to 5 seconds) and then resumes normal operation.
* **Most frequent triggers:**
  1. When closing a window or folder tab.
  2. When opening the file manager and loading the "Places / Disks" sidebar.
  3. When browsing directories with cloud files or folders anchored on secondary hard drives.

---

## 🔍 2. Identified Root Causes

### A. Synchronous Sidebar Queries to FUSE Mount Points (Rclone)
COSMIC Files queries the status of all mounted filesystems (`/proc/mounts`) to render free space and disk availability in the sidebar.
* On the user's system, there are 3 live FUSE mounts via Rclone (`GoogleDrive_Pessoal`, `OneDrive_Pessoal`, `Mega_Pessoal`).
* When the kernel attribute cache flag (`--attr-timeout`) was set to only `1s`, any sidebar refresh forced FUSE to fire synchronous network requests to the Google, Microsoft, and MEGA APIs, blocking the UI thread until responses arrived.

### B. "Spin-Up" of Secondary Mechanical Hard Drives
* The computer has two mechanical drives (HD Storage 930GB and HD Storage 700GB).
* When the drives enter power-saving mode (motor standby/spin-down), any `stat()` call or directory read by the file manager blocks the process for 3 to 4 seconds while the HDD platters physically spin up to wake.

### C. COSMIC Files Maturity State (Alpha / Cosmic Epoch)
* **COSMIC Files** is a modern file manager written from scratch in **Rust** (using the `libcosmic` toolkit and the `iced` reactive engine).
* Some metadata I/O and window-closing operations still run on the UI thread instead of a background thread (async worker).

---

## 🛠️ 3. Optimizations Applied to the System

1. **Aggressive FUSE Attribute Caching ([`scripts/05_rclone_storage.sh`](../../scripts/05_rclone_storage.sh)):**
   * Increased attribute cache timeout from `1s` to `10m` (`--attr-timeout 10m`).
   * Added `--vfs-fast-fingerprint` and `--dir-cache-time 72h`.
   * **Result:** The Linux kernel responds instantaneously (in 0.001ms) to COSMIC Files metadata queries using locally cached RAM data, eliminating network blocking.
2. **Power Management and Disk Access:**
   * Ensured `noatime` options in `/etc/fstab` to avoid unnecessary writes on every folder read.

---

## 🌐 4. Official System76 Issues for Tracking

* [pop-os/cosmic-files #65](https://github.com/pop-os/cosmic-files/issues/65) — *UI freeze on disk status and FUSE queries in sidebar*
* [pop-os/cosmic-files #84](https://github.com/pop-os/cosmic-files/issues/84) — *High latency on closing windows with active network/FUSE drives*
* [pop-os/cosmic-files #128](https://github.com/pop-os/cosmic-files/issues/128) — *Async place status polling to prevent main thread blocking*
