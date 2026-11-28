use crate::app::{AppModel, Message};
use crate::views::{charts, ui};
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget::{self, settings};

pub fn view(app: &AppModel) -> Element<'_, Message> {
    let info = &app.snapshot.winapps_info;

    let checks = [
        info.container_running,
        info.smb_mounted,
        info.rdp_port_open,
        info.vnc_web_open,
        info.indicator_active,
        info.smb_service_active,
    ];
    let ok_count = checks.iter().filter(|&&b| b).count();
    let health_frac = ok_count as f32 / checks.len() as f32;

    let vm_pill = if info.container_running {
        charts::status_pill("VM KVM: Em execução", charts::COLOR_GREEN)
    } else {
        charts::status_pill("VM KVM: Parada", charts::COLOR_MUTED)
    };
    let smb_pill = if info.smb_mounted {
        charts::status_pill(
            format!("SMB: Montado ({} itens)", info.smb_files_count),
            charts::COLOR_GREEN,
        )
    } else {
        charts::status_pill("SMB: Desconectado", charts::COLOR_AMBER)
    };
    let rdp_pill = charts::status_pill(
        if info.rdp_port_open {
            "RDP :3389 Online"
        } else {
            "RDP :3389 Offline"
        },
        if info.rdp_port_open {
            charts::COLOR_GREEN
        } else {
            charts::COLOR_MUTED
        },
    );
    let vnc_pill = charts::status_pill(
        if info.vnc_web_open {
            "Web :8006 Online"
        } else {
            "Web :8006 Offline"
        },
        if info.vnc_web_open {
            charts::COLOR_CYAN
        } else {
            charts::COLOR_MUTED
        },
    );
    let ind_pill = charts::status_pill(
        if info.indicator_active {
            "Indicador: Ativo"
        } else {
            "Indicador: Parado"
        },
        if info.indicator_active {
            charts::COLOR_GREEN
        } else {
            charts::COLOR_MUTED
        },
    );
    let smb_svc_pill = charts::status_pill(
        if info.smb_service_active {
            "Automount SMB: Ativo"
        } else {
            "Automount SMB: Parado"
        },
        if info.smb_service_active {
            charts::COLOR_GREEN
        } else {
            charts::COLOR_MUTED
        },
    );

    let (last_sync_label, sync_color) = if info.last_sync_state.is_empty() {
        (
            "Nenhuma sincronização silenciosa registrada ainda".to_string(),
            charts::COLOR_MUTED,
        )
    } else {
        let (icon, col) = match info.last_sync_state.as_str() {
            "completed" => ("✔", charts::COLOR_GREEN),
            "syncing" | "starting" => ("⏳", charts::COLOR_AMBER),
            "error" => ("✖", charts::COLOR_RED),
            _ => ("•", charts::COLOR_CYAN),
        };
        let txt = if info.last_sync_timestamp.is_empty() {
            format!("{icon} {}", info.last_sync_message)
        } else {
            format!(
                "{icon} {} ({})",
                info.last_sync_message,
                info.last_sync_timestamp.replace('T', " ")
            )
        };
        (txt, col)
    };

    let header = widget::row::with_capacity(3)
        .spacing(12)
        .align_y(Alignment::Center)
        .push(widget::text::title2("WinApps & OneDrive MPMS"))
        .push(widget::space::horizontal())
        .push(widget::button::standard("Atualizar Status").on_press(Message::RefreshSnapshot));

    // 1. Card visual de saúde da integração WinApps
    let health_card = charts::metric_card(
        widget::row::with_capacity(2)
            .spacing(14)
            .align_y(Alignment::Center)
            .push(charts::donut_gauge(
                health_frac,
                if ok_count == checks.len() {
                    charts::COLOR_GREEN
                } else if ok_count >= 3 {
                    charts::COLOR_AMBER
                } else {
                    charts::COLOR_MUTED
                },
                format!("{ok_count}/{}", checks.len()),
                "Saúde",
                78.0,
            ))
            .push(
                widget::column::with_capacity(3)
                    .spacing(8)
                    .width(Length::Fill)
                    .push(widget::text::title4("Status da VM Windows 11 & Integração"))
                    .push(ui::wrap_row(vec![
                        vm_pill,
                        smb_pill,
                        rdp_pill,
                        vnc_pill,
                        ind_pill,
                        smb_svc_pill,
                    ]))
                    .push(charts::status_pill(last_sync_label, sync_color)),
            ),
        Length::Fill,
    );

    // 2. OneDrive MPMS (Sincronização & Arquivos)
    let mut onedrive_sec = settings::section().title("OneDrive Corporativo (MPMS) — Sincronização & Arquivos");
    let sync_btn: Element<'_, Message> = if info.container_running {
        ui::btn_suggested(
            "Sincronizar Arquivos do OneDrive (Silencioso)",
            Message::RunWinAppsAction("sync_onedrive".to_string()),
        )
        .into()
    } else {
        ui::btn_standard(
            "Sincronizar Arquivos do OneDrive (VM parada)",
            Message::RunWinAppsAction("sync_onedrive".to_string()),
        )
        .into()
    };

    let onedrive_actions = ui::wrap_row(vec![
        sync_btn,
        ui::btn_standard(
            "Abrir Pasta ~/OneDrive_MPMS",
            Message::RunWinAppsAction("open_onedrive_folder".to_string()),
        )
        .into(),
        ui::btn_standard(
            "Remontar SMB (fix-smb)",
            Message::RunWinAppsAction("fix_smb".to_string()),
        )
        .into(),
        ui::btn_standard(
            "Abrir OneDrive Web (M365)",
            Message::RunWinAppsAction("open_onedrive_web".to_string()),
        )
        .into(),
        ui::btn_standard(
            "Ver Log de Sincronização",
            Message::RunWinAppsAction("view_sync_log".to_string()),
        )
        .into(),
    ]);

    onedrive_sec = onedrive_sec.add(
        widget::column::with_capacity(2)
            .spacing(8)
            .padding([8, 12])
            .push(widget::text::caption(
                "Dispara o OneDrive.exe em segundo plano na VM via RemoteApp sem abrir janela visível, aguarda a estabilização dos arquivos e atualiza o compartilhamento SMB.",
            ))
            .push(onedrive_actions),
    );

    // 3. Controle da VM Windows 11
    let mut vm_sec = settings::section().title("Controle da VM Windows 11 & Acesso Visual");
    let mut vm_controls: Vec<Element<'_, Message>> = Vec::new();
    if info.container_running {
        vm_controls.push(
            ui::btn_standard(
                "Reiniciar VM",
                Message::RunWinAppsAction("restart_vm".to_string()),
            )
            .into(),
        );
        vm_controls.push(
            ui::btn_destructive(
                "Desligar VM",
                Message::RunWinAppsAction("stop_vm".to_string()),
            )
            .into(),
        );
    } else {
        vm_controls.push(
            ui::btn_suggested(
                "Iniciar VM Windows",
                Message::RunWinAppsAction("start_vm".to_string()),
            )
            .into(),
        );
    }
    vm_controls.push(
        ui::btn_standard(
            "Logs do Container",
            Message::RunWinAppsAction("logs_vm".to_string()),
        )
        .into(),
    );

    let vm_access = ui::wrap_row(vec![
        ui::btn_standard(
            "Abrir no Remmina (Console VNC)",
            Message::RunWinAppsAction("open_remmina_vnc".to_string()),
        )
        .into(),
        ui::btn_standard(
            "Abrir no Remmina (Sessão RDP)",
            Message::RunWinAppsAction("open_remmina_rdp".to_string()),
        )
        .into(),
        ui::btn_standard(
            "Abrir Console Web (:8006)",
            Message::RunWinAppsAction("open_web_console".to_string()),
        )
        .into(),
    ]);

    vm_sec = vm_sec.add(
        widget::column::with_capacity(2)
            .spacing(8)
            .padding([8, 12])
            .push(ui::wrap_row(vm_controls))
            .push(vm_access),
    );

    // 4. Manutenção, RemoteApps & Scripts Windows
    let mut maint_sec = settings::section().title("Manutenção, RemoteApps & Scripts Windows");
    maint_sec = maint_sec.add(settings::item(
        "Provisionamento Local",
        ui::wrap_row(vec![
            charts::status_pill(
                if info.winapps_cli_installed {
                    "CLI winapps-vm: Instalada"
                } else {
                    "CLI winapps-vm: Ausente"
                },
                if info.winapps_cli_installed {
                    charts::COLOR_GREEN
                } else {
                    charts::COLOR_AMBER
                },
            ),
            charts::status_pill(
                if info.sync_scripts_ready {
                    "Scripts sync_onedrive: Prontos"
                } else {
                    "Scripts sync_onedrive: Pendentes"
                },
                if info.sync_scripts_ready {
                    charts::COLOR_GREEN
                } else {
                    charts::COLOR_AMBER
                },
            ),
        ]),
    ));

    let maint_actions = ui::wrap_row(vec![
        ui::btn_standard(
            "Detectar Apps Office (setup-apps)",
            Message::RunWinAppsAction("setup_apps".to_string()),
        )
        .into(),
        ui::btn_standard(
            "Reparar AutoLogon (fix-autologon)",
            Message::RunWinAppsAction("fix_autologon".to_string()),
        )
        .into(),
        ui::btn_standard(
            "Reiniciar Indicador do Painel",
            Message::RunWinAppsAction("restart_indicator".to_string()),
        )
        .into(),
        ui::btn_standard(
            "Reiniciar Serviço SMB",
            Message::RunWinAppsAction("restart_smb_service".to_string()),
        )
        .into(),
        ui::btn_standard(
            "Atualizar Scripts & Indicador",
            Message::RunWinAppsAction("deploy_winapps_scripts".to_string()),
        )
        .into(),
        ui::btn_standard(
            "Abrir ~/Compartilhado_VM",
            Message::RunWinAppsAction("open_shared_folder".to_string()),
        )
        .into(),
        ui::btn_standard(
            "Abrir util/winapps",
            Message::OpenLocalFolder(app.paths.popos_repo.join("util").join("winapps")),
        )
        .into(),
    ]);

    maint_sec = maint_sec.add(
        widget::column::with_capacity(1)
            .spacing(8)
            .padding([8, 12])
            .push(maint_actions),
    );

    let content = widget::column::with_capacity(5)
        .spacing(16)
        .push(header)
        .push(health_card)
        .push(onedrive_sec)
        .push(vm_sec)
        .push(maint_sec);

    ui::page_scroll(content)
}
