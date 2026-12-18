🌐 **Language / Idioma:** **English** | [Português (PT-BR)](tema_escuro_botoes_vlc.pt-BR.md)

# Technical Diagnosis & Resolution: Invisible Buttons in VLC Footer Under Dark Theme (Pop!_OS 24.04 / COSMIC)

---

## 1. Problem Description
On **Pop!_OS 24.04 LTS** with **COSMIC Desktop (Wayland)** in dark mode (`CosmicDark`), when opening **VLC Media Player** (`/usr/bin/vlc`, based on the Qt5 toolkit with `qt5ct` backend), the window adopts dark background tones (`#2b2e34` / `#40434a`).

However, the media control buttons on the bottom bar (Play, Pause, Stop, Next, Previous, Fullscreen, Volume, etc.) became nearly invisible against the window background.

---

## 2. Reverse Engineering Diagnosis

When inspecting VLC's graphical interface plugin (`/usr/lib/x86_64-linux-gnu/vlc/plugins/gui/libqt_plugin.so`), two fundamental factors were identified:

1. **SVGs with Static (Hardcoded) Colors:**
   - The toolbar button icons (`:/toolbar/play.svg`, `pause.svg`, `stop.svg`, `previous.svg`, `next.svg`, `fullscreen.svg`, `volume-high.svg`, etc.) are compiled directly into the Qt binary resources (RCC) with fixed attributes:
     ```xml
     style="display:inline;fill:#747474;fill-opacity:1;fill-rule:evenodd;stroke:none;"
     ```
   - The color `#747474` (a low-luminance medium gray) lacks sufficient contrast against the dark surface palette of the `CosmicDark` theme.

2. **Transparent Behavior of `QToolButton`:**
   - In the default `qt5ct-style` and `Fusion` styles, VLC toolbar `QToolButton` widgets are rendered with a completely transparent background (`autoRaise = true`).
   - Without a bounding box or contrast on the button container, the `#747474` glyphs appear to float "faded out" in the window footer.

---

## 3. Adopted Solution: Universal QSS Injection via `qt5ct`

Instead of applying risky patches to APT-compiled binaries (which would be overwritten on every `vlc-plugin-qt` package update), the most robust and native architectural solution is to use the **Qt Style Sheets (QSS)** support of the `qt5ct` bridge:

### QSS File: `~/.config/qt5ct/qss/vlc-dark-fix.qss`
```css
/* ==========================================================================
   VLC Media Player - Dark Mode Controls & Contrast Fix
   Applies crisp contrast to all buttons (native and custom) and timeline.
   ========================================================================== */

/* 1. Media Controller Buttons (Play, Pause, Stop, Prev, Next, etc.) */
QToolButton {
    background-color: #585c66;
    color: #ffffff;
    border: 1px solid #7a7f8c;
    border-radius: 5px;
    margin: 2px 1px;
    padding: 3px;
    min-width: 22px;
    min-height: 22px;
}

QToolButton:hover {
    background-color: #6f7482;
    border: 1px solid #7b68ee;
}

QToolButton:pressed {
    background-color: #3b3e45;
    border: 1px solid #7b68ee;
}

/* 2. Progress Bar / Timeline and Volume Slider */
QSlider::groove:horizontal {
    height: 6px;
    background: #484c55;
    border: 1px solid #5b5f6a;
    border-radius: 3px;
}

QSlider::sub-page:horizontal {
    background: #6c5ce7;
    border-radius: 3px;
}

QSlider::handle:horizontal {
    background: #ffffff;
    border: 1px solid #2b2e34;
    width: 14px;
    margin-top: -4px;
    margin-bottom: -4px;
    border-radius: 7px;
}

QSlider::handle:horizontal:hover {
    background: #ffffff;
    border: 2px solid #6c5ce7;
}

/* 3. Time Markers and Labels */
QLabel {
    color: #f0f0f0;
}
```

### Why is this solution universal for ALL buttons?
In VLC, any button inserted into the main control bar, advanced bar, or fullscreen controllers (such as frame-by-frame, record, A-B loop, equalizer, etc.) inherits directly from the **`QToolButton`** class. Therefore, by styling `QToolButton`, **100% of added or repositioned buttons receive the same contrasting background, borders, and hover/pressed effects**.

---

## 4. Profile Persistence and Custom Button Layout

### Where does VLC save button customization?
Interface settings, window sizes, and the exact order of buttons in the toolbars are stored in:
* `~/.config/vlc/vlc-qt-interface.conf`
  - Keys: `MainWindow/MainToolbar1`, `MainWindow/MainToolbar2`, `MainWindow/AdvToolbar`, `MainWindow/InputToolbar`, `MainWindow/FSCToolbar`.
* `~/.config/vlc/vlcrc` (general VLC options).

### How to save your profile to Google Drive:
After customizing buttons in VLC (*Tools > Customize Interface*), run the command to persist to Google Drive:
```bash
mkdir -p ~/GoogleDrive_Pessoal/Organização/Backup_COSMIC/vlc
cp -a ~/.config/vlc/* ~/GoogleDrive_Pessoal/Organização/Backup_COSMIC/vlc/
```

### How the script restores after a format:
The `scripts/14_cosmic_theme_restore.sh` module automatically syncs files from `Backup_COSMIC/vlc/` to `~/.config/vlc/`:
1. Restores the complete layout of your buttons.
2. Injects the `QtStyle=qt5ct-style` directive.
3. Ensures immediate application of the high-contrast dark theme.

Additionally, the weekly backup utility `/usr/local/bin/backup-workstation` (configured in `scripts/25_limpeza_otimizacao.sh`) automatically includes the `.config/vlc` folder in periodic compressed archives.

---

## 5. Resolution: Crash When Opening "Customize Interface..." and Fullscreen Stability

### Why does VLC crash when clicking "Customize Interface"?
VLC's button customization dialog (`ToolbarEditDialog` in `modules/gui/qt/dialogs/toolbar.cpp`) uses a complex drag-and-drop mechanism (`PreviewWidget`, `DroppingController`, and `WidgetListing`) inherited from early Qt4/Qt5.

Under the **native Wayland** protocol (`QT_QPA_PLATFORM=wayland`), the Qt Wayland plugin (`libqwayland-generic-gpu.so`) handles internal widget drag-and-drop strictly regarding surface windows and global coordinates. When VLC tries to instantiate the draggable preview controllers, an event violation occurs in the Wayland compositor, causing the process to abort immediately (`SIGSEGV` / abrupt termination).

### How we resolved it on the system:
The setup creates a launcher at `~/.local/share/applications/vlc.desktop` and a wrapper at `~/.local/bin/vlc` with `QT_QPA_PLATFORM=xcb`. Thus, VLC always runs via **XWayland**:
1. The interface editor opens cleanly without any crashes.
2. Video decoding operates stably without Wayland subsurface bugs.

### Fix for Overlapping Windows and Mid-Screen Panel in Fullscreen:
In the XWayland environment on Ultrawide / high-resolution monitors with the COSMIC compositor, two issues occurred in Fullscreen mode:
1. **System windows overlapping the video:** VLC did not activate the X11 exclusive video focus property. Fixed by enabling `video-on-top=1` in `~/.config/vlc/vlcrc`.
2. **Control panel floating in the middle of the monitor:** The default Fullscreen geometry (`[FullScreen] wide=false`) calculates the controller as a narrow floating window based on an arbitrary point `pos=@Point(1730 1375)`. Adjusted to `wide=true` in `~/.config/vlc/vlc-qt-interface.conf`, forcing the controller to anchor as a continuous bottom bar at the footer of the fullscreen display.
3. **Opacity Loop in Terminal:** Disabled smooth opacity transitions with `qt-fs-opacity=1.000000`, eliminating repetitive `This plugin does not support setting window opacity` messages.

---

## 6. Validation and Testing

To validate the application:
```bash
# Run module 14 restoration:
sudo ./setup_popos.sh 14 --force

# Open VLC with styled buttons:
vlc
```

---

## 7. Pending Issue Record: Critical Wayland/EGL Conflict (`wl_shm_pool`)

### Fatal Error Log:
```text
[000078cc38001fc0] egl_wl gl error: cannot create EGL window surface
[000078cc38001fc0] egl_wl gl error: cannot create EGL window surface
error marshalling arguments for (null) (signature wl_shm_pool): null value passed for arg 0
Error marshalling request: Argumento inválido
The Wayland connection experienced a fatal error: Argumento inválido
```

### Technical Analysis of the Problem:
1. **EGL Module Initialization Conflict (`egl_wl`):**
   - Even with the Qt GUI running via `xcb` (XWayland), VLC's video backend (`vout`) attempts to load internal Wayland surface plugins (`libegl_wl_plugin.so`).
   - Under the proprietary NVIDIA driver on the COSMIC compositor, the `eglCreateWindowSurface` call repeatedly fails (`cannot create EGL window surface`).
2. **Fatal Wayland Protocol Crash:**
   - Upon failing to create the EGL surface, VLC attempts a fallback to shared memory (`wl_shm`). However, the pool pointer is passed as null (`null value passed for arg 0`), triggering an unrecoverable fatal error in the Wayland IPC protocol that terminates the process immediately (`Invalid argument`).

### Mapped Strategies for Future Follow-Up:
1. **Forced Disabling of Wayland Video Plugins in VLC:**
   - Run VLC explicitly disabling Wayland display plugins at runtime via `--no-wayland` or masking `libegl_wl_plugin.so` and `libwl_shell_plugin.so`.
2. **Evaluation of the Flatpak Version (`org.videolan.VLC`):**
   - The Flatpak version uses isolated GNOME/KDE runtimes with newer patches for Wayland/XWayland and NVIDIA drivers, bypassing incompatibilities in the legacy APT VLC 3.0.x build.
3. **Modern Alternative with Native Dark Theme (MPV + Celluloid / Clapper):**
   - Evaluate modern players based on GTK4/Libadwaita or Qt6 (such as Celluloid or Haruna) that have first-class native Wayland and dark theme support without workarounds.
