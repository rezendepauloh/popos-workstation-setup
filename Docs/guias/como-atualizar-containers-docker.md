🌐 **Language / Idioma:** **English** | [Português (PT-BR)](como-atualizar-containers-docker.pt-BR.md)

# 🐳 Docker Containers Update Guide

This guide explains how to use the [update_containers.sh](../../util/docker-update/update_containers.sh) utility to update all Docker containers on the workstation (**Docker Compose** projects and **standalone** containers, such as `dozzle-agent`).

---

## 📋 What the Script Does

1. **Docker Compose Projects (one stack at a time)**:
   - Automatically discovers `docker-compose.yml` files from container labels (`com.docker.compose.project.config_files`).
   - In `--dry-run` mode, inspects each container in the stack, displays the image, local version/digest, and compares it against the remote digest via `docker manifest inspect` to indicate what is up to date or about to be updated.
   - In normal execution, updates each stack sequentially (`[i/N]`), running `docker compose pull --ignore-buildable` and `docker compose up -d` so you can follow progress step by step.
2. **Standalone Containers (one at a time)**:
   - Identifies containers without an associated Compose project (e.g., `dozzle-agent`).
   - In `--dry-run` mode, displays the local version/digest and checks if a remote update is available.
   - In normal execution, runs `docker pull` for the configured image; if a new version is available, recreates the container preserving its name, ports, volumes, environment variables, *restart* policy, network, and command.
3. **Cleanup**:
   - Removes unused old (*dangling*) images with `docker image prune -f`.

---

## 🚀 How to Run

### 1. Simulation (Dry-Run)
To check which projects and containers would be analyzed without applying changes:

```bash
./util/docker-update/update_containers.sh --dry-run
```

### 2. Full Update
To pull new images, recreate outdated containers, and clean up old images:

```bash
./util/docker-update/update_containers.sh
```

---

## ⚠️ Notes

- **Fixed tags**: Standalone containers created with a fixed tag (e.g., `amir20/dozzle:v11.4.0`) are only updated to new versions when using a moving tag such as `:latest` (e.g., `amir20/dozzle:latest`).
- **Permissions**: The current user must have access to the Docker daemon (`docker` group).
