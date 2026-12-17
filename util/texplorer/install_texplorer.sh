#!/bin/bash
# ==============================================================================
# Utilitário: Instalação e Sincronização SMB do TExplorer (Textic/TExplorer)
# ==============================================================================
# Instala o pacote .deb oficial do TExplorer (v1.4.1+, que já inclui upstream:
#   - WindowOptions::app_id = Some("texplorer".into()) para Wayland/COSMIC;
#   - resolve_smb_local_path() e fix de stdin do gio mount para SMB GVFS;
#   - suporte nativo a i18n incluindo Português do Brasil pt-BR).
#
# Também:
#   - Mantém opção --build-from-source para compilar do código-fonte se desejado.
#   - Corrige StartupWMClass vazio no override local do Remmina Flatpak.
#   - Sincroniza compartilhamentos SMB do UmbrelOS (.env -> config.toml).
#
# Uso:
#   ./util/texplorer/install_texplorer.sh [--version v1.4.1] [--build-from-source] [--force] [--sync-smb-only]
# ==============================================================================

set -euo pipefail

TEXPLORER_VERSION="${TEXPLORER_VERSION:-v1.4.1}"
BUILD_FROM_SOURCE=false
FORCE_INSTALL=false
SYNC_SMB_ONLY=false

while [[ $# -gt 0 ]]; do
    case "$1" in
        --version)
            TEXPLORER_VERSION="$2"
            shift 2
            ;;
        --no-build)
            BUILD_FROM_SOURCE=false
            shift
            ;;
        --build-from-source)
            BUILD_FROM_SOURCE=true
            shift
            ;;
        --force)
            FORCE_INSTALL=true
            shift
            ;;
        --sync-smb-only)
            SYNC_SMB_ONLY=true
            shift
            ;;
        -h|--help)
            echo "Uso: $0 [--version v1.4.1] [--build-from-source] [--force] [--sync-smb-only]"
            exit 0
            ;;
        *)
            echo "Opção desconhecida: $1" >&2
            exit 1
            ;;
    esac
done

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
REAL_USER="${SUDO_USER:-$USER}"
REAL_HOME=$(getent passwd "$REAL_USER" | cut -d: -f6)
REAL_HOME="${REAL_HOME:-$HOME}"

sync_texplorer_smb_from_env() {
    local env_file="$REPO_ROOT/.env"
    local config_file="$REAL_HOME/.config/texplorer/config.toml"

    if [ ! -f "$env_file" ]; then
        return 0
    fi

    python3 - "$env_file" "$config_file" << 'PYEOF'
import os
import re
import sys
import uuid

env_file, config_file = sys.argv[1], sys.argv[2]

env_vars = {}
with open(env_file, "r", encoding="utf-8") as f:
    for line in f:
        line = line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        k, v = line.split("=", 1)
        v = v.strip()
        if (v.startswith('"') and v.endswith('"')) or (v.startswith("'") and v.endswith("'")):
            v = v[1:-1]
        env_vars[k.strip()] = v

smb_host = env_vars.get("TEXPLORER_UMBREL_SMB_HOST", "").strip()
smb_shares_raw = env_vars.get("TEXPLORER_UMBREL_SMB_SHARES", "").strip()
smb_user = env_vars.get("TEXPLORER_UMBREL_SMB_USER", "").strip()

if not smb_host or not smb_shares_raw:
    sys.exit(0)

os.makedirs(os.path.dirname(config_file), exist_ok=True)
existing = ""
if os.path.isfile(config_file):
    with open(config_file, "r", encoding="utf-8") as f:
        existing = f.read()

blocks_to_add = []
for item in smb_shares_raw.split(","):
    item = item.strip()
    if not item:
        continue
    if ":" in item:
        display_name, share_name = [p.strip() for p in item.split(":", 1)]
    else:
        display_name, share_name = f"Umbrel - {item}", item
    if not share_name:
        continue

    unc_host = f"\\\\{smb_host}\\{share_name}"
    if unc_host.lower() in existing.lower():
        continue

    entry_uuid = str(uuid.uuid5(uuid.NAMESPACE_URL, f"smb://{smb_host}/{share_name}"))
    safe_name = display_name.replace('"', '\\"')
    safe_user = smb_user.replace('"', '\\"')
    block = (
        "\n[[network]]\n"
        f'id = "{entry_uuid}"\n'
        f'name = "{safe_name}"\n'
        'protocol = "smb"\n'
        f"host = '{unc_host}'\n"
        "port = 445\n"
        f'username = "{safe_user}"\n'
        'remote_path = "/"\n'
        'auth_mode = "password"\n'
        "sftp_sudo = false\n"
        "save_password = true\n"
        "auto_connect = false\n"
    )
    blocks_to_add.append((display_name, block))

if not blocks_to_add:
    print("ℹ️  [TExplorer] Shares SMB do UmbrelOS já configurados em config.toml.")
    sys.exit(0)

insert_text = "".join(b for _, b in blocks_to_add)
if "[colors]" in existing:
    updated = existing.replace("[colors]", insert_text.lstrip("\n") + "\n[colors]", 1)
else:
    updated = existing.rstrip() + "\n" + insert_text

with open(config_file, "w", encoding="utf-8") as f:
    f.write(updated)

names = ", ".join(n for n, _ in blocks_to_add)
print(f"✅ [TExplorer] Shares SMB adicionados em config.toml: {names}")
PYEOF

    chown "$REAL_USER:$REAL_USER" "$config_file" 2>/dev/null || true
}

if [ "$SYNC_SMB_ONLY" = true ]; then
    sync_texplorer_smb_from_env
    exit 0
fi

WORK_TMP=$(mktemp -d /tmp/texplorer_install_XXXXXX)
trap 'rm -rf "$WORK_TMP"' EXIT

run_as_user() {
    if [ "$(id -u)" -eq 0 ] && [ "$REAL_USER" != "root" ]; then
        sudo -u "$REAL_USER" "$@"
    else
        "$@"
    fi
}

echo "📦 [TExplorer] Instalando pacote .deb oficial ($TEXPLORER_VERSION)..."
DEB_URL="https://github.com/Textic/TExplorer/releases/download/${TEXPLORER_VERSION}/texplorer-${TEXPLORER_VERSION}-linux-x86_64.deb"
INSTALLED_VER=$(dpkg-query -W -f='${Version}' texplorer 2>/dev/null || true)
TARGET_VER="${TEXPLORER_VERSION#v}"
if [ "$INSTALLED_VER" != "$TARGET_VER" ] || [ "$FORCE_INSTALL" = true ]; then
    if curl -fsSL -o "$WORK_TMP/texplorer.deb" "$DEB_URL"; then
        sudo apt-get install -y "$WORK_TMP/texplorer.deb" || sudo dpkg -i "$WORK_TMP/texplorer.deb"
        # Remove binário antigo patcheado da v1.2.0 caso exista em ~/.local/bin ou /usr/local/bin
        rm -f "$REAL_HOME/.local/bin/texplorer" /usr/local/bin/texplorer 2>/dev/null || true
    else
        echo "⚠️  Não foi possível baixar o .deb oficial de $DEB_URL."
    fi
else
    echo "ℹ️  Pacote .deb texplorer $TARGET_VER já está instalado."
fi

# Compilação opcional a partir do código-fonte (--build-from-source)
CARGO_BIN=$(command -v cargo || true)
if [ -z "$CARGO_BIN" ] && [ -x "$REAL_HOME/.cargo/bin/cargo" ]; then
    CARGO_BIN="$REAL_HOME/.cargo/bin/cargo"
fi

if [ "$BUILD_FROM_SOURCE" = true ] && [ -n "$CARGO_BIN" ] && command -v git >/dev/null 2>&1; then
    echo "🛠️  [TExplorer] Clonando $TEXPLORER_VERSION para compilação local..."
    SRC_DIR="$WORK_TMP/src"
    run_as_user git clone --depth 1 --branch "$TEXPLORER_VERSION" https://github.com/Textic/TExplorer.git "$SRC_DIR"
    BUILD_RUSTFLAGS=""
    if [ ! -e /usr/lib/x86_64-linux-gnu/libxkbcommon-x11.so ] && [ -e /usr/lib/x86_64-linux-gnu/libxkbcommon-x11.so.0 ]; then
        mkdir -p "$WORK_TMP/libs"
        ln -sf /usr/lib/x86_64-linux-gnu/libxkbcommon-x11.so.0 "$WORK_TMP/libs/libxkbcommon-x11.so"
        BUILD_RUSTFLAGS="-L $WORK_TMP/libs"
    fi
    run_as_user env PATH="$(dirname "$CARGO_BIN"):$PATH" RUSTFLAGS="$BUILD_RUSTFLAGS" \
        "$CARGO_BIN" build --release --manifest-path "$SRC_DIR/Cargo.toml" --bin texplorer
    mkdir -p "$REAL_HOME/.local/bin"
    install -m 755 "$SRC_DIR/target/release/texplorer" "$REAL_HOME/.local/bin/texplorer"
    echo "✅ Binário compilado instalado em $REAL_HOME/.local/bin/texplorer"
fi

# Garante override .desktop apontando para o binário patcheado quando presente
USER_APPS_DIR="$REAL_HOME/.local/share/applications"
mkdir -p "$USER_APPS_DIR"
TEXPLORER_EXEC="/usr/bin/texplorer"
if [ -x /usr/local/bin/texplorer ]; then
    TEXPLORER_EXEC="/usr/local/bin/texplorer"
elif [ -x "$REAL_HOME/.local/bin/texplorer" ]; then
    TEXPLORER_EXEC="$REAL_HOME/.local/bin/texplorer"
fi

cat << EOF > "$USER_APPS_DIR/texplorer.desktop"
[Desktop Entry]
Type=Application
Name=TExplorer
GenericName=File Manager
Comment=Fast GPU-accelerated file explorer with Disk Space Analyzer, instant search & encrypted P2P/SFTP/SMB transfers
Exec=${TEXPLORER_EXEC} %F
Icon=texplorer
Terminal=false
Categories=System;FileTools;FileManager;Utility;
MimeType=inode/directory;
Keywords=file;manager;explorer;disk;analyzer;p2p;sftp;smb;
StartupNotify=true
StartupWMClass=texplorer
EOF
chown "$REAL_USER:$REAL_USER" "$USER_APPS_DIR/texplorer.desktop" 2>/dev/null || true

# Fix defensivo: Remmina Flatpak envia StartupWMClass= vazio, o que faz o COSMIC
# atribuir o ícone do Remmina a qualquer janela Wayland sem app_id
REMMINA_FLATPAK_DESKTOP="/var/lib/flatpak/exports/share/applications/org.remmina.Remmina.desktop"
if [ -f "$REMMINA_FLATPAK_DESKTOP" ] && grep -q '^StartupWMClass=$' "$REMMINA_FLATPAK_DESKTOP"; then
    cp -f "$REMMINA_FLATPAK_DESKTOP" "$USER_APPS_DIR/org.remmina.Remmina.desktop"
    sed -i 's|^StartupWMClass=$|StartupWMClass=org.remmina.Remmina|' "$USER_APPS_DIR/org.remmina.Remmina.desktop"
    chown "$REAL_USER:$REAL_USER" "$USER_APPS_DIR/org.remmina.Remmina.desktop" 2>/dev/null || true
    echo "✅ Override local do Remmina ajustado (StartupWMClass=org.remmina.Remmina)."
fi

run_as_user update-desktop-database "$USER_APPS_DIR" 2>/dev/null || true
sync_texplorer_smb_from_env
echo "✅ [TExplorer] Instalação concluída!"
