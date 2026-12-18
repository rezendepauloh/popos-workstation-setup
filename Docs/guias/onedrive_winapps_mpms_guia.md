🌐 **Language / Idioma:** **English** | [Português (PT-BR)](onedrive_winapps_mpms_guia.pt-BR.md)

# 📘 Practical Guide: WinApps (Microsoft 365) & OneDrive MPMS (Files On-Demand) Integration on Pop!_OS

This document describes how the **WinApps** architecture works via Docker (`dockurr/windows`), how to provision Windows 11 without manually downloading an ISO, and how to integrate **Corporate OneDrive MPMS** into Nautilus with the **Files On-Demand** feature.

---

## 🏗️ 1. How the Architecture Works

```
+-------------------------------------------------------------------------+
|                         Pop!_OS 24.04 (COSMIC Desktop)                  |
|                                                                         |
|  [COSMIC Launcher] ---> Clicks "Microsoft Word" / "Excel"               |
|         |                                                               |
|         v                                                               |
|   FreeRDP (RDP Seamless)                                                |
|         ^                                                               |
|         | Port 3389 / RDP                                               |
|         v                                                               |
|  +-------------------------------------------------------------------+  |
|  | Docker Container (dockurr/windows) - Windows 11 (KVM accelerated) |  |
|  | - Microsoft Office 365 installed                                  |  |
|  | - Corporate OneDrive (MPMS) with "Files On-Demand"                |  |
|  | - Local Samba share (\shared and mapped drive)                    |  |
|  +-------------------------------------------------------------------+  |
|                                                                         |
|  [Nautilus] <========== Samba / CIFS ===========> OneDrive MPMS Folder  |
|   (Accesses MPMS files on demand)                                       |
+-------------------------------------------------------------------------+
```

1. **dockurr/windows** runs a Windows 11 VM with native hardware acceleration (`/dev/kvm`).
2. It automatically downloads the official Microsoft ISO in the background, performs an unattended installation, applies TPM bypass, and prepares RDP.
3. **WinApps** connects via FreeRDP directly to Windows and renders Word/Excel windows as if they were native Linux programs.
4. **Corporate OneDrive** runs with all Azure AD / Intune policies satisfied (since it detects a legitimate Windows installation).

---

## 🚀 2. Initial Step-by-Step: Starting Windows

The [`scripts/26_winapps_office.sh`](../../scripts/26_winapps_office.sh) module installs all dependencies and creates the `winapps-vm` utility.

### 2.1. Start the Windows container
In the terminal, run:
```bash
winapps-vm start
```

### 2.2. Monitor the automatic installation
Open your browser on Pop!_OS and access the container's web VNC interface:
```text
http://127.0.0.1:8006
```
> [!NOTE]
> On the first run, the container will download the official Microsoft image and complete the installation autonomously. This takes about 10 to 15 minutes depending on your connection.

When Windows boots to the default desktop, the username and password will be the ones defined in your `.env` (or the default `winapps` / `winapps`).

---

## 📦 3. Install Microsoft Office 365 and OneDrive

1. Through the web interface browser (`http://127.0.0.1:8006`) or by connecting via RDP:
   - Open Microsoft Edge in Windows.
   - Go to [portal.office.com](https://portal.office.com) and sign in with your institutional `@mpms.mp.br` account.
   - Click **"Install apps"** -> **"Microsoft 365 apps"** and run the installer.
2. **Sign in to MPMS OneDrive:**
   - Open the OneDrive app in Windows.
   - Connect your MPMS account.
   - In OneDrive settings -> **Sync and backup** tab -> **Advanced settings**:
     - Ensure that **"Files On-Demand"** is **ENABLED**.
     - *(This ensures files only take up space when you open them).*

---

## ⚡ 4. Export Shortcuts to the COSMIC Menu (WinApps)

Inside the Windows VM, WinApps needs to enable RemoteApps support and prepare RDP:

### Direct Method (Recommended via Shared Folder):
Since we automatically map `~/Compartilhado_VM` to the Windows Desktop (`Shared` shortcut on Desktop or `D:` / `C:\shared` drive):
1. In Windows, open PowerShell or Command Prompt (CMD) as Administrator and run:
   ```cmd
   \\host.lan\Data\install.bat
   ```
   *(or simply open the **Shared** shortcut on the Windows Desktop and right-click **`install.bat`** -> **"Run as Administrator"**)*.

### Alternative Method via Official One-liner:
If you prefer running directly in PowerShell as Administrator:
```powershell
& ([scriptblock]::Create((irm "https://raw.githubusercontent.com/winapps-org/winapps/main/oem/install.bat")))
```
or simply:
```powershell
cd C:\shared; .\install.bat
```
2. On Pop!_OS, run the application detector:
   ```bash
   winapps-vm setup-apps
   ```
   *(Or run `cd ~/.local/share/winapps && ./setup.sh --user`)*.
3. WinApps will scan Windows, find Word, Excel, PowerPoint, and OneDrive, and automatically create `.desktop` shortcuts in `~/.local/share/applications/`.
4. These icons will immediately appear in the **"Office & Remote Work"** category of your COSMIC App Library!

---

## 🔑 4.1. Transparent Auto-Login (No Password or Lock Screen)

So that WinApps applications (Word, Excel, etc.) and RDP sessions open instantly without asking for a password or showing the Windows lock screen:

1. The provisioning script automatically generates the `\\host.lan\Data\setup_autologon.bat` script.
2. To apply or revalidate at any time from Pop!_OS:
   ```bash
   winapps-vm fix-autologon
   ```
3. The command configures the following in the Windows Registry:
   - `AutoAdminLogon = 0` and removal of `ForceAutoLogon` (prevents a concurrent automatic Console session that blocks RemoteApp with the "Another user is signed in" warning / black screen)
   - `UserAuthentication = 1` (NLA enabled for transparent authentication before session opening)
   - `NoLockScreen = 1` (disables the lock screen with clock)
   - `fPromptForPassword = 0` (prevents repetitive password prompts in RDP)
   - `powercfg -x -monitor-timeout-ac 0` (prevents sleep or display turn-off)

---

## 📂 5. Integrate the MPMS OneDrive Folder into Nautilus (Linux)

Corporate OneDrive files can be accessed directly on Linux without needing to open the Windows desktop or window:

### 5.1. One-Click Access via Menu or Terminal
- **Via COSMIC Application Menu:** Click the **"Microsoft OneDrive (MPMS)"** launcher. It opens the corporate folder directly in Nautilus via GVFS SMB (`smb://172.20.0.2/onedrive-mpms`).
- **Via Terminal or Nautilus Shortcut:** Access the friendly folder:
  ```bash
  cd ~/OneDrive_MPMS
  # or via helper:
  winapps-vm onedrive
  ```
  The `winapps-smb-sync.service` user service dynamically keeps the `~/OneDrive_MPMS` symlink pointing to the GVFS mount point whenever the VM is active.

### 5.2. How the SMB Share Works
1. The `dockurr/windows` container exposes Windows on the internal Docker network (`172.20.0.2`).
2. The `winapps-smb-sync.sh` daemon unblocks SMB ports (139/445) in the container's firewall and performs `gio mount` for the user.
3. If you need to remount manually:
   ```bash
   winapps-vm fix-smb
   ```

> [!TIP]
> When double-clicking a `.docx` file in Nautilus through the share, the system will open the official Microsoft Word from WinApps directly on your screen!

> [!IMPORTANT]
> **Note on "Files On-Demand" via SMB:**
> If a file is only a cloud pointer in Windows (blue cloud icon, `OrsA` / *Cloud Placeholder* attributes), the SMB protocol cannot trigger the on-demand download in real time for Linux, returning `Input/output error` or `Invalid argument` (NT code `0xc000cf01 - STATUS_CLOUD_FILE_PROVIDER_NOT_RUNNING`).
>
> **How to resolve for files/folders you use daily:**
> 1. Access Windows (via browser at `http://127.0.0.1:8006` or via `winapps windows`).
> 2. In Windows File Explorer, go to your OneDrive folder (`OneDrive - Ministério Público...`).
> 3. Right-click the desired folders or files (e.g., `Documents`, `Aulas`, etc.).
> 4. Click **"Always keep on this device"**.
> 5. As soon as the icon changes to the green circle with a checkmark (file downloaded locally in Windows), Linux will be able to read and open it with Document Viewer or any native app instantly without any errors.

---

## ☁️ 5. Direct OneDrive Access on Linux & Tray Indicator

To avoid having to open the VM or Windows windows just to access files or check synchronization, the workstation features three layers of native integration:

1. **Desktop Launcher with Official Cloud Icon (`onedrive-x86.desktop`):**
   - In the application menu (COSMIC App Library) and pinned to the favorites Dock (`~/.config/cosmic/com.system76.CosmicAppList/v1/favorites`).
   - Displays the official Microsoft Fluent Cloud SVG vector icon (`Icon=onedrive`).
   - Clicking it instantly opens the `~/OneDrive_MPMS` folder in Nautilus.
2. **Native Top Panel Indicator (Tray / StatusArea):**
   - The [`scripts/daemons/onedrive-indicator.py`](../../scripts/daemons/onedrive-indicator.py) daemon operates via the native Wayland **StatusNotifierItem** (`AyatanaAppIndicator3`) protocol, residing in the top-right corner of the COSMIC panel (`com.system76.CosmicAppletStatusArea`).
   - Managed by the `onedrive-indicator.service` user systemd service (`systemctl --user`).
   - Displays real-time status (`● OneDrive MPMS: Connected` / `○ Disconnected` / `⏳ Syncing...`).
   - Menu with 1-click quick actions:
     - 📂 **Open Local Folder (`~/OneDrive_MPMS`)** in Nautilus
     - ☁️ **Sync OneDrive Files:** silently triggers `OneDrive.exe /background` inside the Windows VM via FreeRDP RemoteApp (`util/winapps/sync_onedrive.vbs` + `sync_onedrive.ps1`), tracks progress in real time without opening a VM window, notifies upon completion, and refreshes the SMB share.
     - 🔄 **Remount SMB Share**
     - 🌐 **Open OneDrive on Web (Corporate M365):** uses the official multi-tenant SSO URL `https://www.office.com/launch/onedrive?auth=2`, avoiding SharePoint Azure AD tenant errors.
     - 🖥️ **Open Windows 11 in Remmina:** connects directly via the saved `winapps_windows11.remmina` profile (Console VNC or RDP), with the same convenience as the corporate RDP profile configured in `.env`.
     - 🖥️ **Open VM Web Console (`:8006`):** quick browser access to the container panel.
     - ⚙️ **Restart Windows Container**
3. **Native Saved Profiles in Remmina (`~/.local/share/remmina`):**
   - Automatically saved under the **`WinApps`** group:
     - `Windows 11 (WinApps VM)`: direct VNC console connection (`172.20.0.2:5900`), immune to RDP session limit disconnections or logon collisions.
     - `Windows 11 (WinApps VM - RDP)`: RDP remote desktop connection (`127.0.0.1:3389`) with password and clipboard sharing.
4. **Pinned Bookmark in Nautilus (GTK Bookmarks):**
   - `OneDrive-MPMS` bookmark in the left sidebar of the file manager.

---

## 🛠️ 6. Useful Helper Commands (`winapps-vm`)

| Command | Description |
| :--- | :--- |
| `winapps-vm start` | Starts the Windows container in the background with KVM support. |
| `winapps-vm stop` | Safely shuts down the Windows container. |
| `winapps-vm status` | Shows whether the VM is running, ports, and resource usage. |
| `winapps-vm web` | Opens the VM viewing interface in the browser (`http://127.0.0.1:8006`). |
| `winapps-vm logs` | Displays the Windows container logs in real time. |
| `winapps-vm setup-apps` | Runs WinApps detection and updates shortcuts in COSMIC. |
| `winapps-vm fix-smb` | Immediately readjusts iptables rules in the container and remounts in Nautilus. |
| `winapps-vm fix-autologon` | Applies passwordless AutoLogon and disables the VM lock screen via RemoteApp. |
| `winapps-vm onedrive` | Opens the corporate OneDrive (MPMS) folder directly in Nautilus. |
| `winapps-vm sync-onedrive` | Triggers and waits for silent OneDrive synchronization inside the Windows VM without opening a window. |

> [!NOTE]
> **Automatic Startup with the System:**
> The `winapps-windows` container is configured with `restart: unless-stopped` and starts automatically on Docker startup / system boot. The `winapps-smb-sync.service` user service (`systemctl --user`) is triggered on login to unblock QEMU firewall rules (SMB ports 139/445) and ensure the mount in Nautilus is ready for use.

---

## ⚠️ 7. Mapped & Resolved Issues

### ✅ Resolved Issue: "Another user is signed in" Warning and Black Window in WinApps (RemoteApp)
* **Symptom:** When opening Word, Excel, or PowerPoint via the `(WinApp)` shortcut, RDP displayed the *"Another user is signed in"* (`LOGON_MSG_BUMP_OPTIONS`) warning; upon choosing **"Yes"**, the window stayed black without rendering the application.
* **Identified Root Cause:**
  1. The `AutoAdminLogon = 1` and `ForceAutoLogon = 1` keys in `HKLM\...\Winlogon` caused Windows to automatically log in the `winapps` user on the Console session (`Session 1`) at boot.
  2. With `fSingleSessionPerUser = 1` and `UserAuthentication = 0` (NLA disabled), the RemoteApp connection via `xfreerdp3` opened a new session (`Session 2`) with `LogonUI.exe` asking to disconnect the Console. Upon confirmation, `ForceAutoLogon = 1` immediately triggered a new automatic logon on the Console (`Session 3`), locking `Session 2` on a black screen (`LogonUI.exe` active, without starting `WINWORD.EXE`).
  3. Additionally, on Docker Engine 29+, `winapps-smb-sync.sh` used `--format '{{.Status}}'` in `docker events` (an invalid field in `*events.Message`), causing `winapps-smb-sync.service` to restart in a loop.
* **Applied Solution:**
  - Enforced `AutoAdminLogon = 0`, removal of `ForceAutoLogon`, and `UserAuthentication = 1` (NLA) in [`scripts/26_winapps_office.sh`](../../scripts/26_winapps_office.sh) and [`util/winapps/setup_autologon.bat`](../../util/winapps/setup_autologon.bat), applied to the VM via `winapps-vm fix-autologon`.
  - Fixed `docker events --format '{{.Action}}'` in `winapps-smb-sync.sh` to keep OneDrive SMB synchronization active without restart loops.
* **Status:** Resolved and validated after restarting the `winapps-windows` container (Word, Excel, and PowerPoint rendering natively via `xfreerdp3` RAIL without prompts).
