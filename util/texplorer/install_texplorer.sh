#!/bin/bash
# ==============================================================================
# Utilitário: Instalação e Build Patcheado do TExplorer (Textic/TExplorer)
# ==============================================================================
# Instala o pacote .deb oficial do TExplorer (ícones, .desktop e integração base)
# e, quando Rust/Cargo estiver disponível, compila e instala em /usr/local/bin/texplorer
# a versão patcheada com correções para Linux/COSMIC Wayland:
#   1. WindowOptions::app_id = Some("texplorer".into()) -> corrige ícone na Dock,
#      minimizar/restaurar no COSMIC e regras de tiling_exception_custom.
#   2. resolve_smb_local_path() -> corrige reabertura de shares SMB já conectados
#      via GVFS (/run/user/$UID/gvfs/...) em vez de tentar caminho UNC do Windows.
#   3. gvfs_connect() -> corrige ordem de stdin (Domain/Password) no gio mount
#      quando o usuário já vai embutido na URI smb://user@host/share.
#   4. Corrige StartupWMClass vazio no override local do Remmina Flatpak, evitando
#      que janelas sem app_id herdem o ícone do Remmina no COSMIC.
#
# Uso:
#   ./util/texplorer/install_texplorer.sh [--version v1.2.0] [--no-build] [--force] [--sync-smb-only]
# ==============================================================================

set -euo pipefail

TEXPLORER_VERSION="${TEXPLORER_VERSION:-v1.2.0}"
NO_BUILD=false
FORCE_BUILD=false
SYNC_SMB_ONLY=false

while [[ $# -gt 0 ]]; do
    case "$1" in
        --version)
            TEXPLORER_VERSION="$2"
            shift 2
            ;;
        --no-build)
            NO_BUILD=true
            shift
            ;;
        --force)
            FORCE_BUILD=true
            shift
            ;;
        --sync-smb-only)
            SYNC_SMB_ONLY=true
            shift
            ;;
        -h|--help)
            echo "Uso: $0 [--version v1.2.0] [--no-build] [--force] [--sync-smb-only]"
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

echo "📦 [TExplorer] Instalando base oficial ($TEXPLORER_VERSION)..."
DEB_URL="https://github.com/Textic/TExplorer/releases/download/${TEXPLORER_VERSION}/texplorer-${TEXPLORER_VERSION}-linux-x86_64.deb"
if ! dpkg -s texplorer >/dev/null 2>&1; then
    if curl -fsSL -o "$WORK_TMP/texplorer.deb" "$DEB_URL"; then
        sudo apt-get install -y "$WORK_TMP/texplorer.deb" || sudo dpkg -i "$WORK_TMP/texplorer.deb"
    else
        echo "⚠️  Não foi possível baixar o .deb oficial de $DEB_URL."
    fi
else
    echo "ℹ️  Pacote .deb texplorer já instalado."
fi

# Resolve caminho do cargo (incluindo ~/.cargo/bin do usuário real)
CARGO_BIN=$(command -v cargo || true)
if [ -z "$CARGO_BIN" ] && [ -x "$REAL_HOME/.cargo/bin/cargo" ]; then
    CARGO_BIN="$REAL_HOME/.cargo/bin/cargo"
fi

if [ "$NO_BUILD" = false ] && [ -n "$CARGO_BIN" ] && command -v git >/dev/null 2>&1; then
    if [ ! -x /usr/local/bin/texplorer ] || [ "$FORCE_BUILD" = true ]; then
        echo "🛠️  [TExplorer] Clonando $TEXPLORER_VERSION e aplicando patches COSMIC/Wayland + SMB GVFS..."
        SRC_DIR="$WORK_TMP/src"
        run_as_user git clone --depth 1 --branch "$TEXPLORER_VERSION" https://github.com/Textic/TExplorer.git "$SRC_DIR"

        python3 - "$SRC_DIR" << 'PYEOF'
import os
import sys

src_dir = sys.argv[1]

# 1. Patch app_id no WindowOptions (main.rs)
main_rs = os.path.join(src_dir, "crates/texplorer-app/src/main.rs")
with open(main_rs, "r", encoding="utf-8") as f:
    content = f.read()
if 'app_id: Some("texplorer".into())' not in content:
    target = '        window_decorations: cfg!(target_os = "linux").then_some(WindowDecorations::Client),\n        app_owns_titlebar_drag: true,'
    replacement = '        window_decorations: cfg!(target_os = "linux").then_some(WindowDecorations::Client),\n        app_id: Some("texplorer".into()),\n        app_owns_titlebar_drag: true,'
    assert target in content, "Target WindowOptions não encontrado em main.rs"
    content = content.replace(target, replacement, 1)
    with open(main_rs, "w", encoding="utf-8") as f:
        f.write(content)

# 2. Patch resolve_smb_local_path em network_share.rs
net_rs = os.path.join(src_dir, "crates/texplorer-platform/src/network_share.rs")
with open(net_rs, "r", encoding="utf-8") as f:
    content = f.read()
if "pub fn resolve_smb_local_path" not in content:
    fn_code = '''/// Resolves an already-connected SMB UNC path (`\\\\server\\share[\\sub]`) to a navigable
/// local filesystem path (on Linux, the GVFS mount path under `/run/user/$UID/gvfs`).
pub fn resolve_smb_local_path(raw_path: &str) -> String {
    #[cfg(target_os = "linux")]
    {
        if let Some(unc) = normalize_smb_share_path(raw_path) {
            if let Some(mut mounted) = linux_impl::find_gvfs_mount_for_unc(&unc) {
                if let Some((_, Some(sub))) = smb_unc_to_uri(&unc, None) {
                    mounted = mounted.join(sub);
                }
                return mounted.to_string_lossy().into_owned();
            }
        }
    }
    raw_path.to_string()
}

/// Passively enumerates currently connected SMB/UNC disk shares in the local session'''
    content = content.replace(
        "/// Passively enumerates currently connected SMB/UNC disk shares in the local session",
        fn_code,
        1,
    )
    content = content.replace(
        "    fn find_gvfs_mount_for_unc(unc: &str) -> Option<PathBuf> {",
        "    pub(super) fn find_gvfs_mount_for_unc(unc: &str) -> Option<PathBuf> {",
        1,
    )
    # 2b. Patch gvfs_connect stdin (quando user@ está na URI, gio pede apenas Domain e Password)
    old_stdin = '''        if let Some(mut stdin) = child.stdin.take() {
            // Feed optional credentials to gio's interactive prompts (User / Domain / Password).
            if let Some(user) = username.map(str::trim).filter(|s| !s.is_empty()) {
                let _ = writeln!(stdin, "{user}");
                let _ = writeln!(stdin);
            }
            if let Some(pass) = password.filter(|s| !s.is_empty()) {
                let _ = writeln!(stdin, "{pass}");
            }
        }'''
    new_stdin = '''        if let Some(mut stdin) = child.stdin.take() {
            // When `user@` is already embedded in `uri` (`smb://user@server/share`),
            // `gio mount` only prompts for Domain [WORKGROUP] and Password.
            let has_user = username.map(str::trim).is_some_and(|s| !s.is_empty());
            if has_user {
                let _ = writeln!(stdin);
            }
            if let Some(pass) = password.filter(|s| !s.is_empty()) {
                let _ = writeln!(stdin, "{pass}");
            }
        }'''
    if old_stdin in content:
        content = content.replace(old_stdin, new_stdin, 1)
    with open(net_rs, "w", encoding="utf-8") as f:
        f.write(content)

# 3. Exportar resolve_smb_local_path em lib.rs
lib_rs = os.path.join(src_dir, "crates/texplorer-platform/src/lib.rs")
with open(lib_rs, "r", encoding="utf-8") as f:
    content = f.read()
if "resolve_smb_local_path" not in content:
    content = content.replace(
        "pub use network_share::{connect_smb_share, disconnect_smb_share, list_connected_smb_shares};",
        "pub use network_share::{connect_smb_share, disconnect_smb_share, list_connected_smb_shares, resolve_smb_local_path};",
        1,
    )
    with open(lib_rs, "w", encoding="utf-8") as f:
        f.write(content)

# 4. Usar resolve_smb_local_path em workspace.rs
ws_rs = os.path.join(src_dir, "crates/texplorer-app/src/ui/workspace.rs")
with open(ws_rs, "r", encoding="utf-8") as f:
    content = f.read()
if "resolve_smb_local_path" not in content:
    content = content.replace(
        "connect_smb_share, create_hardlink, create_symlink, cursor_screen_pos,",
        "connect_smb_share, create_hardlink, create_symlink, cursor_screen_pos, resolve_smb_local_path,",
        1,
    )
    content = content.replace(
        "self.navigate_pane(side, Location::local(parsed.host), window, cx);",
        "self.navigate_pane(side, Location::local(resolve_smb_local_path(&parsed.host)), window, cx);",
        1,
    )
    content = content.replace(
        "if already_connected && !explicit_connect {\n                    let target = Location::local(conn.host);",
        "if already_connected && !explicit_connect {\n                    let target = Location::local(resolve_smb_local_path(&conn.host));",
        1,
    )
    with open(ws_rs, "w", encoding="utf-8") as f:
        f.write(content)

print("✅ Patches Wayland app_id + SMB GVFS aplicados com sucesso.")
PYEOF

        echo "⚙️  [TExplorer] Compilando release (pode levar alguns minutos)..."
        BUILD_RUSTFLAGS=""
        if [ "$(id -u)" -eq 0 ] && ! dpkg -s libxkbcommon-x11-dev >/dev/null 2>&1; then
            apt-get update -qq && apt-get install -y libxkbcommon-x11-dev || true
        fi
        if [ ! -e /usr/lib/x86_64-linux-gnu/libxkbcommon-x11.so ] && [ -e /usr/lib/x86_64-linux-gnu/libxkbcommon-x11.so.0 ]; then
            mkdir -p "$WORK_TMP/libs"
            ln -sf /usr/lib/x86_64-linux-gnu/libxkbcommon-x11.so.0 "$WORK_TMP/libs/libxkbcommon-x11.so"
            BUILD_RUSTFLAGS="-L $WORK_TMP/libs"
        fi
        run_as_user env PATH="$(dirname "$CARGO_BIN"):$PATH" RUSTFLAGS="$BUILD_RUSTFLAGS" \
            "$CARGO_BIN" build --release --manifest-path "$SRC_DIR/Cargo.toml" --bin texplorer

        if [ "$(id -u)" -eq 0 ]; then
            install -m 755 "$SRC_DIR/target/release/texplorer" /usr/local/bin/texplorer
            echo "✅ Binário patcheado instalado em /usr/local/bin/texplorer"
        else
            mkdir -p "$REAL_HOME/.local/bin"
            install -m 755 "$SRC_DIR/target/release/texplorer" "$REAL_HOME/.local/bin/texplorer"
            echo "✅ Binário patcheado instalado em $REAL_HOME/.local/bin/texplorer"
        fi
    else
        echo "ℹ️  Binário patcheado já instalado (use --force para recompilar)."
    fi
else
    echo "ℹ️  Compilação local pulada (--no-build ou Rust/Git ausente). Usando /usr/bin/texplorer do .deb."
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
