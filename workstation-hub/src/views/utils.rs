use crate::app::{AppModel, Message};
use crate::models::catalog::LOCAL_UTIL_ACTIONS;
use crate::views::{charts, ui};
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget::{self, settings};

pub fn view(app: &AppModel) -> Element<'_, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let space_m = cosmic::theme::spacing().space_m;

    let header = widget::row::with_capacity(2)
        .spacing(space_s)
        .align_y(Alignment::Center)
        .push(widget::text::title2("Utilitários da Workstation (util/)").width(Length::Fill))
        .push(
            widget::button::standard("Abrir Pasta util/")
                .on_press(Message::OpenLocalFolder(app.paths.popos_repo.join("util"))),
        );

    let adb_pill = if app.snapshot.adb_devices.is_empty() {
        charts::status_pill("ADB: Nenhum celular USB", charts::COLOR_MUTED)
    } else {
        charts::status_pill(
            format!("ADB: {}", app.snapshot.adb_devices.join(", ")),
            charts::COLOR_GREEN,
        )
    };

    let backups_pill = if app.snapshot.local_android_backups.is_empty() {
        charts::status_pill("Backups Android: 0", charts::COLOR_MUTED)
    } else {
        charts::status_pill(
            format!("Backups Android: {}", app.snapshot.local_android_backups.len()),
            charts::COLOR_CYAN,
        )
    };

    let agy_pill = charts::status_pill(
        format!("Antigravity: {}", app.snapshot.antigravity_version),
        charts::COLOR_PURPLE,
    );

    let docker_pill = if app.snapshot.winapps_running {
        charts::status_pill("Docker + WinApps VM: Ativos", charts::COLOR_GREEN)
    } else if app.snapshot.docker_active {
        charts::status_pill("Docker: Ativo · WinApps parada", charts::COLOR_CYAN)
    } else {
        charts::status_pill("Docker: Dormente (socket)", charts::COLOR_MUTED)
    };

    let status_card = charts::metric_card(
        widget::column::with_capacity(2)
            .spacing(8)
            .push(widget::text::title4("Diagnóstico de Ferramentas Locais"))
            .push(ui::wrap_row(vec![
                adb_pill,
                backups_pill,
                agy_pill,
                docker_pill,
            ])),
        Length::Fill,
    );

    let groups = [
        "Android (ADB)",
        "Docker Local",
        "Google Antigravity IDE",
        "Manutenção Rápida",
    ];

    let mut col = widget::column::with_capacity(groups.len() + 3)
        .spacing(space_m)
        .push(header)
        .push(status_card);

    for group_name in groups {
        let mut sec = settings::section().title(group_name);
        for act in LOCAL_UTIL_ACTIONS.iter().filter(|a| a.group == group_name) {
            let btn = if act.requires_root {
                widget::button::suggested("Executar (Admin)")
                    .on_press(Message::RunLocalUtil(act.id.to_string()))
            } else {
                widget::button::standard("Executar")
                    .on_press(Message::RunLocalUtil(act.id.to_string()))
            };

            let desc = if act.interactive {
                format!("{} (Interativo no Console PTY)", act.subtitle)
            } else {
                act.subtitle.to_string()
            };

            sec = sec.add(
                settings::item::builder(act.title)
                    .description(desc)
                    .control(btn),
            );
        }
        col = col.push(sec);
    }

    let winapps_section = settings::section()
        .title("WinApps & Scripts Windows (util/winapps)")
        .add(
            settings::item::builder("Scripts de Otimização & AutoLogon da VM")
                .description("Contém otimizar_winapps_vm.ps1, setup_autologon.bat e ícone onedrive.svg.")
                .control(
                    widget::button::standard("Abrir Pasta util/winapps").on_press(
                        Message::OpenLocalFolder(app.paths.popos_repo.join("util").join("winapps")),
                    ),
                ),
        );
    col = col.push(winapps_section);

    ui::page_scroll(col)
}
