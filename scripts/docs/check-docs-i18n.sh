#!/usr/bin/env bash
# ==============================================================================
# scripts/docs/check-docs-i18n.sh
# Valida a paridade bilíngue (Inglês padrão + Português .pt-BR.md) da
# documentação em README.md e Docs/**/*.md.
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"
DOCS_DIR="$ROOT_DIR/Docs"

ERRORS=0

check_pair() {
    local en_file="$1"
    local pt_file="${en_file%.md}.pt-BR.md"
    local rel_en="${en_file#"$ROOT_DIR/"}"
    local rel_pt="${pt_file#"$ROOT_DIR/"}"

    if [[ ! -f "$pt_file" ]]; then
        echo "[FAIL] Missing PT-BR translation for: $rel_en (expected $rel_pt)"
        ERRORS=$((ERRORS + 1))
        return
    fi

    local en_base
    local pt_base
    en_base="$(basename "$en_file")"
    pt_base="$(basename "$pt_file")"

    if ! head -n 5 "$en_file" | grep -Fq "($pt_base)"; then
        echo "[FAIL] Missing PT-BR language switcher link ($pt_base) in top of: $rel_en"
        ERRORS=$((ERRORS + 1))
    fi

    if ! head -n 5 "$pt_file" | grep -Fq "($en_base)"; then
        echo "[FAIL] Missing EN language switcher link ($en_base) in top of: $rel_pt"
        ERRORS=$((ERRORS + 1))
    fi
}

check_orphan_pt() {
    local pt_file="$1"
    local en_file="${pt_file%.pt-BR.md}.md"
    local rel_pt="${pt_file#"$ROOT_DIR/"}"
    local rel_en="${en_file#"$ROOT_DIR/"}"

    if [[ ! -f "$en_file" ]]; then
        echo "[FAIL] Orphan PT-BR file without English counterpart: $rel_pt (expected $rel_en)"
        ERRORS=$((ERRORS + 1))
    fi
}

# 1. Root README.md <-> README.pt-BR.md
if [[ -f "$ROOT_DIR/README.md" ]]; then
    check_pair "$ROOT_DIR/README.md"
else
    echo "[FAIL] Missing root README.md"
    ERRORS=$((ERRORS + 1))
fi

if [[ -f "$ROOT_DIR/README.pt-BR.md" ]]; then
    check_orphan_pt "$ROOT_DIR/README.pt-BR.md"
fi

# 2. Docs/**/*.md <-> Docs/**/*.pt-BR.md
if [[ -d "$DOCS_DIR" ]]; then
    while IFS= read -r -d '' md_file; do
        if [[ "$md_file" == *.pt-BR.md ]]; then
            check_orphan_pt "$md_file"
        else
            check_pair "$md_file"
        fi
    done < <(find "$DOCS_DIR" -type f -name '*.md' -print0 | sort -z)
else
    echo "[FAIL] Missing Docs/ directory"
    ERRORS=$((ERRORS + 1))
fi

if [[ "$ERRORS" -gt 0 ]]; then
    echo ""
    echo "❌ Bilingual documentation check failed with $ERRORS error(s)."
    exit 1
fi

echo "✅ Bilingual documentation check passed (all EN and PT-BR pairs are in sync)."
exit 0
