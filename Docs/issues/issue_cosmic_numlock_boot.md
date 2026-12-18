🌐 **Language / Idioma:** **English** | [Português (PT-BR)](issue_cosmic_numlock_boot.pt-BR.md)

# 🐛 Diagnosis & Solution Report: NumLock at Boot and Login Screen (COSMIC Desktop / Wayland)

---

## 📌 Environment Information

* **Operating System:** Pop!_OS 24.04 LTS x86_64
* **Desktop Environment:** COSMIC Desktop Environment
* **Display Server / Compositor:** Wayland (`cosmic-comp`)
* **Login Manager:** `cosmic-greeter` / `greetd` (system user `cosmic-greeter`, UID 987)
* **Keyboard Layout:** US-Intl with Cedilla (`'+c = ç`) and dedicated physical numeric keypad

---

## 🔍 Identified Root Cause

1. **Separation of Compositor Instances Between Greeter and User:**
   * `cosmic-greeter` runs under its own isolated system user (`cosmic-greeter`), whose HOME directory is `/var/lib/cosmic-greeter`.
   * When the computer boots, `cosmic-greeter` launches an instance of `cosmic-comp` on the login screen. That instance looks for its preferences at:
     `/var/lib/cosmic-greeter/.config/cosmic/com.system76.CosmicComp/v1/numlock_state`
   * Because this file did not exist by default, the greeter initialized keyboards with NumLock **disabled**.
   * Upon logging in, the inactive hardware state inherited from the welcome screen was not immediately restored by the user's desktop session.

2. **Ineffective Legacy Solutions on Wayland:**
   * `numlockx on` only works on X11/XWayland and does not control LEDs or modifiers of the native Wayland compositor.
   * `setleds` only affects text virtual TTY consoles (`/dev/tty[1-6]`).

---

## 🛠️ Implemented Solution

To ensure NumLock starts enabled **from the login screen** and remains active on the desktop:

1. **Provisioning in the `cosmic-greeter` Directory:**
   * Creation of the greeter configuration directory:
     `/var/lib/cosmic-greeter/.config/cosmic/com.system76.CosmicComp/v1/`
   * Writing `numlock_state` containing `true` and mirroring the `xkb_config` layout.
   * Adjusting ownership permissions to the system user `cosmic-greeter:cosmic-greeter`.

2. **Provisioning in the User Profile:**
   * Writing `true` to `~/.config/cosmic/com.system76.CosmicComp/v1/numlock_state`.

3. **Support and Hardware Layers:**
   * Systemd service `/etc/systemd/system/numlock.service` for TTYs and Udev rules `/etc/udev/rules.d/99-numlock.rules` to turn on LEDs upon hotplug.

---

## 📎 Related Setup Configuration Files

* [`scripts/02_teclado_cedilha_numlock.sh`](../../scripts/02_teclado_cedilha_numlock.sh)
* [`scripts/21_autostart_config.sh`](../../scripts/21_autostart_config.sh)
* [`README.md`](../../README.md)
