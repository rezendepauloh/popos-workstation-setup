🌐 **Language / Idioma:** **English** | [Português (PT-BR)](otimizacao_debloat_winapps_vm.pt-BR.md)

# 🪟 Windows 11 VM Optimization and Debloat Guide (WinApps)

This document describes how to reduce RAM, CPU, and disk I/O consumption of the Windows 11 virtual machine used by **WinApps** (`dockurr/windows` via Docker/KVM), removing intrusive telemetry, unnecessary services, and Microsoft UWP bloatware without harming the integrated experience of **Microsoft 365 (Office)**, **OneDrive**, and **RemoteApp/RDP**.

---

## 🎯 1. The Problem: Windows 11 Overhead
By default, a clean Windows 11 installation runs in the background:
- **Continuous Telemetry and Diagnostics** (`DiagTrack`, `dmwappushservice`, `WerSvc`, `CEIP`).
- **SuperFetch / SysMain**: Aggressive memory caching in RAM that generates continuous unnecessary reads/writes on the virtual disk stored on the Linux host SSD.
- **Windows Search Indexer (`WSearch`)**: Constant indexing that consumes CPU cycles in the VM.
- **UWP Bloatware and Xbox Services**: Dozens of background packages and daemons (Xbox Gaming Overlay, Bing News, Weather, Clipchamp, TikTok, etc.).
- **Web Searches (Bing) and Suggestions**: Constant cloud connections in the Start Menu.

In a VM dedicated exclusively to WinApps, these features are dispensable and only degrade host performance.

---

## 🛡️ 2. Script Safety Principles (What is Preserved)
The optimization script was surgically designed **NOT TO BREAK** the WinApps ecosystem:
- ✅ **Microsoft 365 (Word, Excel, PowerPoint, Outlook)**: Fully functional.
- ✅ **Corporate & Personal OneDrive**: Sync, mounting, and integration untouched.
- ✅ **Microsoft Edge WebView2 Runtime**: Preserved (mandatory for modern authentication and signing in to Microsoft accounts).
- ✅ **RDP and RemoteApp Services**: Registry and RDP connectivity preserved for seamless display on Pop!_OS.

---

## 📁 3. Script Location in the Repository
The utilities are stored in:
```text
util/winapps/
├── otimizar_winapps_vm.cmd   # Batch launcher with automatic Administrator elevation
└── otimizar_winapps_vm.ps1   # PowerShell debloat and optimization script
```

During provisioning or daily use, these files can be copied to the VM shared folder (`~/Compartilhado_VM/`).

---

## 🚀 4. How to Run on the Windows Virtual Machine

### Step 1: Ensure the files are in the shared folder
If the scripts are not yet in `~/Compartilhado_VM/`, run in the Pop!_OS terminal:
```bash
cp util/winapps/otimizar_winapps_vm.* ~/Compartilhado_VM/
```

### Step 2: Access the Windows VM
Open the VM's web GUI:
```bash
winapps-vm web
# Or open in your browser: http://127.0.0.1:8006
```
*(You can also access via FreeRDP/Remmina if you prefer).*

### Step 3: Run the Optimization
1. In Windows, open **File Explorer**.
2. Navigate to the shared folder drive (`shared` or the network shortcut).
3. **Double-click** the file:
   ```text
   otimizar_winapps_vm.cmd
   ```
4. If User Account Control (UAC) prompts for permission, click **Yes**.
5. The script will open the terminal, apply all rules in 4 quick steps, and display the summary in green.
6. Press any key to close the window upon completion.

### Step 4: Restart the VM
For all service and scheduled task disablements to take full effect, restart the VM:
- From the Windows Start Menu: **Restart**, or
- In the Pop!_OS terminal:
  ```bash
  winapps-vm restart
  ```

---

## 📊 5. Expected Results
- **Idle RAM Usage**: Reduction of ~1.5 GB to 2 GB down to values below 1.8 GB - 2.2 GB.
- **Idle CPU Usage**: Stabilization between 0% and 2%, eliminating spikes caused by `DiagTrack` and `WSearch`.
- **Linux Host Disk I/O**: Drastic reduction in reads and writes to the `data.img` file of the dockurr/windows container.
- **WinApps Responsiveness**: Word, Excel, and OneDrive windows opening faster on Pop!_OS (Wayland).
