🌐 **Idioma / Language:** [English](README.md) | **Português (PT-BR)**

# 📚 Documentação Técnica — Pop!_OS 24.04 LTS (COSMIC) Workstation Setup

> Bem-vindo à central unificada de engenharia, arquitetura, diagnósticos e manuais práticos da workstation **Pop!_OS 24.04 LTS**.  
> Este repositório de documentação centraliza todas as decisões técnicas, soluções para particularidades do **COSMIC Desktop (`cosmic-comp` / Wayland nativo)**, integrações de hardware, workflows de produtividade e relatórios de issues upstream.

---

## 🗂️ Estrutura e Mapa de Navegação

```text
Docs/
├── README.pt-BR.md                                   # Este índice central unificado
│
├── 📖 guias/                                         # Manuais operacionais e tutoriais práticos
│   ├── onedrive_winapps_mpms_guia.pt-BR.md                 # OneDrive corporativo nativo (SMB/GVFS) & indicador oficial
│   ├── otimizacao_debloat_winapps_vm.pt-BR.md              # Debloat do Windows 11 KVM (dockurr/windows) & AutoLogon
│   ├── smartcard_safenet_etoken_remmina.pt-BR.md           # Certificado A3 SafeNet eToken (PKCS#11) & redirecionamento Remmina
│   ├── indicadores_bandeja_rclone_cosmic.pt-BR.md          # Indicadores StatusNotifierItem (Google Drive, OneDrive Pessoal, MEGA)
│   ├── comutacao_inteligente_audio_bt_g733.pt-BR.md        # Comutação automática de áudio (QCY H3S Bluetooth & Logitech G733 HID++)
│   ├── como-parear-sunshine-moonlight-samsung-tv.pt-BR.md  # Streaming de jogos ultrawide para Smart TV Samsung Tizen
│   ├── nautilus_gerenciador_arquivos_padrao.pt-BR.md       # Referência histórica do Nautilus (mantido como fallback)
│   ├── texplorer_gerenciador_arquivos_padrao.pt-BR.md      # TExplorer (Rust/GPUI) como gerenciador padrão no COSMIC + patches Wayland/SMB
│   ├── tema_escuro_botoes_vlc.pt-BR.md                     # Tema escuro e correção de botões no VLC via Qt Style Sheets
│   ├── como-fazer-backup-android.pt-BR.md                  # Backup automatizado de celular Android via ADB de alta velocidade
│   ├── como-atualizar-containers-docker.pt-BR.md           # Atualização automatizada de containers Docker (Compose & Standalone)
│   ├── como-atualizar-antigravity.pt-BR.md                 # Atualização do Google Antigravity IDE com patch de cedilha/Wayland
│   ├── sincronizacao_backups_homelab.pt-BR.md              # Timer systemd diário para sincronização de backups do Homelab (umbrelOS)
│   ├── gravacao_de_tela_cosmic_kooha.pt-BR.md              # Gravação de tela nativa Wayland via Kooha e atalhos Kando
│   ├── compilar_e_instalar_workstation_hub.pt-BR.md        # Compilação Rust/libcosmic e registro no menu do Pop!_OS
│   ├── workstation_homelab_hub_gui.pt-BR.md                # Arquitetura da GUI nativa (módulos, util, testes, Homelab e .env)
│   ├── daemons_hub.pt-BR.md                                # Painel de Daemons & Patches no Workstation Hub
│   ├── controle_remoto_dispositivos_rede.pt-BR.md          # Controle remoto Windows 11, Android (ADB/scrcpy), Samsung e HA/Alexa
│   ├── diagnostico_gerenciamento_smart_tvs.pt-BR.md        # Diagnóstico, apps e sideload para Samsung Tizen & SEMP Google TV
│   ├── printer-and-scanner.pt-BR.md                        # Impressora em rede (Epson EcoTank L4360), scanner SANE e tinta via IPP
│   └── guia_testes_automatizados.pt-BR.md                  # Suíte de testes automatizados (Python, Docker sandbox e Rust)
│
├── 🚨 issues/                                        # Diagnósticos aprofundados, bugs upstream & soluções
│   ├── issue_chromium_electron_cedilha_wayland.pt-BR.md    # Cedilha ('+c = ç) e aspas no Electron Wayland via patch binário
│   ├── issue_alt_codes_numpad_wayland.pt-BR.md             # Emulação de Alt Codes do Windows no Numpad (evdev/uinput)
│   ├── issue_cosmic_numlock_boot.pt-BR.md                  # NumLock permanente no boot e sincronização de LED físico
│   ├── issue_opentabletdriver_wacom_bluetooth.pt-BR.md     # Driver de kernel wacom.ko, Bluetooth e modo canhoto 180°
│   ├── issue_espanso_wayland_tray_cosmic.pt-BR.md          # Tray StatusNotifierItem nativo para Espanso no painel COSMIC
│   ├── issue_edf_espanso_kando_cosmic.pt-BR.md             # Formulários gráficos interativos (GTK3) com injeção de foco
│   ├── issue_antigravity_dock_cosmic_launch.pt-BR.md       # AppArmor unprivileged userns & inicialização da IDE Antigravity
│   ├── issue_cosmic_files_fuse_freeze.pt-BR.md             # Prevenção de travamentos FUSE no Rclone e mitigação no cosmic-files
│   ├── issue_cursor_blurry_gtk4_wayland.pt-BR.md           # Resolução de cursor borrado em apps GTK4 sob Wayland fracionário
│   └── issue_windows11_home_rdp_bloqueado.pt-BR.md         # Porta RDP 3389 bloqueada no Windows 11 Home (uso de SSH / RustDesk)
│
├── 📋 relatorios/                                    # Linha do tempo, auditorias de segurança e checkpoints
│   ├── auditoria_seguranca_workstation.pt-BR.md            # Dossiê completo de auditoria de segurança (SAST & Hardening)
│   └── contexto_proxima_conversa.pt-BR.md                  # Resumo do estado operacional, decisões e histórico recente
│
└── 🗺️ planejamento/                                 # Roadmaps técnicos e melhorias futuras
    └── melhorias_futuras_workstation.pt-BR.md              # Backlog de otimizações e novas funcionalidades
```

---

## 🚀 Acessos Rápidos por Categoria

### 1. 💼 Trabalho Remoto, Office & Produtividade
* **OneDrive Corporativo sem abrir VM:** [Guia de Integração do OneDrive MPMS](guias/onedrive_winapps_mpms_guia.pt-BR.md)
* **Debloat e Otimização do Windows 11 KVM:** [Manual de Debloat e AutoLogon do WinApps](guias/otimizacao_debloat_winapps_vm.pt-BR.md)
* **Smartcard A3 SafeNet eToken (PKCS#11 & Remmina):** [Configuração de Certificado Digital A3](guias/smartcard_safenet_etoken_remmina.pt-BR.md)
* **TExplorer como Gerenciador Padrão (com fallback Nautilus):** [Instalação Patcheada, Handlers XDG e COSMIC](guias/texplorer_gerenciador_arquivos_padrao.pt-BR.md)
* **Nautilus (Fallback):** [Referência Histórica de Configuração](guias/nautilus_gerenciador_arquivos_padrao.pt-BR.md)

### 2. ⌨️ Teclado, Wayland & Ergonomia
* **Cedilha e Aspas nos Apps Electron (Antigravity/VS Code/Chrome):** [Diagnóstico & Patch Binário de ui::CharacterComposer](issues/issue_chromium_electron_cedilha_wayland.pt-BR.md)
* **Alt Codes Clássicos do Windows (º, ª, §, °, ™):** [Daemon Evdev/Uinput alt-numpad](issues/issue_alt_codes_numpad_wayland.pt-BR.md)
* **NumLock Ativo no Boot & Sincronização do Teclado:** [Configuração XKB e Helper Evdev](issues/issue_cosmic_numlock_boot.pt-BR.md)

### 3. 🎨 Hardware & Periféricos Especializados
* **Comutação Inteligente de Áudio (QCY H3S & Logitech G733):** [Daemon BlueZ D-Bus + HID++ 2.0](guias/comutacao_inteligente_audio_bt_g733.pt-BR.md)
* **Mesa Digitalizadora Wacom Intuos Pro S (Canhoto 180°):** [Driver Nativo do Kernel vs OpenTabletDriver](issues/issue_opentabletdriver_wacom_bluetooth.pt-BR.md)
* **Streaming Ultrawide para TV Samsung (Moonlight Tizen):** [Pareamento e Resoluções Sunshine](guias/como-parear-sunshine-moonlight-samsung-tv.pt-BR.md)
* **Backup Completo de Celular Android:** [Script ADB de Extração e Restauração](guias/como-fazer-backup-android.pt-BR.md)

### 4. ⚡ Automações, Daemons & Testes no COSMIC Desktop
* **Indicadores de Bandeja Rclone (Google Drive, OneDrive Pessoal, MEGA):** [Daemon Unificado StatusNotifierItem](guias/indicadores_bandeja_rclone_cosmic.pt-BR.md)
* **Ícone na Bandeja do Painel COSMIC para Espanso:** [Daemon StatusNotifierItem em Python](issues/issue_espanso_wayland_tray_cosmic.pt-BR.md)
* **Formulários Dinâmicos de Snippets (EDF):** [Runner GTK3 com Injeção de Foco](issues/issue_edf_espanso_kando_cosmic.pt-BR.md)
* **Aceleração e Sandboxing do Google Antigravity:** [Perfil AppArmor e Flags Wayland](issues/issue_antigravity_dock_cosmic_launch.pt-BR.md)
* **Gravação de Vídeo e Áudio em Alta Performance:** [Workflow Kooha & Kando](guias/gravacao_de_tela_cosmic_kooha.pt-BR.md)
* **Interface Escura do VLC Media Player:** [Customização QSS Completa](guias/tema_escuro_botoes_vlc.pt-BR.md)
* **Atualização de Containers Docker:** [Script Automatizado (Compose & Standalone)](guias/como-atualizar-containers-docker.pt-BR.md)
* **Atualização do Google Antigravity IDE:** [Script Oficial com Patch de Cedilha & Wayland](guias/como-atualizar-antigravity.pt-BR.md)
* **Sincronização de Backups do Homelab (umbrelOS):** [Timer Systemd Diário de Baixo Impacto](guias/sincronizacao_backups_homelab.pt-BR.md)
* **Workstation & Homelab Hub (GUI Nativa COSMIC):** [Arquitetura da Interface](guias/workstation_homelab_hub_gui.pt-BR.md) · [Como Compilar & Instalar no Menu](guias/compilar_e_instalar_workstation_hub.pt-BR.md) · [Painel de Daemons & Patches](guias/daemons_hub.pt-BR.md)
* **Controle Remoto de Dispositivos na Rede:** [Windows 11, Android Wi-Fi/scrcpy, Samsung Tizen & Alexa](guias/controle_remoto_dispositivos_rede.pt-BR.md)
* **Diagnóstico & Gerenciamento de Smart TVs (CLI + Hub):** [Samsung Tizen (SDB/API) & SEMP Google TV (Cast/ADB)](guias/diagnostico_gerenciamento_smart_tvs.pt-BR.md)
* **Suíte de Testes Automatizados:** [Unitários, Integração, Docker Sandbox & Rust](guias/guia_testes_automatizados.pt-BR.md)

---

## 🛡️ Diretrizes de Engenharia e Princípios Canônicos
Antes de realizar qualquer intervenção em código, criação de novos scripts ou alteração de configurações do sistema operacional, consulte obrigatoriamente:
👉 **[`AGENTS.md`](../AGENTS.md)** (Idempotência, execução de contexto `root` vs `$REAL_USER`, preservação de configurações e suíte de testes obrigatória).

