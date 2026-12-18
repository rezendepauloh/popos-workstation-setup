🌐 **Idioma / Language:** [English](texplorer_gerenciador_arquivos_padrao.md) | **Português (PT-BR)**

# ⚡ Guia de Configuração: TExplorer como Gerenciador de Arquivos Padrão (COSMIC Wayland)

Este documento descreve a migração do gerenciador de arquivos padrão no **Pop!_OS 24.04 LTS (COSMIC Desktop)** para o **TExplorer** (`Textic/TExplorer`, escrito em Rust + GPUI com aceleração por GPU), mantendo o **Nautilus** (`org.gnome.Nautilus`) e `gvfs-backends` instalados em segundo plano como fallback.

---

## 🎯 Upstream Integrado (v1.4.1+) & Correções Contribuídas

O **TExplorer** oferece navegação acelerada por GPU, abas, modo *dual-pane* (split), QuickLook, Disk Space Analyzer, sincronização nativa de `GTK Bookmarks`, suporte nativo a **Português do Brasil (`pt-BR`)** e montagens GVFS/SMB/SFTP.

Três correções desenvolvidas nesta workstation para **COSMIC Wayland** e **SMB no Linux** foram aceitas upstream no `Textic/TExplorer` (PR #38, a partir da `v1.2.1`), e o suporte a i18n + `pt-BR` foi integrado a partir da `v1.3.0` (Issue #39 / PR #41), dispensando patches locais na **`v1.4.1+`**:

1. **Ícone do Remmina na Dock & falha ao restaurar após minimizar:**
   * **Causa-raiz:** Em `crates/texplorer-app/src/main.rs` (`resolve_window_options`), o `WindowOptions` do GPUI não definia `app_id` (enviando `app_id = ""` ao compositor Wayland). Como `/var/lib/flatpak/exports/share/applications/org.remmina.Remmina.desktop` declara `StartupWMClass=` vazio, o COSMIC App List associava a janela do TExplorer ao Remmina, quebrando o ícone e o ciclo de minimizar/restaurar na Dock.
   * **Correção aplicada:** Patch em `main.rs` definindo `app_id: Some("texplorer".into())` + override defensivo em `~/.local/share/applications/org.remmina.Remmina.desktop` com `StartupWMClass=org.remmina.Remmina`.
2. **Reabertura de compartilhamentos SMB (OneDrive MPMS) tentando abrir caminho UNC do Windows:**
   * **Causa-raiz:** Em `crates/texplorer-app/src/ui/workspace.rs` (`open_network_connection_target`), na primeira conexão o TExplorer monta o share via `gio mount` e abre `/run/user/$UID/gvfs/smb-share:...`. Na segunda vez (`already_connected == true`), o código passava `conn.host` (`\\172.20.0.2\onedrive-mpms`) direto para `Location::local(...)`, resultando em `No such file or directory (os error 2)`.
   * **Correção aplicada:** Adicionada a função `resolve_smb_local_path()` em `crates/texplorer-platform/src/network_share.rs`, que resolve o caminho montado no GVFS no Linux sempre que o share já estiver conectado.
3. **Autenticação SMB com usuário/senha falhando no `gio mount`:**
   * **Causa-raiz:** Em `gvfs_connect()`, o TExplorer embute `user@` na URI (`smb://user@server/share`). Nesse formato, o `gio mount` solicita apenas `Domain [WORKGROUP]:` e `Password:`, mas o TExplorer enviava `user\n\npass\n` no `stdin` (jogando o usuário no campo *Domain* e uma senha vazia em *Password*).
   * **Correção aplicada:** Patch em `gvfs_connect()` enviando apenas `\n` (Domain padrão) seguido de `{pass}\n` quando `user@` já está presente na URI.

---

## 🛠️ Arquitetura Integrada nos Scripts

1. **`util/texplorer/install_texplorer.sh`**:
   * Instala o `.deb` oficial do `Textic/TExplorer` (fornecendo ícones e base `.desktop`).
   * Clona a tag `v1.2.0`, aplica os dois patches acima automaticamente, compila `--release` via Cargo e instala o binário patcheado em `/usr/local/bin/texplorer`.
   * Gera `~/.local/share/applications/texplorer.desktop` apontando para `/usr/local/bin/texplorer %F` e corrige o override do Remmina Flatpak.
2. **`scripts/06_softwares_workflow.sh`**:
   * Invoca `util/texplorer/install_texplorer.sh` durante o provisionamento de workflow.
3. **`scripts/09_onlyoffice_padrao.sh`**:
   * Define `texplorer.desktop` como padrão para `inode/directory` via `xdg-mime`, `gio mime`, `~/.config/mimeapps.list` e `~/.config/cosmic-mimeapps.list`.
4. **`scripts/13_kando_restore.sh`**:
   * Mapeia os atalhos `Navegador de Arquivos` e `explorer` do Kando para `texplorer`.
5. **`scripts/14_cosmic_theme_restore.sh`**:
   * Adiciona `(appid: "texplorer", titles: [".*"])` em `tiling_exception_custom` (junto com Nautilus e COSMIC Files como fallback).
6. **`scripts/15_cosmic_menu_dock.sh`**:
   * Fixa `"texplorer"` nos favoritos da Dock do COSMIC (`com.system76.CosmicAppList/v1/favorites`) e o exclui da pasta genérica de utilitários.
7. **`scripts/26_winapps_office.sh` & Daemons (`onedrive-indicator.py`, `rclone-cloud-indicator.py`)**:
   * Priorizam `texplorer` (com fallback para `nautilus` / `xdg-open`) ao abrir `~/OneDrive_MPMS` e pastas Rclone.
   * Garantem o marcador `file://$HOME/OneDrive_MPMS OneDrive-MPMS` em `~/.config/gtk-3.0/bookmarks` (sincronizado automaticamente no *Quick Access* do TExplorer).

---

## 🚀 Comandos Úteis

```bash
# Recompilar e reinstalar o TExplorer patcheado
./util/texplorer/install_texplorer.sh --force

# Sincronizar apenas os compartilhamentos SMB do Homelab (.env -> ~/.config/texplorer/config.toml)
./util/texplorer/install_texplorer.sh --sync-smb-only

# Validar o gerenciador de arquivos padrão do sistema
xdg-mime query default inode/directory
# Saída esperada: texplorer.desktop

# Validar qual binário está em uso
which texplorer
# Saída esperada: /usr/local/bin/texplorer
```
