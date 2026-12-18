🌐 **Language / Idioma:** **English** | [Português (PT-BR)](sincronizacao_backups_homelab.pt-BR.md)

# 🔄 Daily Homelab Backup Synchronization (umbrelOS -> Pop!_OS)

This guide documents the **user systemd** timer and service configured by module [28_limpeza_otimizacao.sh](../../scripts/28_limpeza_otimizacao.sh) to audit and synchronize Homelab backups (`disk3`) to Pop!_OS with minimal system impact.

---

## ⚙️ Configuration Files

- **Service**: [homelab-backup-sync.service](../../config/systemd/user/homelab-backup-sync.service)
- **Timer**: [homelab-backup-sync.timer](../../config/systemd/user/homelab-backup-sync.timer)
- **User destination**: `~/.config/systemd/user/`

---

## 📋 How It Works

1. **Daily Execution (`homelab-backup-sync.timer`)**:
   - Daily schedule (`OnCalendar=daily`) with `Persistent=true` (runs on boot if the scheduled time was missed) and `RandomizedDelaySec=10min`.
2. **Low Impact (`homelab-backup-sync.service`)**:
   - Runs only after the network is online (`After=network-online.target`) and if the script exists (`ConditionPathExists=%h/Documentos/DevProjects/Bash/umbrelos-scripts/scripts/utils/homelab_auditar_e_sincronizar_backups.sh`).
   - Runs with lowest CPU and disk priority: `Nice=19`, `IOSchedulingClass=idle`, `CPUQuota=35%`, and `/usr/bin/nice -n 19 /usr/bin/ionice -c3`.
   - Passes the `--auto` flag to the audit and sync script.
3. **Logs**:
   - Standard output and error are written to `~/.local/state/homelab-backup-sync.log`.

---

## 🛠️ Useful Commands

```bash
# Check timer status and next trigger
systemctl --user list-timers homelab-backup-sync.timer

# Check service status
systemctl --user status homelab-backup-sync.service

# Run synchronization manually right now
systemctl --user start homelab-backup-sync.service

# Follow the log
tail -f ~/.local/state/homelab-backup-sync.log
```
