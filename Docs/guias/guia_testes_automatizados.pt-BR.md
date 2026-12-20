🌐 **Idioma / Language:** [English](guia_testes_automatizados.md) | **Português (PT-BR)**

# 🧪 Guia da Suíte de Testes Automatizados

<!-- doc-ref: tests/unit/test_docs_and_utils.py::TestDocsAndUtils -->

> Referência completa para executar, depurar e expandir os testes unitários, de integração, sandbox Docker e testes Rust do repositório **Pop!_OS 24.04 LTS (COSMIC) Workstation Setup**.

---

## 🚀 1. Execução Rápida

### Suíte Principal (Python — Unitários + Integração, ~0.4s)
```bash
# Via orquestrador principal
./setup_popos.sh --test

# Ou diretamente pelo runner unificado
python3 tests/run_all.py
```

### Testes da Interface Nativa COSMIC (`workstation-hub` — Rust)
```bash
cd workstation-hub
just test
# ou: cargo test
```

### Sandbox End-to-End em Container Docker (com Mocks de Hardware)
```bash
./tests/test_in_docker.sh
```
> Utiliza o [`Dockerfile`](../../Dockerfile) na raiz do repositório para simular a execução dos scripts de provisionamento em ambiente isolado com binários de hardware mockados, sem afetar o sistema host.

---

## 🗂️ 2. Estrutura e Cobertura dos Testes

```text
tests/
├── run_all.py                                     # Executor unificado com relatório colorido ANSI
├── test_in_docker.sh                              # Sandbox Docker end-to-end com mocks
├── unit/                                          # Testes rápidos sem efeitos colaterais no host
│   ├── test_syntax.py                             # Validação de sintaxe Bash (bash -n) e Python (py_compile)
│   ├── test_common_lib.py                         # Biblioteca scripts/00_comum.sh (checkpoints, REAL_USER, logs)
│   ├── test_daemons.py                            # Patches binários (cedilha/aspas) e lógica dos daemons Python
│   ├── test_docs_and_utils.py                     # Integridade dos índices Docs/↔READMEs, samsung_tv_remote e daemons auxiliares
│   ├── test_bt_audio_switcher.py                  # Comutação QCY H3S (BlueZ) + Logitech G733 (HID++ 2.0)
│   ├── test_security_audit.py                     # Verificações de segurança estática (sem segredos/hardcodes)
│   ├── test_tv_diagnostics.py                     # Diagnóstico de Smart TVs (Samsung Tizen & SEMP Google TV)
│   ├── test_versioning.py                         # Padronização SemVer (VERSION), manifestos e working tree
│   ├── test_workstation_hub.py                    # Integridade estrutural e contratos do workstation-hub
│   └── test_printer_service.py                    # Integração da aba Impressora & Scanner no workstation-hub
└── integration/                                   # Testes de contrato entre orquestrador, módulos e configs
    ├── test_orchestrator_and_modules.py           # Sincronia entre setup_popos.sh (MODULES) e scripts/XX_*.sh
    └── test_workflow_espanso_kando.py             # Regras JSON/RON do Kando (useFixedPosition: false) e Espanso
```

Além disso, o projeto Rust possui sua própria suíte em [`workstation-hub/tests/core_tests.rs`](../../workstation-hub/tests/core_tests.rs), validando validação de entrada *fail-closed*, parsing de arquivos `.env`, responsividade de layout e gerenciamento do painel/dock COSMIC.

---

## ✅ 3. Regras de Ouro ao Contribuir

1. **Obrigatoriedade:** Toda alteração em scripts, daemons ou documentação de módulos deve passar em `./setup_popos.sh --test` antes do commit.
2. **Sincronia do Orquestrador:** Ao adicionar, renomear ou reordenar qualquer arquivo `scripts/XX_*.sh`, atualize o array `MODULES=(...)` em [`setup_popos.sh`](../../setup_popos.sh) — caso contrário, `test_orchestrator_and_modules.py` falhará intencionalmente.
3. **Permissões Executáveis:** Novos scripts `.sh` ou `.py` em `scripts/`, `scripts/daemons/` ou `util/` devem receber `chmod +x`.
4. **Novos Módulos ou Daemons:** Sempre adicione um teste correspondente em `tests/unit/` ou `tests/integration/` cobrindo a nova lógica.
