🌐 **Language / Idioma:** **English** | [Português (PT-BR)](compilar_e_instalar_workstation_hub.pt-BR.md)

# 🛠️ Guide: How to Build and Install Workstation & Homelab Hub in the Pop!_OS Menu

> Official step-by-step guide to compile the native **COSMIC Desktop (`libcosmic` / Rust)** application located in [`workstation-hub/`](../../workstation-hub) and register it in the **Pop!_OS 24.04 LTS App Library and Dock**.

---

## 📋 1. System Prerequisites

All build dependencies are already installed automatically by the [`scripts/04_pacotes_base_dev.sh`](../../scripts/04_pacotes_base_dev.sh) module. If you are on a freshly installed machine before running the full setup, install them manually:

```bash
sudo apt update
sudo apt install -y \
  build-essential cargo rustc just pkg-config cmake \
  libssl-dev libdbus-1-dev libglib2.0-dev \
  libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev
```

Verify the available versions:

```bash
rustc --version   # Required >= 1.93
cargo --version
just --version
```

---

## 🚀 2. Quick Build & Install (Recommended via `just`)

Enter the application directory:

```bash
cd ~/Documentos/DevProjects/Bash/popos-workstation-setup/workstation-hub
```

### Option A: Global Installation (`/usr/local/bin`) + User Menu Shortcut

```bash
just install
```

The `just install` command automatically executes:
1. Optimized build (`cargo build --release`).
2. Installation of the binary to `/usr/local/bin/workstation-hub`.
3. Installation of the AppStream metainfo to `/usr/local/share/metainfo/br.dev.rezendepauloh.WorkstationHub.metainfo.xml`.
4. Installation of the `.desktop` shortcut to `~/.local/share/applications/br.dev.rezendepauloh.WorkstationHub.desktop`.
5. Installation of the SVG vector icon to `~/.local/share/icons/hicolor/scalable/apps/br.dev.rezendepauloh.WorkstationHub.svg`.
6. Desktop and icon cache updates (`update-desktop-database` and `gtk-update-icon-cache`).

### Option B: User-Only Installation (`~/.local/bin`, without `sudo`)

```bash
just install-user
```

---

## 🧪 3. Useful Development & Testing Commands

| Command | What it does |
| :--- | :--- |
| `just check` | Validates types and compilation without generating a final binary (`cargo check --all-targets`) |
| `just test` | Runs all Rust unit and integration tests (`cargo test`) |
| `just build-debug` | Compiles in debug mode (fast during edits) |
| `just build-release` | Compiles optimized binary to `target/release/workstation-hub` |
| `just run` | Compiles in release mode and launches the UI immediately |
| `just uninstall` | Removes the installed binary, `.desktop` file, and icon |
| `just clean` | Cleans the `target/` folder (frees disk space) |

> [!NOTE]
> **First build time:** On the first run of `cargo build --release` or `just install`, Cargo will download `libcosmic` from GitHub and compile all graphics crates (~3 to 6 minutes, using ~1.5–2 GB in `workstation-hub/target/`). Subsequent incremental builds take only a few seconds.

---

## 🖥️ 4. Verifying in the COSMIC App Library

1. Press the `Super` key (or click **Applications** on the Dock).
2. Search for **Workstation & Homelab Hub** (or open the **Utilitários** category if the [`scripts/15_cosmic_menu_dock.sh`](../../scripts/15_cosmic_menu_dock.sh) module has been applied).
3. To pin to the Dock: right-click the icon while open (or in the App Library) and select **Pin**.

---

## 🔄 5. Updating After Repository Changes

Whenever you pull updates via `git pull` or modify code in `workstation-hub/`:

```bash
cd ~/Documentos/DevProjects/Bash/popos-workstation-setup/workstation-hub
just test && just install
```

And also validate the repository's global test suite at the root:

```bash
cd ~/Documentos/DevProjects/Bash/popos-workstation-setup
./setup_popos.sh --test
```
