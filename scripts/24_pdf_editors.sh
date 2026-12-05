#!/bin/bash
# ==============================================================================
# Módulo 24: Editores Profissionais de PDF (Substituído pelo PDFCraft)
# ==============================================================================

set -e
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/00_comum.sh"

FLAG_NAME="PDF_EDITORS_OKULAR_MASTER"

if check_flag "$FLAG_NAME" "$@"; then
    log_msg "INFO" "⏭️  Módulo de editores de PDF já processado. Pulando..."
    exit 0
fi

log_msg "HEADER" "24. EDITORES DE PDF (PDFCRAFT)"
log_msg "INFO" "Okular e Master PDF Editor 5 foram removidos do provisionamento (substituídos pelo PDFCraft)."

set_flag "$FLAG_NAME"
log_msg "SUCCESS" "Módulo 24 concluído."
