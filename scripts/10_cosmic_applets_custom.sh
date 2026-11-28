#!/bin/bash
# ==============================================================================
# Módulo 10: Miniaplicativos Customizados do COSMIC (Mídia na Dock, Sysmon & Status Hub)
# Instala Now Playing (Dock), Sysmon (Monitor do Sistema), Status Hub, Weather, YapCap e Drives
# ==============================================================================

set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/00_comum.sh"

FLAG_NAME="COSMIC_APPLETS_CUSTOM"

if check_flag "$FLAG_NAME" "$@"; then
    log_msg "INFO" "⏭️  Miniaplicativos customizados do COSMIC já instalados. Pulando..."
    exit 0
fi

log_msg "HEADER" "10. MINIAPLICATIVOS DO COSMIC (CONTROLE DE MÍDIA & MONITOR DO SISTEMA)"

# ------------------------------------------------------------------------------
# 1. Miniaplicativo de Mídia (Dock - Now Playing / com.github.DiegoMMR.CosmicExtAppletNowPlaying)
# ------------------------------------------------------------------------------
log_msg "INFO" "Verificando miniaplicativo de controle de mídia Now Playing..."

APPLET_ID="com.github.DiegoMMR.CosmicExtAppletNowPlaying"

# Adiciona o repositório cosmic flatpak para o usuário caso ainda não exista
if ! sudo -u "$REAL_USER" flatpak remotes --user | grep -q "^cosmic"; then
    log_msg "INFO" "Adicionando repositório de applets COSMIC no Flatpak do usuário..."
    sudo -u "$REAL_USER" flatpak remote-add --user --if-not-exists cosmic https://apt.pop-os.org/cosmic/
fi

if ! sudo -u "$REAL_USER" flatpak list --user | grep -q "$APPLET_ID"; then
    log_msg "INFO" "Instalando applet Now Playing ($APPLET_ID) via Flatpak..."
    sudo -u "$REAL_USER" flatpak install -y --user cosmic "$APPLET_ID"
    log_msg "SUCCESS" "Miniaplicativo Now Playing instalado com sucesso."
else
    log_msg "INFO" "Miniaplicativo Now Playing já instalado no Flatpak."
fi

# ------------------------------------------------------------------------------
# 2. Miniaplicativos do Painel Superior (Sysmon, Weather, YapCap, Drives, Status Hub)
# ------------------------------------------------------------------------------
log_msg "INFO" "Verificando dependências de sensores e miniaplicativos do Painel COSMIC..."

sudo apt install -y lm-sensors sysstat

# Garante os applets adicionais do COSMIC via Flatpak (Sysmon, Weather, YapCap, Drives, Status Hub)
EXTRA_APPLETS=(
    "io.github.leonardo_panseri.cosmic-ext-applet-sysmon"
    "io.github.cosmic_utils.weather-applet"
    "io.github.TopiCsarno.YapCap"
    "dev.cappsy.CosmicExtAppletDrives"
    "io.github.marcelogomes90.cosmic-ext-applet-status-hub"
)

for applet in "${EXTRA_APPLETS[@]}"; do
    if ! sudo -u "$REAL_USER" flatpak list --user | grep -q "$applet"; then
        log_msg "INFO" "Instalando applet $applet via Flatpak (cosmic)..."
        sudo -u "$REAL_USER" flatpak install -y --user cosmic "$applet" || log_msg "WARN" "Não foi possível instalar $applet automaticamente."
    else
        log_msg "INFO" "Applet $applet já instalado no Flatpak."
    fi
done

# Permissões de ícones para o Status Hub (enxergar Google Drive, Espanso, OneDrive, MEGA e RustDesk)
sudo -u "$REAL_USER" flatpak override --user \
    --filesystem=xdg-data/icons:ro \
    --filesystem=xdg-run/tray-icon:ro \
    io.github.marcelogomes90.cosmic-ext-applet-status-hub || true

if [ -f /usr/share/pixmaps/espanso.png ]; then
    mkdir -p "$REAL_HOME/.local/share/icons/hicolor/48x48/apps"
    cp -f /usr/share/pixmaps/espanso.png "$REAL_HOME/.local/share/icons/hicolor/48x48/apps/espanso.png"
    chown -R "$REAL_USER:$REAL_USER" "$REAL_HOME/.local/share/icons"
fi

# ------------------------------------------------------------------------------
# 3. Registro dos Applets no Painel Superior e na Dock do COSMIC
# ------------------------------------------------------------------------------
log_msg "INFO" "Posicionando applets no Painel Superior (Wings e Centro) e na Dock..."

mkdir -p "$REAL_HOME/.config/cosmic/com.system76.CosmicPanel.Panel/v1"
mkdir -p "$REAL_HOME/.config/cosmic/com.system76.CosmicPanel.Dock/v1"

# Painel Superior - Centro: Relógio e Clima
cat << 'INNER_EOF' > "$REAL_HOME/.config/cosmic/com.system76.CosmicPanel.Panel/v1/plugins_center"
Some([
    "com.system76.CosmicAppletTime",
    "io.github.cosmic_utils.weather-applet",
])
INNER_EOF

# Painel Superior - Wings: Workspaces/AppButton na esquerda e indicadores/utilitários na direita
cat << 'INNER_EOF' > "$REAL_HOME/.config/cosmic/com.system76.CosmicPanel.Panel/v1/plugins_wings"
Some(([
    "com.system76.CosmicPanelWorkspacesButton",
    "com.system76.CosmicPanelAppButton",
], [
    "io.github.TopiCsarno.YapCap",
    "io.github.leonardo_panseri.cosmic-ext-applet-sysmon",
    "com.system76.CosmicAppletInputSources",
    "io.github.marcelogomes90.cosmic-ext-applet-status-hub",
    "com.system76.CosmicAppletA11y",
    "com.system76.CosmicAppletTiling",
    "com.system76.CosmicAppletAudio",
    "com.system76.CosmicAppletBluetooth",
    "com.system76.CosmicAppletNetwork",
    "com.system76.CosmicAppletNotifications",
    "dev.cappsy.CosmicExtAppletDrives",
    "com.system76.CosmicAppletPower",
]))
INNER_EOF

# Dock: Controle de Mídia Now Playing no canto inferior esquerdo
cat << 'INNER_EOF' > "$REAL_HOME/.config/cosmic/com.system76.CosmicPanel.Dock/v1/plugins_wings"
Some(([
    "com.github.DiegoMMR.CosmicExtAppletNowPlaying",
], [
    "com.system76.CosmicAppletTiling",
    "com.system76.CosmicAppletTime",
    "com.system76.CosmicAppletNotifications",
    "com.system76.CosmicAppletPower",
]))
INNER_EOF

chown -R "$REAL_USER:$REAL_USER" "$REAL_HOME/.config/cosmic"
sudo update-desktop-database /usr/share/applications 2>/dev/null || true
pkill -f "cosmic-panel" 2>/dev/null || true

set_flag "$FLAG_NAME"
log_msg "SUCCESS" "Miniaplicativos customizados do COSMIC configurados e ativos no painel e dock."
