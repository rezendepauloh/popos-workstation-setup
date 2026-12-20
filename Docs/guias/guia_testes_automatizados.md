🌐 **Language / Idioma:** **English** | [Português (PT-BR)](guia_testes_automatizados.pt-BR.md)

# 🧪 Automated Test Suite Guide

<!-- doc-ref: tests/unit/test_docs_and_utils.py::TestDocsAndUtils -->

> Complete reference for running, debugging, and expanding the unit tests, integration tests, Docker sandbox, and Rust tests of the **Pop!_OS 24.04 LTS (COSMIC) Workstation Setup** repository.

---

## 🚀 1. Quick Execution

### Main Suite (Python — Unit + Integration, ~0.4s)
```bash
# Via main orchestrator
./setup_popos.sh --test

# Or directly via the unified runner
python3 tests/run_all.py
```

### Native COSMIC Interface Tests (`workstation-hub` — Rust)
```bash
cd workstation-hub
just test
# or: cargo test
```

### End-to-End Sandbox in Docker Container (with Hardware Mocks)
```bash
./tests/test_in_docker.sh
```
> Uses the [`Dockerfile`](../../Dockerfile) at the repository root to simulate the execution of provisioning scripts in an isolated environment with mocked hardware binaries, without affecting the host system.

---

## 🗂️ 2. Test Structure and Coverage

```text
tests/
├── run_all.py                                     # Unified runner with ANSI colorized report
├── test_in_docker.sh                              # End-to-end Docker sandbox with mocks
├── unit/                                          # Fast tests with no side effects on the host
│   ├── test_syntax.py                             # Bash (bash -n) and Python (py_compile) syntax validation
│   ├── test_common_lib.py                         # scripts/00_comum.sh library (checkpoints, REAL_USER, logs)
│   ├── test_daemons.py                            # Binary patches (cedilla/quotes) and Python daemon logic
│   ├── test_docs_and_utils.py                     # Integrity of Docs/↔READMEs indexes, samsung_tv_remote, and helper daemons
│   ├── test_bt_audio_switcher.py                  # QCY H3S (BlueZ) + Logitech G733 (HID++ 2.0) switching
│   ├── test_security_audit.py                     # Static security checks (no secrets/hardcodes)
│   ├── test_tv_diagnostics.py                     # Smart TV diagnostics (Samsung Tizen & SEMP Google TV)
│   ├── test_versioning.py                         # SemVer standardization (VERSION), manifests, and working tree
│   ├── test_workstation_hub.py                    # Structural integrity and contracts of workstation-hub
│   └── test_printer_service.py                    # Printer & Scanner tab integration in workstation-hub
└── integration/                                   # Contract tests between orchestrator, modules, and configs
    ├── test_orchestrator_and_modules.py           # Sync between setup_popos.sh (MODULES) and scripts/XX_*.sh
    └── test_workflow_espanso_kando.py             # Kando (useFixedPosition: false) and Espanso JSON/RON rules
```

Additionally, the Rust project has its own suite in [`workstation-hub/tests/core_tests.rs`](../../workstation-hub/tests/core_tests.rs), validating *fail-closed* input validation, `.env` file parsing, layout responsiveness, and COSMIC panel/dock management.

---

## ✅ 3. Golden Rules When Contributing

1. **Mandatory:** Every change to scripts, daemons, or module documentation must pass `./setup_popos.sh --test` before committing.
2. **Orchestrator Sync:** When adding, renaming, or reordering any `scripts/XX_*.sh` file, update the `MODULES=(...)` array in [`setup_popos.sh`](../../setup_popos.sh) — otherwise, `test_orchestrator_and_modules.py` will intentionally fail.
3. **Executable Permissions:** New `.sh` or `.py` scripts in `scripts/`, `scripts/daemons/`, or `util/` must receive `chmod +x`.
4. **New Modules or Daemons:** Always add a corresponding test in `tests/unit/` or `tests/integration/` covering the new logic.
