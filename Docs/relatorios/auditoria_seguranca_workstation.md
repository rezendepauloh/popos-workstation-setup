🌐 **Language / Idioma:** **English** | [Português (PT-BR)](auditoria_seguranca_workstation.pt-BR.md)

# 🛡️ Security Audit & Hardening Dossier (DevSecOps)

> **Scope:** Complete static application security testing (SAST), network attack surfaces, secrets management, privilege escalation, and sensitive data sanitization audit of the `popos-workstation-setup` repository.  
> **Status:** 100% Remediated and Automated via Test Suite (`tests/unit/test_security_audit.py`).

---

## 📊 1. Executive Summary

An exhaustive line-by-line review was conducted across all **29 Bash modules (`scripts/00` to `28`)**, **7 Python daemons (`scripts/daemons/`)**, **maintenance utilities (`util/`)**, **containerization (`Dockerfile`)**, and **documentation (`Docs/`)**.

The identified vulnerabilities were classified by severity (**Critical**, **High**, **Medium**, and **Low**) and fully remediated without breaking idempotency or native Wayland/COSMIC workflows.

---

## 🚨 2. Critical & High Vulnerabilities Remediated

### 2.1. Hardcoded Credentials, Hashes, and Personal Identifiers (Critical)
* **Diagnosis:**
  - Plaintext real password (`M!n***`) was hardcoded as a fallback in `scripts/26_winapps_office.sh`, `util/winapps/otimizar_winapps_vm.ps1`, and `util/winapps/setup_autologon.bat`.
  - Static Remmina 3DES ciphertext (`1gm8***==`) was exposed in `scripts/26_winapps_office.sh`.
  - Real Bluetooth MAC addresses of the user's peripherals (`84:AC:***` and `E0:9F:***`), corporate hostname (`MPE-***`), and absolute user paths were hardcoded in scripts and documents.
  - Unnecessary high-risk variable `SUDO_PASS***` was present in the `.env.example` template.
* **Fix Applied:**
  - All hardcoded passwords and hashes were eradicated and replaced with exclusive reading of environment variables from `.env` (`WINAPPS_RDP_PASSWORD`), aborting sensitive operations if the credential is not configured.
  - MAC addresses in `scripts/12_wacom_tablet.sh` and `scripts/daemons/bt-audio-switcher.py` now read `MAC_WACOM_INTUOS`, `MAC_QCY_H3S`, and `BT_AUDIO_DEVICE_NAME` from the environment, with dynamic discovery via BlueZ D-Bus / `bluetoothctl`.
  - Hardcoded paths in `scripts/09_onlyoffice_padrao.sh` were parameterized with `$REAL_HOME`.

---

### 2.2. Remote Code Execution (RCE) via Window Title and ADB Injection (Critical)
* **Diagnosis:**
  - In `scripts/06_softwares_workflow.sh` (`~/.local/bin/chamar_espanso_acao`), the focused Wayland window title (`$TARGET_TITLE`, controllable by any open web page in the browser or external document) was interpolated directly inside inline Python code (`target_title = '''$TARGET_TITLE'''`). A page title containing `''' + __import__('os').system('...') + '''` executed arbitrary commands in the user session.
  - In `util/backup_android.sh` and `util/restore_android.sh`, ADB outputs and folder names were interpolated via `'''$raw'''` and `'''$text'''` in `python3 -c` calls, in addition to unescaped paths in `adb shell`.
  - In modules `02`, `06`, `13`, `14`, `16`, and `26`, Bash variables were interpolated inside Python code strings or used `os.path.expanduser('~')` under `sudo` (incorrectly resolving to `/root`).
* **Fix Applied:**
  - All `python3 -c` calls and Python heredocs were updated to use static code (single quotes) receiving parameters strictly via `sys.argv[1:]`.
  - Remote paths in `adb shell` now use safe escaping via `printf "%q"` and strict regular expression validation (`^[a-zA-Z0-9._]+$`) for APK package names.

---

### 2.3. Exposure of Passwordless VNC Web Console (`:8006`) and RDP (`:3389`) on the Network (Critical)
* **Diagnosis:**
  - In `scripts/26_winapps_office.sh`, the Windows 11 container `docker-compose.yml` (`dockurr/windows`) published `"8006:8006"` and `"3389:3389"` on all interfaces (`0.0.0.0`).
  - Because Docker manipulates the `DOCKER` chain in `iptables`/`nftables` before UFW input rules, any device on the same network (LAN/Wi-Fi) could access `http://<host-ip>:8006` and directly control the already-authenticated Windows 11 session (AutoLogon) with **Corporate OneDrive (MPMS)** mounted.
* **Fix Applied:**
  - Container ports strictly bound to the loopback interface: `"127.0.0.1:8006:8006"`, `"127.0.0.1:3389:3389/tcp"`, and `"127.0.0.1:3389:3389/udp"`.
  - Applied `chmod 600` to `docker-compose.yml` and `setup_autologon.bat`.

---

### 2.4. Local Privilege Escalation (`sudoers`), TLS Pinning Bypass, and VPN OTP Leak (High)
* **Diagnosis:**
  - In `scripts/23_trabalho_remoto_vpn_rdp.sh`, the `/etc/sudoers.d/openfortivpn-mpms` rule granted unrestricted `NOPASSWD: /usr/bin/openfortivpn`. Any process running as `$REAL_USER` could immediately escalate to `root` using `-c /tmp/malicious.conf` or `--pppd-plugin=/tmp/root.so` (classic *GTFObins* vector).
  - The `vpn-mpms` script ran `openssl s_client` on every connection and overwrote `--trusted-cert "$LIVE_CERT"`, nullifying protection against *Man-in-the-Middle* (MITM) attacks even when `VPN_TRUSTED_CERT` was defined in `.env`.
  - The 2FA token (`-o "$VPN_INPUT_OTP"`) and RDP password were passed via command line, becoming visible in `/proc/<pid>/cmdline` (`ps aux`).
* **Fix Applied:**
  - Created the privileged wrapper `/usr/local/sbin/openfortivpn-mpms-helper` (`root:root`, `chmod 750`), which pins the base file `/etc/openfortivpn/mpms.conf`, blocks external arguments, and receives the OTP/password via `stdin` into an ephemeral `0600` file in `/run/openfortivpn-mpms.XXXXXX.conf`.
  - The `/etc/sudoers.d/openfortivpn-mpms` file now exclusively authorizes `/usr/local/sbin/openfortivpn-mpms-helper`.
  - *Certificate Pinning* (`VPN_TRUSTED_CERT`) from `.env` is strictly respected; automatic discovery occurs only in TOFU (*Trust On First Use*) mode if the certificate is blank.
  - The RDP password is passed to the keyring script via a restricted environment variable (`RDP_PASSWORD_ENV`) instead of `sys.argv`.

---

### 2.5. Passwordless Samba Account (`smbpasswd -n`) and FUSE `--allow-other` (High)
* **Diagnosis:**
  - `scripts/25_samba_storage.sh` ran `sudo smbpasswd -a -n "$REAL_USER"` when executed in non-interactive mode without `SAMBA_PASSWORD`, enabling passwordless access to the `[Storage700]` share.
  - `scripts/05_rclone_storage.sh` enabled `user_allow_other` in `/etc/fuse.conf` and mounted personal Google Drive, OneDrive, and MEGA with `--allow-other`, exposing personal cloud files to other UIDs/containers on the system.
* **Fix Applied:**
  - Removed the `-n` flag from `smbpasswd`: without a defined password, the Samba account is not enabled without authentication.
  - Removed `--allow-other` from Rclone FUSE units and pinned `--rc-addr 127.0.0.1:5572` in the Rclone WebUI launcher.

---

### 2.6. UFW Firewall, Udev (`0666`), Backups, HTTPS, and `.env` Hardening (Medium)
* **Diagnosis & Fixes:**
  1. **UFW Firewall (`scripts/28_limpeza_otimizacao.sh`):** Removed the overly broad `ufw allow from 192.168.0.0/24` rule (which opened all ports to the LAN) and restricted KDE Connect, LocalSend, Sunshine, Syncthing, and Dev server ports (`3000:3010`, `5173`, `8000:8080`) exclusively to the `192.168.0.0/24` subnet (instead of `0.0.0.0/0`).
  2. **Weekly Backup (`scripts/28_limpeza_otimizacao.sh`):** Added `umask 077`, replaced the insecure `/tmp/Backups_Workstation` fallback with `$HOME/.local/share/Backups_Workstation` (`0700`), and excluded private SSH keys (`--exclude='.ssh/id_*'`, `*.pem`, `*.key`) from the unencrypted tarball.
  3. **Udev Rules (`scripts/02` and `scripts/22`):** Removed `MODE="0666"` (world-writable access on motherboard SMBus/I2C and USB buses), replaced with `MODE="0660", GROUP="plugdev"/"i2c", TAG+="uaccess"`.
  4. **Secure Downloads and Temporary Directories (`scripts/06`, `07`, `08`, `10`, `18`, `24`):** Migrated `http://archive.ubuntu.com` URLs to `https://mirrors.kernel.org/ubuntu` with `dpkg-deb --info` validation, removed `-SkipPublisherCheck` from PowerShell, and migrated temporary files to isolated `mktemp -d` (`chmod 700`) directories with cleanup via `trap EXIT`.
  5. **`.env` Protection and Docker Context (`scripts/00_comum.sh` & `.dockerignore`):** `00_comum.sh` now validates that `.env` is not a symbolic link (`! -L`), checks the owner UID, and automatically applies `chmod 600` before `source`. Created `.dockerignore` blocking `.env`, `rclone.conf`, and SSL keys from being sent to the Docker daemon.

---

## 🧪 3. Continuous Verification (`test_security_audit.py`)

To prevent future regressions, the [`tests/unit/test_security_audit.py`](../../tests/unit/test_security_audit.py) module was integrated into the main test suite (`./setup_popos.sh --test`), automatically auditing on every run:
1. Absence of hardcoded passwords, hashes, personal MACs, or forbidden variables across the entire repository;
2. Absence of unsafe `'''$VAR'''` interpolation or `os.path.expanduser('~')` in inline Python blocks;
3. Absence of `MODE="0666"` udev rules, passwordless Samba accounts (`smbpasswd -n`), and FUSE `--allow-other`;
4. Strict `127.0.0.1` binding on WinApps container ports, restricted wrapper in VPN `sudoers`, and exclusion of private keys in the backup script;
5. Anti-symlink validation for `.env`, existence of `.dockerignore`, and absence of plain HTTP APT downloads.
