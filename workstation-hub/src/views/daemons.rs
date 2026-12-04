use crate::app::{AppModel, Message};
use crate::models::status::DaemonKind;
use crate::views::charts;
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget::{self, settings};

pub fn view(app: &AppModel) -> Element<'_, Message> {
    let snap = &app.snapshot.daemons;
    let tel = &app.telemetry;

    let active_pct = if snap.total_services > 0 {
        (snap.active_count as f32 / snap.total_services as f32) * 100.0
    } else {
        0.0
    };

    let header = widget::row::with_capacity(4)
        .spacing(12)
        .align_y(Alignment::Center)
        .push(widget::text::title2("Daemons & Patches"))
        .push(charts::status_pill(
            format!("{}/{} ativos", snap.active_count, snap.total_services),
            if snap.active_count == snap.total_services && snap.total_services > 0 {
                charts::COLOR_GREEN
            } else if snap.active_count > 0 {
                charts::COLOR_AMBER
            } else {
                charts::COLOR_RED
            },
        ))
        .push(widget::space::horizontal())
        .push(widget::button::standard("Atualizar").on_press(Message::RefreshDaemons));

    // Charts no mesmo padrão da aba Sistema & Hardware
    let avail_series: Vec<f32> = tel.daemons_active_pct.iter().copied().collect();
    let avail_color = if active_pct >= 80.0 {
        charts::COLOR_GREEN
    } else if active_pct >= 40.0 {
        charts::COLOR_AMBER
    } else {
        charts::COLOR_RED
    };
    let avail_card = charts::metric_card(
        widget::column::with_capacity(3)
            .spacing(8)
            .push(
                widget::row::with_capacity(3)
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(widget::text::title4("Disponibilidade"))
                    .push(widget::space::horizontal())
                    .push(
                        widget::text::title4(format!("{active_pct:.0}%"))
                            .class(cosmic::theme::Text::Color(avail_color)),
                    ),
            )
            .push(widget::text::caption(format!(
                "{} de {} daemons em execução • {}",
                snap.active_count, snap.total_services, snap.last_updated
            )))
            .push(charts::area_chart(avail_series, 100.0, avail_color, 92.0, Some("%".to_string()))),
        Length::Fill,
    );

    let mem_series: Vec<f32> = tel.daemons_mem_mb.iter().copied().collect();
    let mem_max = mem_series
        .iter()
        .copied()
        .fold(64.0f32, f32::max)
        .max(64.0);
    let mem_card = charts::metric_card(
        widget::column::with_capacity(3)
            .spacing(8)
            .push(
                widget::row::with_capacity(3)
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(widget::text::title4("Memória Agregada"))
                    .push(widget::space::horizontal())
                    .push(
                        widget::text::title4(format!("{:.1} MB", snap.total_memory_mb))
                            .class(cosmic::theme::Text::Color(charts::COLOR_CYAN)),
                    ),
            )
            .push(widget::text::caption(
                "Soma RSS/cgroup dos daemons Python ativos".to_string(),
            ))
            .push(charts::area_chart(
                mem_series,
                mem_max,
                charts::COLOR_CYAN,
                92.0,
                Some(" MB".to_string()),
            )),
        Length::Fill,
    );

    let charts_row = widget::row::with_capacity(2)
        .spacing(12)
        .push(widget::container(avail_card).width(Length::FillPortion(1)))
        .push(widget::container(mem_card).width(Length::FillPortion(1)));

    // Seção de Daemons contínuos
    let mut services_section = settings::section().title("Daemons de Workstation (systemd / tray)");
    for d in snap
        .daemons
        .iter()
        .filter(|d| d.kind != DaemonKind::BinaryPatch)
    {
        let pill_color = if d.active {
            charts::COLOR_GREEN
        } else if d.sub_state == "failed" {
            charts::COLOR_RED
        } else {
            charts::COLOR_AMBER
        };

        let mut actions = widget::row::with_capacity(4)
            .spacing(6)
            .align_y(Alignment::Center)
            .push(charts::status_pill(d.sub_state.clone(), pill_color));

        let id_restart = d.id.clone();
        actions = actions.push(
            widget::button::standard("Reiniciar").on_press(Message::RestartDaemon(id_restart)),
        );
        if d.active {
            let id_stop = d.id.clone();
            actions = actions
                .push(widget::button::destructive("Parar").on_press(Message::StopDaemon(id_stop)));
        } else {
            let id_start = d.id.clone();
            actions = actions
                .push(widget::button::suggested("Iniciar").on_press(Message::StartDaemon(id_start)));
        }
        if d.unit_or_script.ends_with(".service") {
            let id_logs = d.id.clone();
            actions = actions
                .push(widget::button::text("Logs").on_press(Message::ViewDaemonLogs(id_logs)));
        }

        let subtitle = format!("{} • {} — {}", d.unit_or_script, d.detail, d.description);
        services_section = services_section.add(
            settings::item::builder(d.name.clone())
                .description(subtitle)
                .control(actions),
        );
    }

    // Seção de Patches & Hooks (Cedilha Electron)
    let mut patches_section = settings::section().title("Patches Binários & Hooks APT");
    for p in snap
        .daemons
        .iter()
        .filter(|d| d.kind == DaemonKind::BinaryPatch)
    {
        let pill_color = if p.active {
            charts::COLOR_GREEN
        } else {
            charts::COLOR_AMBER
        };
        let controls = widget::row::with_capacity(2)
            .spacing(8)
            .align_y(Alignment::Center)
            .push(charts::status_pill(p.sub_state.clone(), pill_color))
            .push(
                widget::button::suggested("Reaplicar Patch")
                    .on_press(Message::ReapplyCedillaPatch),
            );

        let subtitle = format!("{} • {} — {}", p.unit_or_script, p.detail, p.description);
        patches_section = patches_section.add(
            settings::item::builder(p.name.clone())
                .description(subtitle)
                .control(controls),
        );
    }

    let workflow_section = settings::section()
        .title("Workflow Rápido (Espanso & Kando)")
        .add(
            settings::item::builder("Espanso Wayland")
                .description("Reinicia o serviço do Espanso ou abre a pasta de snippets (~/.config/espanso)")
                .control(
                    widget::row::with_capacity(2)
                        .spacing(8)
                        .push(
                            widget::button::standard("Reiniciar Espanso")
                                .on_press(Message::RestartEspanso),
                        )
                        .push(
                            widget::button::text("Abrir Config")
                                .on_press(Message::OpenWorkflowPath("espanso".to_string())),
                        ),
                ),
        )
        .add(
            settings::item::builder("Kando Pie Menu")
                .description("Abre ~/.config/kando/menus.json no editor padrão")
                .control(
                    widget::button::text("Abrir menus.json")
                        .on_press(Message::OpenWorkflowPath("kando".to_string())),
                ),
        );

    let mut content = widget::column::with_capacity(7)
        .spacing(16)
        .push(header);

    if let Some((ok, msg)) = &app.daemon_feedback {
        let pill_color = if *ok {
            charts::COLOR_GREEN
        } else {
            charts::COLOR_RED
        };
        content = content.push(charts::metric_card(
            widget::row::with_capacity(2)
                .spacing(10)
                .align_y(Alignment::Center)
                .push(charts::status_pill(
                    if *ok { "OK" } else { "Erro" }.to_string(),
                    pill_color,
                ))
                .push(widget::text::body(msg.clone())),
            Length::Fill,
        ));
    }

    content = content
        .push(charts_row)
        .push(services_section)
        .push(patches_section)
        .push(workflow_section);

    if let (Some(unit_id), Some(logs_text)) = (&app.selected_daemon_logs_id, &app.daemon_logs_text) {
        let logs_card = charts::metric_card(
            widget::column::with_capacity(2)
                .spacing(8)
                .push(
                    widget::row::with_capacity(2)
                        .align_y(Alignment::Center)
                        .push(widget::text::title4(format!("Logs recentes: {unit_id}")))
                        .push(widget::space::horizontal()),
                )
                .push(widget::text::caption(logs_text.clone())),
            Length::Fill,
        );
        content = content.push(logs_card);
    }

    widget::scrollable(content.padding(16)).into()
}
