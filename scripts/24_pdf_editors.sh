#!/bin/bash
# ==============================================================================
# Módulo 24: Editores e Leitores de PDF (Okular Flatpak)
# ==============================================================================

set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/00_comum.sh"

FLAG_NAME="PDF_EDITORS_OKULAR_MASTER"

if check_flag "$FLAG_NAME" "$@"; then
    log_msg "INFO" "⏭️  Módulo de editores de PDF já processado. Pulando..."
    exit 0
fi

log_msg "HEADER" "24. EDITORES E LEITORES DE PDF (OKULAR FLATPAK)"
log_msg "INFO" "Master PDF Editor 5 foi substituído pelo PDFCraft; mantendo Okular (Flatpak) para leitura técnica e extração/cópia de tabelas em PDFs."

if sudo -u "$REAL_USER" flatpak info org.kde.okular >/dev/null 2>&1 || flatpak info org.kde.okular >/dev/null 2>&1; then
    log_msg "INFO" "Okular (org.kde.okular) já está instalado via Flatpak."
else
    log_msg "INFO" "Instalando Okular (org.kde.okular) via Flatpak (--user)..."
    sudo -u "$REAL_USER" flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
    sudo -u "$REAL_USER" flatpak install -y --user flathub org.kde.okular \
        || flatpak install -y --system flathub org.kde.okular
fi

set_flag "$FLAG_NAME"
log_msg "SUCCESS" "Módulo 24 concluído."
