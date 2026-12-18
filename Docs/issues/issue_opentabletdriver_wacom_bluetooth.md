🌐 **Language / Idioma:** **English** | [Português (PT-BR)](issue_opentabletdriver_wacom_bluetooth.pt-BR.md)

# ✅ [Technical Report]: Native Support for Wacom Intuos Pro S (PTH-460) on Pop!_OS 24.04 (COSMIC / Wayland)

---

## 📌 Environment Information
- **Operating System:** Pop!_OS 24.04 LTS (x86_64)
- **Desktop Environment:** COSMIC Desktop Environment (COSMIC Epoch 1.10.0+ / Wayland)
- **Compositor:** `cosmic-comp` (Smithay / libinput)
- **Linux Kernel:** `7.1.x-generic`
- **Device:** Wacom Intuos Pro Small (Model: PTH-460)
  - **VID:PID via USB:** `056a:0392`
  - **VID:PID via Bluetooth:** `056a:0393`
  - **Bluetooth MAC:** `00:11:22:33:44:55` (configurable via `MAC_WACOM_INTUOS` in `.env`)

---

## 🔍 History & Evolution

### 1. Initial Limitations of OpenTabletDriver (OTD)
* OTD had a bug in the `HidSharp` library on Linux where Bluetooth connections via `/dev/hidraw` failed with `DeviceIOException: No serial number`, limiting the driver to physical USB connections only.
* In addition, OTD created a modprobe block (`install wacom /usr/bin/true`) that prevented the Linux kernel from loading its official `wacom.ko` driver.

### 2. The Turning Point with COSMIC Epoch 1.10.0
* In the **COSMIC Epoch 1.10.0** release (PR [#2220 of `cosmic-settings`](https://github.com/pop-os/cosmic-settings/pull/2220)), System76 added the first version of the graphics tablet settings page (**Drawing Tablet**), allowing the active pen area to be mapped to specific display outputs (`map_to_output`) directly in `com.system76.CosmicComp`.

---

## 🛠️ Definitive Native Solution (Kernel wacom.ko + COSMIC Wayland)

The tablet now works **100% natively**, without background driver daemons, third-party emulators, or a .NET runtime.

### 1. Kernel Unblocking
* Removed the `wacom.ko` block by masking `/usr/lib/modprobe.d/99-opentabletdriver.conf` with `/etc/modprobe.d/99-opentabletdriver.conf -> /dev/null`.
* Loaded the official `wacom` module, which natively recognizes all 3 input nodes:
  * `Wacom Intuos Pro S Pen` (Pen with 8191 pressure levels, X/Y tilt, and buttons).
  * `Wacom Intuos Pro S Finger` (Native multi-touch touchpad up to 10 fingers and gestures).
  * `Wacom Intuos Pro S Pad` (Physical ExpressKeys buttons and Touch Ring).

### 2. Udev Permission Rules
Installed at `/etc/udev/rules.d/99-wacom-native.rules`:
```udev
SUBSYSTEM=="input", ATTRS{idVendor}=="056a", TAG+="uaccess", MODE="0664", GROUP="input"
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="056a", TAG+="uaccess", MODE="0664", GROUP="input"
KERNEL=="uinput", SUBSYSTEM=="misc", TAG+="uaccess", OPTIONS+="static_node=uinput", MODE="0660", GROUP="input"
```

### 3. Left-Handed Mode and Monitor Mapping Configuration
Saved at `~/.config/cosmic/com.system76.CosmicComp/v1/input_devices`:
```rust
{
    "Wacom Intuos Pro S Pen": (
        state: Enabled,
        map_to_output: Some("DP-1"),
    ),
    "Wacom Intuos Pro S Finger": (
        state: Enabled,
        map_to_output: Some("DP-1"),
        left_handed: Some(true),
        rotation_angle: Some(180),
    ),
}
```
* **Pen:** Aspect ratio mapped 1:1 to the `DP-1` ultrawide monitor with stable calibration and tracking.
* **Finger Touch:** Configured for `left_handed: true` and `rotation_angle: 180`, aligning touch gestures with the tablet rotated for left-handed use.

### 4. ExpressKeys & Touch Ring Mapping (Native UInput Daemon)
Because Wayland's `zwp_tablet_pad_v2` protocol does not yet forward arbitrary ExpressKeys shortcuts in COSMIC, a lightweight Python daemon (`wacom-expresskeys-daemon.py`) runs under user systemd (`wacom-expresskeys.service`), listening to `/dev/input/event*` (`Wacom Intuos Pro S Pad`) and injecting keys via `/dev/uinput`:

#### 🎮 Physical Buttons (ExpressKeys - Left-Handed 180° Mode)
| Button / ID | Mapped Action | Injected Shortcut | Purpose |
| :--- | :--- | :--- | :--- |
| **Button 1** (`BTN_0`) | **Undo** | <kbd>Ctrl</kbd> + <kbd>Z</kbd> | Revert last change |
| **Button 2** (`BTN_1`) | **Redo** | <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>Z</kbd> | Reapply change |
| **Button 3** (`BTN_2`) | **Pan / Hand Tool** | <kbd>Space</kbd> | Drag canvas / pan across screen |
| **Button 4** (`BTN_3`) | **Save** | <kbd>Ctrl</kbd> + <kbd>S</kbd> | Save document or project |
| **Button 5** (`BTN_4`) | **Copy** | <kbd>Ctrl</kbd> + <kbd>C</kbd> | Copy selection to clipboard |
| **Button 6** (`BTN_5`) | **Paste** | <kbd>Ctrl</kbd> + <kbd>V</kbd> | Paste from clipboard |

#### 🔄 Touch Ring
| Control / Axis | Mapped Action | Injected Shortcut | Purpose |
| :--- | :--- | :--- | :--- |
| **Clockwise Rotation** | **Zoom In** | <kbd>Ctrl</kbd> + <kbd>+</kbd> | Zoom in |
| **Counter-Clockwise Rotation** | **Zoom Out** | <kbd>Ctrl</kbd> + <kbd>-</kbd> | Zoom out |
| **Center Button** (`BTN_6`) | *(Free / Reset)* | - | Auxiliary use |

#### 🖊️ Pen Buttons (Wacom Pro Pen 2)
| Button | Native Action |
| :--- | :--- |
| **Pen Tip** (`BTN_TOUCH`) | Left Click |
| **Lower Button** (`BTN_STYLUS`) | Right Click / Context menu |
| **Upper Button** (`BTN_STYLUS2`) | Middle Click / Pan |

---

## 📦 Repository Automation
* Implemented in the official script: [12_wacom_tablet.sh](../../scripts/12_wacom_tablet.sh).
* Shortcut daemon: [wacom-expresskeys-daemon.py](../../scripts/daemons/wacom-expresskeys-daemon.py).
* User systemd service: [wacom-expresskeys.service](../../config/systemd/user/wacom-expresskeys.service).
* Idempotent execution compatible with the central `setup_popos.sh` wizard.
