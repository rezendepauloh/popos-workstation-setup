🌐 **Language / Idioma:** **English** | [Português (PT-BR)](nautilus_gerenciador_arquivos_padrao.pt-BR.md)

# 📁 Configuration Guide: Nautilus (GNOME Files) as Default File Manager

This document describes the technical reasons, integrated scripts, and commands required to set **Nautilus (GNOME Files)** as the default file manager on **Pop!_OS 24.04 (COSMIC Desktop Environment)**, replacing `COSMIC Files` (`com.system76.CosmicFiles`).

---

## 📌 Motivation for the Switch

`COSMIC Files` is still under active development and can exhibit instabilities in daily use:
- Intermittent crashes when browsing directories with a large volume of files.
- Limitations in integrating with remote network shares (Samba/SMB, SSHFS, WebDAV, Google Drive).
- Unexpected drag-and-drop behavior with legacy software or Flatpaks.

**Nautilus**, together with `gvfs` backends (`gvfs-backends`), offers maximum stability, mature network mount support, solid integration with the system's visual theme, and excellent performance.

---

## 🚀 How Integration Works in the Scripts

The replacement was incorporated into the following project modules:

1. **`scripts/04_pacotes_base_dev.sh`**:
   - Added the essential `nautilus` and `gvfs-backends` packages to `apt install`.
2. **`scripts/09_onlyoffice_padrao.sh`**:
   - Associates the `inode/directory` MIME type directly with `org.gnome.Nautilus.desktop` via:
     - `xdg-mime default org.gnome.Nautilus.desktop inode/directory`
     - `gio mime inode/directory org.gnome.Nautilus.desktop`
     - Persistent writing to the `[Default Applications]` sections of `~/.config/mimeapps.list` and `~/.config/cosmic-mimeapps.list`.
3. **`scripts/14_cosmic_theme_restore.sh`**:
   - Registers `org.gnome.Nautilus` and `org.gnome.NautilusDialog` in COSMIC tiling exceptions (`tiling_exception_custom`), ensuring file windows open smoothly in floating mode.
4. **`scripts/15_cosmic_menu_dock.sh`**:
   - Replaces `com.system76.CosmicFiles` with `org.gnome.Nautilus` in the COSMIC Dock (`favorites`).
   - Removes Nautilus from the generic utilities folder so it remains accessible as a primary application in the menu and favorites bar.

---

## 🛠️ Manual Commands for Immediate Execution

If you want to apply or reset Nautilus manually without running the full setup:

### 1. Install the packages
```bash
sudo apt update && sudo apt install -y nautilus gvfs-backends
```

### 2. Set as Default File Manager (MIME inode/directory)
```bash
# Set via XDG MIME
xdg-mime default org.gnome.Nautilus.desktop inode/directory

# Set via GIO (GNOME/GLib)
gio mime inode/directory org.gnome.Nautilus.desktop
```

### 3. Pin to the COSMIC Dock and refresh menus
```bash
python3 -c "
import os, re

fav_path = os.path.expanduser('~/.config/cosmic/com.system76.CosmicAppList/v1/favorites')
if os.path.exists(fav_path):
    with open(fav_path, 'r') as f:
        data = f.read()
    if 'com.system76.CosmicFiles' in data:
        data = data.replace('\"com.system76.CosmicFiles\"', '\"org.gnome.Nautilus\"')
    elif '\"org.gnome.Nautilus\"' not in data:
        data = re.sub(r'(\[\s*)', r'\1\"org.gnome.Nautilus\",\n    ', data)
    with open(fav_path, 'w') as f:
        f.write(data)
"

# Reload COSMIC panel and app library
pkill -f cosmic-panel 2>/dev/null || true
pkill -f cosmic-app-library 2>/dev/null || true
```

### 4. Verify that the association is active
```bash
xdg-mime query default inode/directory
# Should return: org.gnome.Nautilus.desktop
```

---

## 🔍 Testing
Open any directory via terminal:
```bash
xdg-open ~
```
The Home directory should open immediately in **Nautilus**.
