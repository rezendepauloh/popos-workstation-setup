#!/bin/bash
# ==============================================================================
# Módulo 06: Instalação de Softwares de Workflow (VS Code, Flatpaks, Espanso, Kando)
# ==============================================================================

set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/00_comum.sh"

FLAG_NAME="SOFTWARE_INSTALL"

if check_flag "$FLAG_NAME" "$@"; then
    log_msg "INFO" "⏭️  Softwares de Workflow já instalados anteriormente. Pulando..."
    exit 0
fi

log_msg "HEADER" "6. INSTALAÇÃO DE SOFTWARES DE WORKFLOW"

WORK_TMP=$(mktemp -d /tmp/popos_workflow_XXXXXX)
chmod 700 "$WORK_TMP"
trap 'rm -rf "$WORK_TMP"' EXIT

# 1. Repositório Oficial e Instalação do VS Code
log_msg "INFO" "Configurando repositório oficial do VS Code..."
sudo mkdir -p /etc/apt/keyrings
wget -qO- https://packages.microsoft.com/keys/microsoft.asc | sudo gpg --dearmor --yes -o /etc/apt/keyrings/packages.microsoft.gpg
echo "deb [arch=amd64,arm64,armhf signed-by=/etc/apt/keyrings/packages.microsoft.gpg] https://packages.microsoft.com/repos/code stable main" | sudo tee /etc/apt/sources.list.d/vscode.list > /dev/null
sudo apt update
sudo apt install -y code

# Configurações de flags do VS Code para Wayland nativo (evita crash caso o XWayland caia)
mkdir -p "$REAL_HOME/.config"
cat << 'EOF' > "$REAL_HOME/.config/code-flags.conf"
--ozone-platform=wayland
EOF
chown "$REAL_USER:$REAL_USER" "$REAL_HOME/.config/code-flags.conf" 2>/dev/null || true

# Limpeza preventiva de locks residuais do VS Code
rm -f "$REAL_HOME/.config/Code/code.lock" 2>/dev/null || true

# Configurações do CopyQ para monitoramento contínuo da área de transferência
COPYQ_CONFIG_DIR="$REAL_HOME/.config/copyq"
mkdir -p "$COPYQ_CONFIG_DIR"
cat << 'EOF' > "$COPYQ_CONFIG_DIR/copyq.conf"
[Options]
check_clipboard=true
check_selection=false
copy_clipboard=true
copy_selection=false
always_on_top=false
autostart=false
clipboard_tab=&clipboard
item_data_threshold=1024
max_items=500
save_filter_history=true
show_simple_items=true
tray_items=10
EOF
chown -R "$REAL_USER:$REAL_USER" "$COPYQ_CONFIG_DIR" 2>/dev/null || true

# 2. Configuração de Navegadores Web (Firefox Flatpak, Chrome e Brave) e Transição LibreOffice -> Flatpak
log_msg "INFO" "Garantindo transição do Firefox e LibreOffice para Flatpak e removendo pacotes deb residuais..."
sudo apt purge -y firefox firefox-locale-* 'libreoffice*' 2>/dev/null || true
sudo apt autoremove -y 2>/dev/null || true

# Configura repositório oficial do Google Chrome caso não instalado
if ! command -v google-chrome >/dev/null 2>&1; then
    log_msg "INFO" "Configurando repositório e instalando Google Chrome..."
    wget -q -O "$WORK_TMP/google-chrome.deb" https://dl.google.com/linux/direct/google-chrome-stable_current_amd64.deb
    sudo apt install -y "$WORK_TMP/google-chrome.deb" || sudo dpkg -i "$WORK_TMP/google-chrome.deb" || true
    rm -f "$WORK_TMP/google-chrome.deb"
fi

# Configura repositório oficial do Brave Browser caso não instalado
if ! command -v brave-browser >/dev/null 2>&1; then
    log_msg "INFO" "Configurando repositório oficial e instalando Brave Browser..."
    sudo curl -fsSLo /usr/share/keyrings/brave-browser-archive-keyring.gpg https://brave-browser-apt-release.s3.brave.com/brave-browser-archive-keyring.gpg
    echo "deb [signed-by=/usr/share/keyrings/brave-browser-archive-keyring.gpg] https://brave-browser-apt-release.s3.brave.com/ stable main" | sudo tee /etc/apt/sources.list.d/brave-browser-release.list > /dev/null
    sudo apt update
    sudo apt install -y brave-browser
fi

# 3. Configuração do Flathub e Instalação de Flatpaks
log_msg "INFO" "Configurando Flathub e instalando Flatpaks..."
flatpak remote-add --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
flatpak install -y --system flathub \
    org.mozilla.firefox \
    org.libreoffice.LibreOffice \
    com.dropbox.Client \
    org.onlyoffice.desktopeditors \
    org.jellyfin.JellyfinDesktop \
    org.gimp.GIMP \
    org.telegram.desktop \
    com.rtosta.zapzap \
    org.localsend.localsend_app \
    org.gnome.Loupe \
    com.interversehq.qView \
    com.nextcloud.desktopclient.nextcloud \
    com.github.tchx84.Flatseal \
    org.gnome.Calculator \
    io.github.cosmic_utils.camera \
    dev.edfloreshz.CosmicTweaks \
    com.rcloneui.RcloneUI \
    io.github.seadve.Kooha \
    org.videolan.VLC \
    com.bitwarden.desktop

# 2.0 Pré-estruturação do diretório de dados do Nextcloud
NC_SYNC_FOLDER="${NEXTCLOUD_SYNC_DIR:-$REAL_HOME/Nextcloud}"
log_msg "INFO" "Garantindo diretório local de sincronização do Nextcloud em: $NC_SYNC_FOLDER..."
mkdir -p "$NC_SYNC_FOLDER"
chown -R "$REAL_USER:$REAL_USER" "$NC_SYNC_FOLDER" 2>/dev/null || true

NC_FLATPAK_CONFIG_DIR="$REAL_HOME/.var/app/com.nextcloud.desktopclient.nextcloud/config/Nextcloud"
mkdir -p "$NC_FLATPAK_CONFIG_DIR"
chown -R "$REAL_USER:$REAL_USER" "$REAL_HOME/.var/app/com.nextcloud.desktopclient.nextcloud" 2>/dev/null || true

# 2.1 Customização PhotoGIMP (Diolinux/PhotoGIMP) para GIMP Flatpak
log_msg "INFO" "Configurando patch do PhotoGIMP para interface e atalhos estilo Photoshop..."
GIMP_FLATPAK_CONFIG="$REAL_HOME/.var/app/org.gimp.GIMP/config/GIMP"
mkdir -p "$GIMP_FLATPAK_CONFIG"

PHOTOGIMP_TMP="$WORK_TMP/photogimp_download"
mkdir -p "$PHOTOGIMP_TMP"

log_msg "INFO" "Baixando arquivos do PhotoGIMP..."
if wget -qO "$PHOTOGIMP_TMP/photogimp.zip" "https://github.com/Diolinux/PhotoGIMP/archive/refs/heads/master.zip"; then
    unzip -qo "$PHOTOGIMP_TMP/photogimp.zip" -d "$PHOTOGIMP_TMP"
    EXTRACTED_DIR="$PHOTOGIMP_TMP/PhotoGIMP-master"

    # Copia configurações para 3.2, 3.0 e 2.10 tanto em ~/.config/GIMP quanto na sandbox ~/.var/app/...
    GIMP_CONFIG_TARGETS=(
        "$REAL_HOME/.config/GIMP"
        "$GIMP_FLATPAK_CONFIG"
    )

    if [ -d "$EXTRACTED_DIR/.config/GIMP/3.0" ]; then
        for target_base in "${GIMP_CONFIG_TARGETS[@]}"; do
            for v in "3.2" "3.0" "2.10"; do
                mkdir -p "$target_base/$v"
                cp -rf "$EXTRACTED_DIR/.config/GIMP/3.0/"* "$target_base/$v/" 2>/dev/null || true
                if [ -f "$target_base/$v/gimprc" ]; then
                    grep -q "toolbox-groups" "$target_base/$v/gimprc" || echo '(toolbox-groups no)' >> "$target_base/$v/gimprc"
                    grep -q "icon-theme" "$target_base/$v/gimprc" || echo '(icon-theme "Default")' >> "$target_base/$v/gimprc"
                fi
            done
        done
    fi

    # Ícones e lançador customizado (.desktop)
    if [ -d "$EXTRACTED_DIR/.local/share" ]; then
        mkdir -p "$REAL_HOME/.local/share"
        cp -rn "$EXTRACTED_DIR/.local/share/"* "$REAL_HOME/.local/share/" 2>/dev/null || true
    fi

    chown -R "$REAL_USER:$REAL_USER" "$REAL_HOME/.config/GIMP" "$GIMP_FLATPAK_CONFIG" "$REAL_HOME/.local/share" 2>/dev/null || true
    log_msg "SUCCESS" "PhotoGIMP aplicado com sucesso no perfil do GIMP."
else
    log_msg "WARN" "Falha ao baixar o patch PhotoGIMP. Mantendo instalação padrão do GIMP."
fi
rm -rf "$PHOTOGIMP_TMP"

# 2.2 Apps2Samsung (Instalador Tizen para Samsung Smart TV)
log_msg "INFO" "Configurando Apps2Samsung para gerenciamento de apps na TV Samsung..."
if ! command -v apps2samsung >/dev/null 2>&1 && [ ! -f /usr/local/bin/apps2samsung ] && [ ! -f /usr/bin/apps2samsung ]; then
    APPS2SAMS_URL=$(curl -sL https://api.github.com/repos/Apps2Samsung/Apps2Samsung/releases/latest | jq -r '.assets[] | select(.name | endswith("linux-x64.deb")) | .browser_download_url' | head -n 1)
    if [ -n "$APPS2SAMS_URL" ] && [ "$APPS2SAMS_URL" != "null" ]; then
        log_msg "INFO" "Baixando Apps2Samsung: $APPS2SAMS_URL..."
        wget -qO "$WORK_TMP/apps2samsung.deb" "$APPS2SAMS_URL"
        sudo apt install -y "$WORK_TMP/apps2samsung.deb" || sudo dpkg -i "$WORK_TMP/apps2samsung.deb" || true
        rm -f "$WORK_TMP/apps2samsung.deb"
        log_msg "SUCCESS" "Apps2Samsung instalado com sucesso."
    else
        log_msg "WARN" "Não foi possível obter o release do Apps2Samsung via GitHub API."
    fi
fi

# 3. Espanso (Wayland Edition) e bibliotecas wxWidgets 3.0 no Ubuntu/Pop!_OS 24.04 (noble)
log_msg "INFO" "Baixando e instalando Espanso (Wayland)..."
wget -qO "$WORK_TMP/espanso.deb" https://github.com/espanso/espanso/releases/download/v2.4.1/espanso-debian-wayland-amd64.deb
sudo apt install -y "$WORK_TMP/espanso.deb"

sudo mkdir -p /usr/local/lib/espanso
if [ ! -f /usr/local/lib/espanso/libwx_gtk3u_core-3.0.so.0 ]; then
    WX_MIRROR="https://mirrors.kernel.org/ubuntu/pool/universe/w/wxwidgets3.0"
    wget -qO "$WORK_TMP/libwxbase3.0.deb" "$WX_MIRROR/libwxbase3.0-0v5_3.0.5.1+dfsg-4_amd64.deb" || true
    wget -qO "$WORK_TMP/libwxgtk3.0.deb" "$WX_MIRROR/libwxgtk3.0-gtk3-0v5_3.0.5.1+dfsg-4_amd64.deb" || true
    if [ -s "$WORK_TMP/libwxbase3.0.deb" ] && [ -s "$WORK_TMP/libwxgtk3.0.deb" ] && \
       dpkg-deb --info "$WORK_TMP/libwxbase3.0.deb" >/dev/null 2>&1 && \
       dpkg-deb --info "$WORK_TMP/libwxgtk3.0.deb" >/dev/null 2>&1; then
        mkdir -p "$WORK_TMP/wx_extract"
        dpkg-deb -x "$WORK_TMP/libwxbase3.0.deb" "$WORK_TMP/wx_extract"
        dpkg-deb -x "$WORK_TMP/libwxgtk3.0.deb" "$WORK_TMP/wx_extract"
        sudo cp -rn "$WORK_TMP/wx_extract/usr/lib/x86_64-linux-gnu/"* /usr/local/lib/espanso/
        rm -rf "$WORK_TMP/wx_extract" "$WORK_TMP"/libwx*.deb
    fi
fi
if [ -f /usr/lib/x86_64-linux-gnu/libtiff.so.6 ]; then
    sudo ln -sf /usr/lib/x86_64-linux-gnu/libtiff.so.6 /usr/lib/x86_64-linux-gnu/libtiff.so.5
    sudo ln -sf /usr/lib/x86_64-linux-gnu/libtiff.so.6 /usr/local/lib/espanso/libtiff.so.5 2>/dev/null || true
fi
echo "/usr/local/lib/espanso" | sudo tee /etc/ld.so.conf.d/espanso.conf > /dev/null
sudo ldconfig 2>/dev/null || true

# Instala dependências Python e utilitários de Clipboard/GUI para automações e Tray Indicator
sudo apt install -y python3-tk python3-pyperclip python3-pip python3-yaml wl-clipboard xclip gir1.2-ayatanaappindicator3-0.1

# Permite acesso evdev com capabilities
ESPANSO_BIN=$(which espanso || true)
if [ -n "$ESPANSO_BIN" ]; then
    sudo setcap "cap_dac_override+p" "$ESPANSO_BIN" 2>/dev/null || true
fi

ESPANSO_CONFIG_DIR="$REAL_HOME/.config/espanso"
ESPANSO_REPO_URL="${ESPANSO_REPO_URL:-https://github.com/rezendepauloh/espanso-automacoes-sti.git}"

log_msg "INFO" "Sincronizando repositório de automações do Espanso (espanso-automacoes-sti)..."
if [ ! -d "$ESPANSO_CONFIG_DIR/.git" ]; then
    rm -rf "$ESPANSO_CONFIG_DIR"
    git clone "$ESPANSO_REPO_URL" "$ESPANSO_CONFIG_DIR"
else
    git -C "$ESPANSO_CONFIG_DIR" pull --rebase 2>/dev/null || true
fi

# Configuração global para Pop!_OS Wayland
cat << 'EOF' > "$ESPANSO_CONFIG_DIR/config/default.yml"
# ==============================================================================
# CONFIGURAÇÕES GLOBAIS DO ESPANSO (Pop!_OS / COSMIC Desktop / Wayland)
# ==============================================================================

backend: EVDEV
show_icon: false
show_notifications: true

keyboard_layout:
  layout: "us"
  variant: "intl"

toggle_key: LEFT_ALT
clipboard_threshold: 0
search_shortcut: CTRL+ALT+SPACE
undo_backspace: true
restore_clipboard: true
EOF

# Ajusta caminhos do Windows para Linux nos arquivos de match
python3 - "$ESPANSO_CONFIG_DIR/match" << 'PYEOF' 2>/dev/null || true
import os, sys, glob
match_dir = sys.argv[1]
for yml in glob.glob(os.path.join(match_dir, '*.yml')):
    with open(yml, 'r', encoding='utf-8') as f:
        content = f.read()
    content = content.replace('%CONFIG%\\\\', '$CONFIG/').replace('%CONFIG%\\', '$CONFIG/').replace('\\\\', '/')
    content = content.replace('- python\n', '- python3\n')
    with open(yml, 'w', encoding='utf-8') as f:
        f.write(content)
PYEOF

# Instala/Atualiza o executor nativo de formulários no Linux a partir de scripts/daemons/form_runner.py
mkdir -p "$ESPANSO_CONFIG_DIR/scripts/lib"
cp -f "$SCRIPT_DIR/daemons/form_runner.py" "$ESPANSO_CONFIG_DIR/scripts/lib/form_runner.py"
chmod +x "$ESPANSO_CONFIG_DIR/scripts/lib/form_runner.py"

# Atualiza utils.py para suportar uinput e lazy loading de spacy
python3 - "$ESPANSO_CONFIG_DIR/scripts/lib/utils.py" << 'PYEOF' 2>/dev/null || true
import os, sys
utils_path = sys.argv[1]
if os.path.exists(utils_path):
    with open(utils_path, 'r', encoding='utf-8') as f:
        code = f.read()
    code = code.replace('import spacy\n', '')
    if 'def paste_text():' in code:
        code = code.replace("def paste_text():\n    os.system('powershell -NoProfile", "def paste_text():\n    if sys.platform.startswith(\"win\"): return\n    # Linux paste\n    os.system('#'")
    if 'run_gui_form' not in code:
        code = code.replace('if not os.path.exists(edf_path):', 'if not os.path.exists(edf_path):\n        from lib.form_runner import run_gui_form\n        return run_gui_form(form_config_to_run)')
    with open(utils_path, 'w', encoding='utf-8') as f:
        f.write(code)
PYEOF

chown -R "$REAL_USER:$REAL_USER" "$ESPANSO_CONFIG_DIR" 2>/dev/null || true

# Registra e inicia o serviço do Espanso e o Indicador de Tray no usuário
mkdir -p "$REAL_HOME/.local/bin" "$REAL_HOME/.config/systemd/user"
cp -f "$SCRIPT_DIR/daemons/espanso-indicator.py" "$REAL_HOME/.local/bin/espanso-indicator.py"
chmod +x "$REAL_HOME/.local/bin/espanso-indicator.py"
chown "$REAL_USER:$REAL_USER" "$REAL_HOME/.local/bin/espanso-indicator.py"

cp -f "$SCRIPT_DIR/../config/systemd/user/espanso-indicator.service" "$REAL_HOME/.config/systemd/user/" 2>/dev/null || true
chown -R "$REAL_USER:$REAL_USER" "$REAL_HOME/.config/systemd" 2>/dev/null || true

if [ "$(id -u)" -eq 0 ] && [ -n "$SUDO_USER" ]; then
    sudo -u "$REAL_USER" espanso service register 2>/dev/null || true
    sudo -u "$REAL_USER" espanso start 2>/dev/null || true
    sudo -u "$REAL_USER" systemctl --user daemon-reload 2>/dev/null || true
    sudo -u "$REAL_USER" systemctl --user enable --now espanso-indicator.service 2>/dev/null || true
else
    espanso service register 2>/dev/null || true
    espanso start 2>/dev/null || true
    systemctl --user daemon-reload 2>/dev/null || true
    systemctl --user enable --now espanso-indicator.service 2>/dev/null || true
fi

# 4. Kando (Menu Circular / Pie Menu)
log_msg "INFO" "Baixando e instalando Kando (Pie Menu)..."
KANDO_URL=$(curl -s https://api.github.com/repos/kando-menu/kando/releases/latest | jq -r '.assets[] | select(.name | endswith("amd64.deb")) | .browser_download_url')
wget -qO "$WORK_TMP/kando.deb" "$KANDO_URL"
sudo apt install -y "$WORK_TMP/kando.deb"

# Wrapper de compatibilidade do Kando para COSMIC Desktop / Wayland (XWayland)
cat << 'EOF' | sudo tee /usr/local/bin/kando > /dev/null
#!/bin/bash
export XDG_SESSION_TYPE=x11
export GDK_BACKEND=x11
exec /usr/lib/kando/kando "$@"
EOF
sudo chmod +x /usr/local/bin/kando
mkdir -p "$REAL_HOME/.local/bin"
cp -f /usr/local/bin/kando "$REAL_HOME/.local/bin/kando"
chmod +x "$REAL_HOME/.local/bin/kando"
chown "$REAL_USER:$REAL_USER" "$REAL_HOME/.local/bin/kando"

if [ -f /usr/share/applications/menu.kando.Kando.desktop ]; then
    sudo sed -i 's|^Exec=.*|Exec=/usr/local/bin/kando %U|' /usr/share/applications/menu.kando.Kando.desktop
    sudo update-desktop-database /usr/share/applications 2>/dev/null || true
fi

# 5. Espanso Dynamic Forms (EDF) e assistente chamar_espanso_acao
log_msg "INFO" "Instalando Espanso Dynamic Forms (EDF) e assistente de workflow..."
EDF_URL="https://github.com/lumetrium/espanso-dynamic-forms/releases/download/v1.6.13/Espanso-Dynamic-Forms-Linux.deb"
wget -qO "$WORK_TMP/edf.deb" "$EDF_URL" || true
if [ -f "$WORK_TMP/edf.deb" ]; then
    EDF_OPT_DIR="$REAL_HOME/.local/opt/espanso-dynamic-forms"
    mkdir -p "$EDF_OPT_DIR"
    dpkg-deb -x "$WORK_TMP/edf.deb" "$WORK_TMP/edf_extracted" || true
    if [ -d "$WORK_TMP/edf_extracted/opt/espanso-dynamic-forms" ]; then
        cp -rn "$WORK_TMP/edf_extracted/opt/espanso-dynamic-forms/"* "$EDF_OPT_DIR/" 2>/dev/null || true
        # Renomeia binário original para edf-bin se necessário
        if [ -f "$EDF_OPT_DIR/edf" ] && [ ! -f "$EDF_OPT_DIR/edf-bin" ]; then
            mv "$EDF_OPT_DIR/edf" "$EDF_OPT_DIR/edf-bin"
        fi
        chmod +x "$EDF_OPT_DIR/edf-bin" 2>/dev/null || true
        cat << 'EOF' > "$REAL_HOME/.local/bin/edf"
#!/bin/bash
unset ELECTRON_RUN_AS_NODE
export ELECTRON_OZONE_PLATFORM_HINT=auto
exec "$HOME/.local/opt/espanso-dynamic-forms/edf-bin" "$@"
EOF
        chmod +x "$REAL_HOME/.local/bin/edf"
        chown -R "$REAL_USER:$REAL_USER" "$EDF_OPT_DIR" "$REAL_HOME/.local/bin/edf" 2>/dev/null || true
    fi
    rm -rf "$WORK_TMP/edf_extracted" "$WORK_TMP/edf.deb"
fi

# Assistente centralizado para acionamento das ações do Espanso via Kando Pie Menu
cat << 'EOF' > "$REAL_HOME/.local/bin/chamar_espanso_acao"
#!/bin/bash
# ==============================================================================
# Executa ação de formulário do Espanso, copia o resultado para a área de transferência
# e restaura o foco da aplicação chamadora para colar via COSMIC Wayland
# ==============================================================================
umask 077
ACAO="$1"
CONFIG_DIR="$HOME/.config/espanso"
LOG_DIR="${XDG_RUNTIME_DIR:-$HOME/.cache}"
mkdir -p "$LOG_DIR" 2>/dev/null || true
LOG_FILE="$LOG_DIR/chamar_espanso_acao.log"

run_and_paste() {
    local SCRIPT="$1"
    local ARGS=("${@:2}")
    
    echo "[$(date '+%Y-%m-%d %H:%M:%S')] Início do acionamento: $SCRIPT ($ACAO)..." >> "$LOG_FILE"
    
    export DISPLAY="${DISPLAY:-:1}"
    export WAYLAND_DISPLAY="${WAYLAND_DISPLAY:-wayland-1}"
    export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
    
    # 1. Salva a janela que estava com o foco ativo antes de abrir o formulário
    TARGET_APP=""
    TARGET_TITLE=""
    if command -v kando-cosmic-helper >/dev/null 2>&1; then
        FOCUSED_RAW=$(kando-cosmic-helper focused 2>/dev/null || true)
        if [ -n "$FOCUSED_RAW" ]; then
            TARGET_APP=$(echo "$FOCUSED_RAW" | awk -F'\t' '{print $1}' | tr -d '"')
            TARGET_TITLE=$(echo "$FOCUSED_RAW" | awk -F'\t' '{print $2}' | tr -d '"')
            echo "[$(date '+%Y-%m-%d %H:%M:%S')] Janela ativa detectada: app='$TARGET_APP'" >> "$LOG_FILE"
        fi
    fi
    
    # 2. Executa o script gerador (abre o formulário GTK3)
    OUTPUT=$(python3 "$CONFIG_DIR/scripts/python/$SCRIPT" "${ARGS[@]}" 2>> "$LOG_FILE")
    EXIT_CODE=$?
    
    if [ $EXIT_CODE -eq 0 ] && [ -n "$OUTPUT" ]; then
        echo "[$(date '+%Y-%m-%d %H:%M:%S')] Saída gerada (${#OUTPUT} caracteres). Enviando para clipboard..." >> "$LOG_FILE"
        PLAIN_TEXT=$(echo "$OUTPUT" | sed -e 's/<[^>]*>//g')
        
        # 3. Alimenta o CopyQ
        if command -v copyq >/dev/null 2>&1; then
            copyq add "$PLAIN_TEXT" 2>/dev/null || true
            copyq write text/html "$OUTPUT" text/plain "$PLAIN_TEXT" 2>/dev/null || true
            copyq select 0 2>/dev/null || true
        fi
        
        # 4. Alimenta o clipboard do Wayland nativo
        if command -v wl-copy >/dev/null 2>&1; then
            echo -n "$PLAIN_TEXT" | wl-copy --type text/plain 2>/dev/null || true
            echo -n "$OUTPUT" | wl-copy --type text/html 2>/dev/null || true
        fi
        
        # 5. Restaura o foco na aplicação original e injeta Ctrl+V (sem interpolação de código!)
        python3 - "$TARGET_APP" "$TARGET_TITLE" << 'PYEOF' 2>> "$LOG_FILE" || true
import sys, time, subprocess, evdev
from evdev import ecodes, UInput

target_app = sys.argv[1] if len(sys.argv) > 1 else ""
target_title = sys.argv[2] if len(sys.argv) > 2 else ""

if target_app:
    try:
        subprocess.run(['kando-cosmic-helper', 'focus', target_app, target_title], check=False, timeout=1)
    except Exception:
        pass

time.sleep(0.3)

# X11 keycodes esperados pelo kando-cosmic-helper:
# 37 = Control_L, 55 = v
simulated = False
try:
    res = subprocess.run(['kando-cosmic-helper', 'keys', '37:down:30', '55:down:30', '55:up:30', '37:up:30'], capture_output=True, timeout=1)
    if res.returncode == 0:
        simulated = True
except Exception:
    pass

if not simulated:
    try:
        cap = {ecodes.EV_KEY: [ecodes.KEY_LEFTCTRL, ecodes.KEY_V]}
        ui = UInput(cap, name='Virtual-Paste-Emitter')
        time.sleep(0.05)
        ui.write(ecodes.EV_KEY, ecodes.KEY_LEFTCTRL, 1)
        ui.write(ecodes.EV_KEY, ecodes.KEY_V, 1)
        ui.syn()
        time.sleep(0.04)
        ui.write(ecodes.EV_KEY, ecodes.KEY_V, 0)
        ui.write(ecodes.EV_KEY, ecodes.KEY_LEFTCTRL, 0)
        ui.syn()
        ui.close()
    except Exception:
        pass
PYEOF
        echo "[$(date '+%Y-%m-%d %H:%M:%S')] Injeção de colagem concluída com sucesso." >> "$LOG_FILE"

    else
        echo "[$(date '+%Y-%m-%d %H:%M:%S')] Ação cancelada ou sem saída (código: $EXIT_CODE)." >> "$LOG_FILE"
    fi
}

case "$ACAO" in
    transporte_material)
        run_and_paste "transporte_material.py"
        ;;
    transporte_urbano)
        run_and_paste "transporte_urbano.py"
        ;;
    devolucao_chamado)
        run_and_paste "devolucao_chamado.py"
        ;;
    diaria_viagem)
        run_and_paste "diaria_viagem.py"
        ;;
    transporte_viagem)
        run_and_paste "transporte_viagem.py"
        ;;
    ola)
        run_and_paste "dispatcher.py"
        ;;
    celular)
        run_and_paste "celular.py"
        ;;
    ia_arrumar)
        python3 "$CONFIG_DIR/scripts/python/ia_arrumar.py" --kando --update-clipboard --paste
        ;;
    minuscula)
        python3 -c "
import subprocess
try:
    text = subprocess.check_output(['copyq', 'read', '0'], text=True)
    subprocess.run(['copyq', 'write', 'text/plain', text.lower()])
    subprocess.run(['copyq', 'paste'])
except Exception:
    pass
"
        ;;
    maiuscula)
        python3 -c "
import subprocess
try:
    text = subprocess.check_output(['copyq', 'read', '0'], text=True)
    subprocess.run(['copyq', 'write', 'text/plain', text.upper()])
    subprocess.run(['copyq', 'paste'])
except Exception:
    pass
"
        ;;
    *)
        echo "Ação desconhecida: $ACAO" >> "$LOG_FILE"
        exit 1
        ;;
esac
EOF
chmod +x "$REAL_HOME/.local/bin/chamar_espanso_acao"
chown "$REAL_USER:$REAL_USER" "$REAL_HOME/.local/bin/chamar_espanso_acao" 2>/dev/null || true

# 6. Balena Etcher (Gravador de Imagens / Pendrive Bootável)
log_msg "INFO" "Baixando e instalando Balena Etcher..."
ETCHER_URL=$(curl -sL https://api.github.com/repos/balena-io/etcher/releases/latest | jq -r '.assets[] | select(.name | endswith("amd64.deb")) | .browser_download_url' | head -n 1)
if [ -n "$ETCHER_URL" ] && [ "$ETCHER_URL" != "null" ]; then
    wget -qO "$WORK_TMP/balena-etcher.deb" "$ETCHER_URL"
    sudo apt install -y "$WORK_TMP/balena-etcher.deb"
    rm -f "$WORK_TMP/balena-etcher.deb"
else
    log_msg "WARN" "Não foi possível obter o link do deb do Balena Etcher via API do GitHub. Tentando repositório ou ignorando..."
fi

# 7. TExplorer (Gerenciador de Arquivos GPU-accelerated em Rust/GPUI com patches COSMIC Wayland + SMB GVFS)
log_msg "INFO" "Instalando e configurando TExplorer..."
if [ -x "$BASE_DIR/util/texplorer/install_texplorer.sh" ]; then
    "$BASE_DIR/util/texplorer/install_texplorer.sh" || log_msg "WARN" "Falha ao instalar TExplorer via util/texplorer/install_texplorer.sh."
else
    log_msg "WARN" "Utilitário util/texplorer/install_texplorer.sh não encontrado."
fi

# Limpeza
rm -rf "$WORK_TMP"

set_flag "$FLAG_NAME"
log_msg "SUCCESS" "Softwares de workflow instalados e configurados com sucesso."
