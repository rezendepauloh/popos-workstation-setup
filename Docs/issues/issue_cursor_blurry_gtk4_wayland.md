🌐 **Language / Idioma:** **English** | [Português (PT-BR)](issue_cursor_blurry_gtk4_wayland.pt-BR.md)

# 🖱️ Technical Issue: Blurry Cursor When Shaking Over GTK4 Windows (Nautilus) on Wayland

## 📌 Context & Symptoms

* **Environment:** Pop!_OS 24.04 LTS with COSMIC Desktop (`cosmic-comp`) under a native Wayland session.
* **Cursor Theme:** `Bibata-Modern-Classic` (or any modern theme with multiple embedded HiDPI resolutions).
* **Feature:** *Shake to find cursor* (rapidly shaking the mouse to enlarge the cursor and locate it on screen).
* **Observed Behavior:**
  * Over the wallpaper (desktop), top panel, or COSMIC dock, the cursor scales up completely sharp with smooth (vector-like) edges.
  * When hovering or shaking the cursor over the **Nautilus (Files / GTK4)** window or other third-party graphical clients, the enlarged cursor becomes visibly blurry and pixelated.
  * As soon as the cursor leaves the Nautilus window and returns to the desktop, it immediately regains full sharpness.
* **Video Recording:** Documented in the test recording at [`temp/Kooha-2026-10-22-09-43-01.mp4`](../temp/Kooha-2026-10-22-09-43-01.mp4).

---

## 🔍 Technical Root Cause: Server-Side vs. Client-Side Cursor on Wayland

The visual discrepancy occurs due to the coexistence of two pointer rendering paradigms in the Wayland protocol:

```mermaid
graph TD
    A[Mouse Shake Motion] --> B{Where is the cursor positioned?}
    B -->|Desktop / Panel / Dock| C[Server-Side Cursor: cosmic-comp]
    B -->|Nautilus / GTK4 Window| D[Client-Side Cursor: libwayland / GTK4]
    
    C --> E[Compositor selects the 64px / 96px bitmap from the Bibata theme]
    E --> F[Crisp and Crystal-Clear Rendering]
    
    D --> G[Nautilus provides a fixed 24px wl_surface micro-surface]
    G --> H[cosmic-comp is forced to bilinearly upscale the small image]
    H --> I[Result: Blurry / Pixelated Cursor]
```

1. **Server-Side Cursor (Managed by `cosmic-comp`):**
   * On the compositor's own surfaces, `cosmic-comp` has direct access to the XCursor theme TOC table (`Bibata-Modern-Classic`), which contains 14 different resolutions (`16, 20, 22, 24, 28, 32, 40, 48, 56, 64, 72, 80, 88, 96px`).
   * Upon detecting the shake, the compositor renders the cursor directly from the highest resolution layer (`96px`), maintaining absolute fidelity.

2. **Client-Side Cursor (GTK4 / Libwayland Legacy):**
   * In the classic Wayland model, client applications are responsible for creating and providing a `wl_surface` for the mouse pointer when it is inside their windows.
   * Nautilus instantiates the cursor texture at the default configured base size (`24px`).
   * The client application does not know that the user is shaking the mouse to enlarge it. Only the compositor (`cosmic-comp`) knows this.
   * Because the client does not dynamically swap its `wl_surface` for a larger texture, the compositor has no choice but to upscale the existing 24px texture in software (bilinear interpolation), causing the visual blur.

---

## 🌐 Upstream Tracking & Protocol Migration

This architectural limitation is already well known to the Wayland community and the System76 and GNOME teams:

### 1. Official Issues for Tracking
* **System76 / COSMIC Desktop Compositor:**
  * [pop-os/cosmic-comp #789](https://github.com/pop-os/cosmic-comp/issues/789) — *Mouse cursor on scaled display / surface renders blurry on most windows*
  * [pop-os/cosmic-epoch #120](https://github.com/pop-os/cosmic-epoch/issues) — *Wayland cursor shape integration and fractional scaling roadmap*
* **Wayland Protocols Upstream:**
  * [wayland/wayland-protocols `wp_cursor_shape_v1`](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/merge_requests/181) — *Cursor Shape Protocol Specification*

### 2. The Definitive Solution: Adoption of `wp_cursor_shape_v1`
* **How the new specification works:**
  * With the new `wp_cursor_shape_v1` protocol, clients (Nautilus, browsers, editors) **stop rendering graphical cursor surfaces**.
  * The application sends only a lightweight semantic message to the compositor, such as: `wp_cursor_shape_device_v1.set_shape(default)` or `set_shape(pointer)`.
  * The Wayland compositor takes 100% responsibility for drawing the texture on all screens, ensuring that *shake to find*, fractional scaling, and HiDPI themes remain uniformly sharp across every application.
* **Current Status:**
  * `cosmic-comp` and GTK4 already have preliminary code for the protocol. As Pop!_OS 24.04 LTS package updates mature support in system libraries, the blur will disappear automatically without requiring manual changes.

---

## 🛠️ Configuration Applied on the Workstation

In the Pop!_OS setup, we ensure that all ideal prerequisites are already active:

1. **Multi-DPI Bibata Modern Classic Theme:**
   * Installed at `~/.local/share/icons/Bibata-Modern-Classic` and provided via APT (`bibata-cursor-theme`).
   * Full compiled support for resolutions from `16px` to `96px`.
2. **Global Environment Variable Declaration:**
   * `~/.config/environment.d/10-cursor.conf` (`XCURSOR_THEME="Bibata-Modern-Classic"`, `XCURSOR_SIZE="24"`).
   * `~/.icons/default/index.theme` configured with `Inherits=Bibata-Modern-Classic`.
   * GSettings configured with `org.gnome.desktop.interface cursor-theme 'Bibata-Modern-Classic'`.
3. **Idempotency in the Official Script:**
   * Registered and preserved in [`scripts/14_cosmic_theme_restore.sh`](../../scripts/14_cosmic_theme_restore.sh).

> [!NOTE]
> **Current Recommendation:** Continue using the system normally. The enlargement effect fulfills its ergonomic locating purpose, and sharpness over client-side windows will be gradually unified as the `wp_cursor_shape_v1` protocol matures in automatic Pop!_OS updates.
