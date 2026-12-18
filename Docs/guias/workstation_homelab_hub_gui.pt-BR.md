🌐 **Idioma / Language:** [English](workstation_homelab_hub_gui.md) | **Português (PT-BR)**

# 🖥️ Guia de Arquitetura & Operação — Workstation & Homelab Hub (COSMIC GUI)

> Documentação técnica da interface gráfica nativa em **Rust + `libcosmic`** ([`workstation-hub/`](../../workstation-hub)), inspirada na organização modular do projeto `AmbientesHub` e projetada para operar de forma **totalmente desacoplada** dos scripts CLI.

---

## 🎯 1. Princípio de Independência (CLI ↔ GUI)

- **Zero interferência no terminal:** Todos os scripts em [`setup_popos.sh`](../../setup_popos.sh), [`scripts/`](../../scripts), [`util/`](../../util) e `umbrelos-scripts/` continuam funcionando exatamente da mesma forma quando executados manualmente no terminal.
- A GUI atua exclusivamente como **orquestradora visual** sobre os scripts já existentes, sem alterar o comportamento padrão do terminal.
- O único ajuste compartilhado em [`scripts/00_comum.sh`](../../scripts/00_comum.sh) é o suporte adicional a `PKEXEC_UID` como fallback apenas quando `SUDO_USER` estiver vazio (preservando `sudo` e execução normal idênticos).

---

## 🧭 2. Mapa das Abas da Interface

| Aba | Escopo | Funcionalidades Principais |
| :--- | :--- | :--- |
| **🏠 Visão Geral** | Telemetria e atalhos | Progresso (`X/28` módulos), telemetria em alta frequência com gráficos (pausada automaticamente quando a janela perde foco), status SSH do Homelab, ADB Android, Docker/WinApps, versão Antigravity e ações rápidas. |
| **🚀 Pós-Formatação** | `scripts/01..28` | Busca, filtros (*Todos/Pendentes/Concluídos*), presets por categoria, `--force`, limpeza de checkpoints e execução em lote com **elevação única `pkexec`**. |
| **🧰 Utilitários** | `util/` + IDEs | Backup/Restore Android (ADB), analisador e atualização Docker local (`--dry-run` e standalone), atualização Antigravity IDE, `--repair-ides`, instalação RustDesk e atalho/sync silencioso OneDrive WinApps. |
| **🎛️ Painel & Tray** | COSMIC Panel, Dock & Status Hub | Prévia interativa com clique-e-arraste para reordenar applets do Painel e da **Dock COSMIC**, gerenciamento de itens fixados (`pin`) e ordem do **COSMIC Status Hub** com resolução automática de ícones `.desktop`. |
| **🖥️ Homelab (umbrelOS)** | `umbrelos-scripts` | Status SSH em tempo real (LAN ou Tailscale), seletor Web (DNS `*.pk.local` ou IP), 22 WebUIs, atalho SSH no `cosmic-term`, utilitários remotos, rollback e módulos `setup/01..07`. |
| **🌐 Dispositivos (Rede)** | `util/remote-devices/` | Controle remoto de Windows 11 (SSH/RDP/WoL/limpeza), Android (ADB Wi-Fi/trim-caches/scrcpy), Smart TV & Projetor Samsung (Tizen/WoL), Smart TV SEMP (Google TV), scanner de rede e Alexa via Home Assistant. |
| **📺 TVs & Diagnóstico** | `util/remote-devices/tv_diagnostics.py` | Painel dedicado para as 3 TVs (Smart TV Samsung, Projetor The Freestyle e Smart TV SEMP Google TV) com score de saúde (*Donut Gauges*), gráficos de apps mais usados e maiores em disco, barra segmentada de distribuição, alertas inteligentes (duplicados, 0 usos, Host PC IP), gerenciador de apps (abrir/encerrar/desinstalar Dev Mode), sideload `.wgt`/`.apk` e checklist de manutenção. |
| **🔐 VPN** | MPMS & Tailscale | Conexão VPN corporativa MPMS com input de Token 2FA (`cosmic-term`) e controle rápido do Tailscale (`pkexec`). |
| **🧪 Testes** | `tests/` + `cargo test` | Dispara `popos-workstation-setup/tests/run_all.py`, `tests/test_in_docker.sh`, `cargo test` (Rust) e `umbrelos-scripts/tests/run_all.py` (Tudo, `--unit`, `--integration`). |
| **📜 Console & Logs** | PTY + `Logs/` + rotativo | Saída em tempo real ANSI, entrada interativa `stdin`, indicador visual de execução, altura ajustável, rotatividade `3 MB × 3`, paginação e prévia colorida. |
| **📚 Documentação (Wiki)** | `Docs/` (Pop!_OS + Homelab) | Catálogo indexado com cards ricos (origem, categoria, emoji, título H1, resumo e caminho), busca **full-text** (título e conteúdo), filtros duplos (*Origem* + *Categoria*), histórico (`◀` / `▶`), zoom com reset (`A-` / `100%` / `A+`), alertas GitHub (`NOTE`/`TIP`/`IMPORTANT`/`WARNING`/`CAUTION`), listas ordenadas/aninhadas/checkboxes, imagens locais inline, cards de anexos, **📦 Exportar HTML offline** (com imagens em Base64) e **Modo Seleção**. |
| **⚙️ Configurações** | `.env` & `config.env` | Configuração dos caminhos dos repositórios (`0600`) e editor seguro de `.env` / `config.env` com mascaramento de segredos e merge automático de novas chaves do `.example`. |

---

## 🛡️ 3. Segurança & Hardening

1. **Zero dados sensíveis hardcoded:** Todos os endereços de Homelab, usuários, tokens e senhas são lidos dinamicamente de `config.env` / `.env` em tempo de execução.
2. **Validação Fail-Closed ([`input_validator.rs`](../../workstation-hub/src/services/input_validator.rs)):**
   - Módulos validados contra padrão `^[0-9]{2}_[A-Za-z0-9_]+\.sh$`.
   - Caminhos de scripts canonicalizados (`canonicalize()`) garantindo que estejam estritamente dentro da raiz do repositório correspondente.
   - Invocação de processos via arrays de argumentos (`CommandBuilder` / `Command::args`), bloqueando injeção de shell.
3. **Proteção de Arquivos `.env` / `config.env` ([`env_service.rs`](../../workstation-hub/src/services/env_service.rs)):**
   - Recusa leitura ou gravação se o alvo for um link simbólico (`!is_symlink()`).
   - Rejeita quebras de linha/bytes nulos em valores.
   - Grava atomicamente via arquivo temporário com `chmod 0600` antes do `rename`.
4. **Execução Administrativa em Lote (`pkexec`):**
   - Ao rodar vários módulos marcados, gera um script temporário `0700` dentro de `$XDG_RUNTIME_DIR` contendo apenas caminhos canônicos validados e o remove imediatamente ao término da execução.

---

## 🔨 4. Compilação e Instalação

Consulte o guia dedicado passo a passo em:
👉 [`Docs/guias/compilar_e_instalar_workstation_hub.md`](compilar_e_instalar_workstation_hub.pt-BR.md)

---

## 🎛️ Painel Superior, Status Hub & Licença MIT no App

- **Prévia Interativa do Painel COSMIC (Clique e Arraste):** na aba **Painel & Tray**, todos os miniaplicativos visíveis do painel (`Início`, `Centro` e `Fim` — incluindo `Sysmon`, `YapCap`, `Clima`, `Status Hub`, etc.) podem ser reordenados via **clique e arraste** ou pelos botões `↑` / `↓`, atualizando `plugins_wings` e `plugins_center` ao vivo.
- **Integração com COSMIC Status Hub (`io.github.marcelogomes90.cosmic-ext-applet-status-hub`):**
  - Substitui a `Área de Status` padrão por uma gaveta compacta estilo Windows no painel.
  - Suporta **clique e arraste** para reordenar todos os apps da bandeja (`ZapZap`, `CopyQ`, `Espanso`, `Google Drive`, `OneDrive`, `MEGA`, `RustDesk`, etc.) gravando direto em `~/.config/cosmic/io.github.marcelogomes90.cosmic-ext-applet-status-hub/v1/order`.
  - Botão **`📌 Na barra` / `Gaveta (Fixar)`** sincronizado ao vivo com `v1/pinned`.
  - Resolução automática de ícones via arquivos `.desktop` instalados (sistema, usuário e Flatpak) para apps que se registram no D-Bus com `IconName` vazio (como `ZapZap`).
- **Licença MIT embutida no painel Sobre (Ajuda):** clicar em **Licença MIT** no drawer *Sobre* exibe o texto completo da licença diretamente dentro do aplicativo (`ContextPage::License`), com botões *Voltar* e *Copiar Licença*.
