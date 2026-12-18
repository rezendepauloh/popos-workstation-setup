🌐 **Language / Idioma:** **English** | [Português (PT-BR)](como-atualizar-antigravity.pt-BR.md)

# 🚀 Google Antigravity IDE Update Guide

This guide explains how to use the [update_antigravity.sh](../../util/update-antigravity/update_antigravity.sh) utility to keep **Google Antigravity IDE** up to date in `/opt/antigravity`.

---

## 📋 What the Script Does

1. **Version Check**:
   - Reads the installed version from `/opt/antigravity/resources/app/package.json`.
   - Queries the official Antigravity releases API to obtain the latest stable version.
2. **Download and Extraction**:
   - Downloads the official `.tar.gz` package and extracts it to `/opt/antigravity`.
   - Adjusts `chrome-sandbox` permissions (`chown root:root` and `chmod 4755`).
3. **Preservation of Customizations**:
   - Keeps the Wayland wrapper at `/opt/antigravity/bin/antigravity-ide`.
   - Reapplies the cedilla and quotes binary patch (`' + c = ç`) to the Electron binary (`/opt/antigravity/antigravity-ide`).

---

## 🚀 How to Run

### 1. Check if an update is available
```bash
./util/update-antigravity/update_antigravity.sh --check
```

### 2. Update to the latest version
```bash
./util/update-antigravity/update_antigravity.sh
```

### 3. Force reinstallation (even on the current version)
```bash
./util/update-antigravity/update_antigravity.sh --force
```

---

## ⚠️ Notes

- After updating, **restart Antigravity IDE** to load the new version.
- The script uses `sudo` to extract into `/opt/antigravity` and apply the binary patch.
