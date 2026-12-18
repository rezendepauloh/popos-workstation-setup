🌐 **Language / Idioma:** **English** | [Português (PT-BR)](gravacao_de_tela_cosmic_kooha.pt-BR.md)

# Screen Recording on Pop!_OS COSMIC Desktop (Kooha)

This document details the operation, configuration, and shortcuts of the screen recording tool integrated into our Pop!_OS 24.04 workstation (COSMIC Desktop / Wayland).

---

## 1. Context: Screen Recording on COSMIC Desktop

On COSMIC Desktop under Wayland, the native capture utility (`cosmic-screenshot`) is exclusively designed for static screenshots (print screen). For continuous screen and video recording with high quality and support for modern Wayland protocols (XDG Desktop Portal / PipeWire), we use **Kooha** (`io.github.seadve.Kooha`).

### Advantages of Kooha:
- **Native .MP4 Format (H.264):** Generates recordings directly in `.mp4` format with universal compatibility (as well as WebM, MKV, and GIF).
- **XDG Desktop Portal Integration:** Allows recording the entire screen, a specific window, or drawing a freeform rectangular area on the monitor.
- **Internal Audio and Microphone:** Lets you easily toggle capture of operating system sound (Desktop Audio) and the microphone.
- **Lightweight:** Clean, fast GTK4/Libadwaita interface without needing to launch heavy software like OBS Studio.

---

## 2. Recommended Keyboard Shortcuts

| Action | Shortcut | Tool |
| :--- | :--- | :--- |
| **Static Screenshot (Print)** | <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>S</kbd> or <kbd>Print Screen</kbd> | `cosmic-screenshot` |
| **Start Screen Recorder (Video)** | <kbd>Ctrl</kbd> + <kbd>Print Screen</kbd> | `Kooha` |
| **Quick Access via Mouse / Pie Menu** | <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>F10</kbd> ➔ *Utilities* | `Kando` |

---

## 3. How to Bind the Shortcut in COSMIC Desktop

To set the **<kbd>Ctrl</kbd> + <kbd>Print Screen</kbd>** combination (or any other key of your choice):

1. Open **System Settings (COSMIC Settings)**:
   - Press <kbd>Super</kbd> and type `Settings` (or run `cosmic-settings`).
2. Navigate to **Input** ➔ **Keyboard** ➔ **Custom Shortcuts**.
3. Click **Add Shortcut**:
   - **Name:** `Gravar Tela (Kooha)`
   - **Command:** `flatpak run io.github.seadve.Kooha`
   - **Combination:** Press <kbd>Ctrl</kbd> + <kbd>Print Screen</kbd>.
4. Save the configuration. The shortcut will respond instantly from any screen or application.

---

## 4. Default Kooha Configuration (.MP4 and Audio)

The automation scripts (`06_softwares_workflow.sh` and `19_flatpak_permissions.sh`) already pre-configure:
1. **MP4 Format by Default:** The `profile-id` profile is kept as `'mp4'` via GSettings.
2. **Secondary Disk Permissions:** Kooha has read and write permission on `/mnt/storage_700` and `/mnt/storage_930`, allowing long recordings to be saved directly to secondary HDDs/SSDs.

### How to Record Step by Step:
1. Press <kbd>Ctrl</kbd> + <kbd>Print Screen</kbd> or open Kooha via Kando / Launcher.
2. In the Kooha window:
   - Choose the capture mode: **Full Screen (Monitor)** or **Area Selection (Selection)**.
   - Toggle the **Speaker** (System sound) and **Microphone** buttons on or off.
   - Verify that the selected extension in the gear/menu is **MP4**.
3. Click the red **Record** button.
4. To finish, click the recording indicator in the top bar or reopen Kooha and click **Stop**. The video will be automatically saved to `~/Vídeos` (or the chosen location).
