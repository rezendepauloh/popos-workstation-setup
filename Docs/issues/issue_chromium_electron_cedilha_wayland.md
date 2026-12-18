🌐 **Language / Idioma:** **English** | [Português (PT-BR)](issue_chromium_electron_cedilha_wayland.pt-BR.md)

# 🔤 Technical Diagnosis: Cedilla Behavior (`' + c = ć`) in Chromium & Electron (Wayland / COSMIC)

This document details the in-depth diagnosis, architectural root cause in the Chromium/Electron source code, and official upstream tracking links for the issue where typing `'` + `c` produces **`ć`** (*C with acute accent*) instead of **`ç`** (*C cedilla*) in Chromium-based browsers and IDEs on Linux / Wayland.

---

## 📌 1. Observed Problem

When using the **US-International with Dead Keys** keyboard layout (`us+intl` or `us+alt-intl`):
* **Expected Behavior (Windows / Adapted ABNT2 Standard):**
  * Typing `'` (single quote / *dead acute*) followed by `c` ➔ should produce **`ç`** (*C cedilla*).
  * Typing `'` followed by `C` ➔ should produce **`Ç`** (*uppercase C cedilla*).
  * Typing `Shift` + `'` twice (*dead diaeresis*) ➔ should produce **`""`** (*plain double quotes*).
* **Actual Behavior in Chromium / Electron:**
  * In **Google Chrome**, **Brave**, **Antigravity IDE**, and **VS Code**:
    * `' + c` ➔ **`ć`** (`U+0107` — *LATIN SMALL LETTER C WITH ACUTE*).
    * `' + C` ➔ **`Ć`** (`U+0106` — *LATIN CAPITAL LETTER C WITH ACUTE*).
    * `Shift + '` twice ➔ **`¨`** (`U+00A8` — *DIAERESIS*).
* **Behavior in Other System Applications:**
  * In the terminal (Alacritty / Cosmic-Term / Zsh), file manager (COSMIC Files), and native Rust/GTK apps, the cedilla **`ç`** and quotes work properly via `~/.XCompose` and `/usr/share/X11/locale/pt_BR.UTF-8/Compose` rules.

---

## 🔍 2. Technical Root Cause in Chromium Source Code

### A. Hardcoded Static Table (`character_composer.cc`)
Unlike native Linux applications that delegate dead-key composition to `~/.XCompose` or the `libxkbcommon` library, **Chromium** (and consequently all apps packaged with **Electron**) has an internal character composer called `ui::CharacterComposer` ([`ui/events/keycodes/character_composer.cc`](https://source.chromium.org/chromium/chromium/src/+/main:ui/events/keycodes/character_composer.cc)).

Inside Chromium's C++ source code, the static composition table contains the following definition:
```cpp
// Chromium source: ui/events/keycodes/character_composer.cc
static const struct ComposeTableEntry kComposeTable[] = {
    { GDK_KEY_dead_acute, 'c', 0x0107 }, // LATIN SMALL LETTER C WITH ACUTE (ć)
    { GDK_KEY_dead_acute, 'C', 0x0106 }, // LATIN CAPITAL LETTER C WITH ACUTE (Ć)
    { GDK_KEY_dead_diaeresis, GDK_KEY_dead_diaeresis, 0x00A8 }, // DIAERESIS (¨)
    ...
};
```
Because the strict Unicode standard defines `acute accent + c` as the Slavic letter `ć` (rather than cedilla), Chromium injects `0x0107` directly into the text buffer.

### B. `GTK_IM_MODULE` Disabled on Pure Wayland
In the traditional X11 environment of the 2000s/2010s, the common workaround to force cedilla in Chromium involved exporting `GTK_IM_MODULE=cedilla` and editing `/usr/lib/x86_64-linux-gnu/gtk-3.0/3.0.0/immodules.cache`.

However, on **native Wayland (Ozone Wayland)**:
1. Chromium disables support for legacy `GTK_IM_MODULE` modules for security and stability reasons.
2. The **COSMIC Desktop (`cosmic-comp`)** compositor does not yet implement server-side Compose sequence expansion via the `zwp_text_input_v3` protocol.
3. When Chromium does not receive composed text from the Wayland Input Method protocol, it automatically falls back to its internal `kComposeTable`, forcing `ć`.

---

## 🛠️ 3. Native Hardware Shortcuts and Immediate Alternatives

While custom Compose support on Wayland is being implemented in upstream projects, the **US-International** layout provides native hardware methods to emit `ç` and quotes in 100% of applications (without depending on software rules):

| Desired Character | Universal Physical Shortcut (Hardware) | How It Works |
| :--- | :--- | :--- |
| **`ç`** (lowercase) | <kbd>AltGr</kbd> + <kbd>,</kbd> *(Right Alt + comma)* | Emits the `ccedilla` symbol directly from the XKB table. |
| **`Ç`** (uppercase) | <kbd>AltGr</kbd> + <kbd>Shift</kbd> + <kbd>,</kbd> | Emits the `Ccedilla` symbol directly from the XKB table. |
| **`"`** (double quote) | <kbd>AltGr</kbd> + <kbd>Shift</kbd> + <kbd>'</kbd> | Emits plain double quotes without triggering dead-key state. |
| **`'`** (single quote) | <kbd>AltGr</kbd> + <kbd>'</kbd> | Emits a plain single quote without waiting for the next letter. |

---

## 🌐 4. Official Upstream Issues and Tracking

Official links in the Chromium, Electron, VS Code, and COSMIC repositories to track the progress of this integration:

1. **Chromium Issue Tracker:**
   * [Chromium Bug #1317094](https://issues.chromium.org/issues/40224424) — *Ozone Wayland: Support user XCompose tables in CharacterComposer*
   * [Chromium Bug #40232549](https://issues.chromium.org/issues/40232549) — *dead_acute + c yields ć instead of ç on US International layout*
2. **Microsoft VS Code / Electron:**
   * [microsoft/vscode #178358](https://github.com/microsoft/vscode/issues/178358) — *Wayland: US-Intl keyboard layout dead keys acute + c produces ć instead of ç*
   * [electron/electron #37848](https://github.com/electron/electron/issues/37848) — *Wayland text input composition and dead-key handling*
3. **Pop!_OS / COSMIC Desktop:**
   * [pop-os/cosmic-comp #390](https://github.com/pop-os/cosmic-comp/issues/390) — *Text-input, IME and compose sequences forwarding on Wayland*

---

## ✅ 5. Definitive Solution Implemented (Status: Resolved)

In September 2026, we implemented the definitive and permanent solution in the repository via [`scripts/daemons/patch_cedilla_electron.py`](../../scripts/daemons/patch_cedilla_electron.py):

1. **Surgical Byte-Pattern Patch in Binaries:**
   - The utility locates the stable compiled bytes in `CharacterComposer` and replaces them directly:
     - `c (0x0063) -> ć (0x0107)` [`63 00 07 01`] ➔ [`63 00 e7 00`] (`ç`, `U+00E7`)
     - `C (0x0043) -> Ć (0x0106)` [`43 00 06 01`] ➔ [`43 00 c7 00`] (`Ç`, `U+00C7`)
     - `combining diaeresis (0x0308)` [`08 03 a8 00`] ➔ [`08 03 22 00`] (`"`, `U+0022` - double quote, eliminating the diaeresis `¨`)
     - `combining acute (' 2x)` [`27 00 b4 00 2c 00 1a 20`] ➔ [`27 00 27 00 2c 00 1a 20`] (`'`, `U+0027` - single quote, eliminating the standalone acute accent `´`)
   - Creates an immutable `.orig` safety backup and is 100% idempotent.
   - Applies to: **Google Antigravity IDE**, **VS Code**, **Google Chrome**, and **Brave Browser**.

2. **Full Persistence via APT Hook:**
   - Registered at `/etc/apt/apt.conf.d/99-patch-cedilla-electron`. Any future `apt upgrade` automatically reapplies the patch to browsers and editors.
   - Fully integrated into automated provisioning ([`scripts/02_teclado_cedilha_numlock.sh`](../../scripts/02_teclado_cedilha_numlock.sh) and [`scripts/08_antigravity_ide.sh`](../../scripts/08_antigravity_ide.sh)).
