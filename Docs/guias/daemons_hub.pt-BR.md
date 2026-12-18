🌐 **Idioma / Language:** [English](daemons_hub.md) | **Português (PT-BR)**

# Painel de Daemons & Patches no Workstation Hub

<!-- doc-ref: workstation-hub/src/services/daemon_service.rs::DAEMON_CATALOG -->
<!-- doc-ref: workstation-hub/src/views/daemons.rs::view -->

A aba **Daemons** (`Page::Daemons`) no **Workstation & Homelab Hub** centraliza o monitoramento em tempo real e o controle dos daemons Python de estação de trabalho (`scripts/daemons/`) e do patch binário de cedilha/aspas do Electron.

## Recursos

1. **Gráficos de Telemetria (`views/charts.rs`)**:
   - **Disponibilidade (%)**: histórico de proporção de daemons ativos em relação ao total cadastrado.
   - **Memória Agregada (MB)**: soma do consumo RSS/cgroup dos daemons em execução.
2. **Controle de Serviços (`systemd --user` e processos de bandeja)**:
   - `alt-numpad.service` (`alt-numpad-daemon.py`)
   - `wacom-expresskeys.service` (`wacom-expresskeys-daemon.py`)
   - `espanso-indicator.service` (`espanso-indicator.py`)
   - `bt-audio-switcher.py`, `onedrive-indicator.py`, `rclone-cloud-indicator.py`
   - Ações disponíveis para unidades `systemd`: **Iniciar**, **Parar**, **Reiniciar** e **Logs** (`journalctl --user -u <unit> -n 15`).
3. **Patches Binários & Hooks APT**:
   - **Patch Cedilha & Aspas (Electron)** (`patch_cedilla_electron.py`): exibe o status dos binários patcheados (detecção de backups `.orig`) e permite reaplicar o patch via `pkexec bash scripts/02_teclado_cedilha_numlock.sh --force`.
