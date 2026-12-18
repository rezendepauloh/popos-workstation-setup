🌐 **Language / Idioma:** **English** | [Português (PT-BR)](issue_alt_codes_numpad_wayland.pt-BR.md)

# 🔢 Definitive Solution: Alt Codes (Windows Numpad Codes) under Wayland (COSMIC Desktop)

## 📌 1. Overview and Context
In the Windows ecosystem, typing muscle memory relies heavily on **Alt Codes** with the physical numeric keypad (Numpad): holding down the <kbd>Alt</kbd> (Left) key while typing a numeric sequence on the numpad and releasing <kbd>Alt</kbd> so the symbol appears on screen.

On Linux/Wayland (especially on the COSMIC Desktop compositor in Pop!_OS 24.04), this mechanism does not exist natively:
1. Linux traditionally uses the <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>U</kbd> shortcut followed by the hexadecimal code and <kbd>Enter</kbd>, which is slow and does not reproduce the physical experience.
2. In applications such as Chromium, VS Code, Google Antigravity IDE, OnlyOffice, and browsers under pure Wayland, pure XCompose or xkb interceptions do not handle modifier release events (*Alt keyup*).

---

## 🛠️ 2. Solution Architecture: `alt-numpad-daemon.py`

The implemented solution adopts the lowest-level and most reliable model on Linux: **Kernel Event Device (`evdev`) + Virtual Device (`uinput`)**.

### Execution Flow:
```text
[ Physical Keyboard (CX 2.4G / Redragon Horus Pro) ]
                     │
                     ▼ (evdev grab)
          [ alt-numpad-daemon.py ]
                     │
       ┌─────────────┴─────────────┐
       ▼                           ▼
[ Alt pressed? ]             [ Regular Key? ]
       │                           │
  Yes  │                           │
       ├─► Type Numpad (KP0..9)    └─► Immediate 1:1 passthrough
       │   - Suppresses digit on       to virtual UInput
       │     screen
       │   - Accumulates in buffer
       │
       └─► Release Alt (KEY_UP)
           - Decodes the code (CP850 / CP1252 / Unicode)
           - Emits atomically via UInput (Ctrl+Shift+U + hex + Enter)
                     │
                     ▼
[ Any Application: Google Antigravity, VS Code, Terminal, Browsers ]
```

### Technical Characteristics:
1. **Transparent System Shortcut Pass-through:**
   - If the user presses <kbd>Alt</kbd> followed by any non-numpad key (such as <kbd>Tab</kbd>, <kbd>F4</kbd>, <kbd>Enter</kbd>, or letters), the daemon immediately detects that it is a system/application shortcut, cancels numpad capture, and forwards <kbd>Alt</kbd> and the other keys with no perceived delay.
2. **Broad Code Compatibility (OEM and ANSI):**
   - **With leading zero (Windows ANSI / CP1252):**
     - <kbd>Alt</kbd> + `0167` ➔ **`§`** (Section sign)
     - <kbd>Alt</kbd> + `0176` ➔ **`°`** (Degree symbol)
     - <kbd>Alt</kbd> + `0186` ➔ **`º`** (Masculine ordinal)
     - <kbd>Alt</kbd> + `0170` ➔ **`ª`** (Feminine ordinal)
     - <kbd>Alt</kbd> + `0153` ➔ **`™`** (Trademark)
     - <kbd>Alt</kbd> + `0169` ➔ **`©`** (Copyright)
     - <kbd>Alt</kbd> + `0174` ➔ **`®`** (Registered trademark)
     - <kbd>Alt</kbd> + `0151` ➔ **`—`** (Em-dash)
     - <kbd>Alt</kbd> + `0150` ➔ **`–`** (En-dash)
     - <kbd>Alt</kbd> + `0149` ➔ **`•`** (Bullet Point)
   - **Classic Arrows and UI Symbols (CP437):**
     - <kbd>Alt</kbd> + `24` ➔ **`↑`** *(Up arrow)*
     - <kbd>Alt</kbd> + `25` ➔ **`↓`** *(Down arrow)*
     - <kbd>Alt</kbd> + `26` ➔ **`→`** *(Right arrow)*
     - <kbd>Alt</kbd> + `27` ➔ **`←`** *(Left arrow)*
     - <kbd>Alt</kbd> + `16` ➔ **`►`** *(Right triangle)*
     - <kbd>Alt</kbd> + `17` ➔ **`◄`** *(Left triangle)*
     - <kbd>Alt</kbd> + `30` ➔ **`▲`** *(Up triangle)*
     - <kbd>Alt</kbd> + `31` ➔ **`▼`** *(Down triangle)*
   - **Modern Triangular Arrows (`⭡ ⭢ ⭣ ⭠` - U+2B60..2B63):**
     - Direct mnemonic shortcuts via the numeric keypad (<kbd>8</kbd>=Up, <kbd>6</kbd>=Right, <kbd>2</kbd>=Down, <kbd>4</kbd>=Left):
       - <kbd>Alt</kbd> + `88` ➔ **`⭡`**
       - <kbd>Alt</kbd> + `66` ➔ **`⭢`**
       - <kbd>Alt</kbd> + `22` ➔ **`⭣`**
       - <kbd>Alt</kbd> + `44` ➔ **`⭠`**
     - Also accessible via their full Unicode decimal codes (`11105`, `11106`, `11107`, `11104`).
   - **Without leading zero (Windows OEM / CP850):**
     - <kbd>Alt</kbd> + `167` ➔ **`º`**
     - <kbd>Alt</kbd> + `166` ➔ **`ª`**
     - Any standard OEM / extended ASCII numeric code.

---

## 📂 3. Files and System Structure

| File | Purpose |
| :--- | :--- |
| `scripts/daemons/alt-numpad-daemon.py` | Source code of the capture and injection daemon via evdev/uinput. |
| `~/.local/bin/alt-numpad-daemon.py` | Production user executable binary. |
| `config/systemd/user/alt-numpad.service` | User systemd unit template. |
| `~/.config/systemd/user/alt-numpad.service` | Active systemd service in user scope. |
| `scripts/02_teclado_cedilha_numlock.sh` | Idempotent provisioning script that installs and enables the service. |

---

## 🚀 4. Management & Verification Commands

### Check service status:
```bash
systemctl --user status alt-numpad.service
```

### View live logs:
```bash
journalctl --user -u alt-numpad.service -f
```

### Restart the service:
```bash
systemctl --user restart alt-numpad.service
```
