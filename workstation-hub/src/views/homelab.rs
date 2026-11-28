use crate::app::{AppModel, Message};
use crate::models::catalog::{
    HOMELAB_SETUP_MODULES, HOMELAB_UTIL_ACTIONS, HOMELAB_WEB_SERVICES,
};
use crate::models::status::{
    HomelabAddressMode, HomelabNetworkMode, HomelabServiceFilter, HomelabServiceHealth,
    ServiceHealthState,
};
use crate::views::{charts, ui};
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget::{self, settings};
use std::collections::HashMap;

pub fn view(app: &AppModel) -> Element<'_, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let space_m = cosmic::theme::spacing().space_m;

    let active_host = app.active_homelab_host();
    let (conn_label, conn_color) = match app.snapshot.homelab_online {
        None => ("Verificando SSH...".to_string(), charts::COLOR_AMBER),
        Some(true) => (
            format!("Conectado ({}@{active_host})", app.snapshot.homelab_user),
            charts::COLOR_GREEN,
        ),
        Some(false) => (
            format!("Sem resposta ({}@{active_host})", app.snapshot.homelab_user),
            charts::COLOR_RED,
        ),
    };

    let header = widget::row::with_capacity(5)
        .spacing(space_s)
        .align_y(Alignment::Center)
        .push(widget::text::title2("Homelab umbrelOS").width(Length::Fill))
        .push(charts::status_pill(conn_label, conn_color))
        .push(
            widget::button::standard(if app.is_probing {
                "Sondando..."
            } else {
                "Atualizar Saúde"
            })
            .on_press(Message::RefreshSnapshot),
        )
        .push(widget::button::suggested("Abrir SSH").on_press(Message::OpenHomelabSshTerminal))
        .push(
            widget::button::standard("Pasta Scripts")
                .on_press(Message::OpenLocalFolder(app.paths.homelab_repo.clone())),
        );

    // Mapa de saúde dos 22 serviços indexado por subdomain
    let health_map: HashMap<&str, &HomelabServiceHealth> = app
        .snapshot
        .homelab_services
        .iter()
        .map(|s| (s.subdomain.as_str(), s))
        .collect();

    let total_svcs = HOMELAB_WEB_SERVICES.len();
    let mut online_svcs = 0usize;
    let mut attention_svcs = 0usize;
    let mut offline_svcs = 0usize;
    let mut latencies = Vec::new();
    let mut alert_items: Vec<(String, cosmic::iced::Color)> = Vec::new();

    for svc in HOMELAB_WEB_SERVICES {
        if let Some(h) = health_map.get(svc.subdomain) {
            match h.state {
                ServiceHealthState::Online => {
                    online_svcs += 1;
                    if let Some(ms) = h.latency_ms {
                        latencies.push(ms);
                    }
                }
                ServiceHealthState::Attention => {
                    attention_svcs += 1;
                    if let Some(ms) = h.latency_ms {
                        latencies.push(ms);
                    }
                    alert_items.push((format!("{} ({})", svc.name, h.detail), charts::COLOR_AMBER));
                }
                ServiceHealthState::Offline => {
                    offline_svcs += 1;
                    alert_items.push((format!("{} (Offline)", svc.name), charts::COLOR_RED));
                }
            }
        }
    }

    let avg_ms = if latencies.is_empty() {
        None
    } else {
        Some(latencies.iter().sum::<f32>() / latencies.len() as f32)
    };
    let svc_frac = if total_svcs > 0 {
        online_svcs as f32 / total_svcs as f32
    } else {
        0.0
    };
    let svc_donut_col = if offline_svcs == 0 && attention_svcs == 0 && online_svcs > 0 {
        charts::COLOR_GREEN
    } else if online_svcs > 0 {
        charts::COLOR_AMBER
    } else {
        charts::COLOR_RED
    };

    // ========================================================================
    // 1. Painel Visual de Saúde do Servidor & Serviços (3 Cards no Topo)
    // ========================================================================
    let services_summary_card = charts::metric_card(
        widget::row::with_capacity(2)
            .spacing(12)
            .align_y(Alignment::Center)
            .push(charts::donut_gauge(
                svc_frac,
                svc_donut_col,
                format!("{online_svcs}/{total_svcs}"),
                "Online",
                76.0,
            ))
            .push(
                widget::column::with_capacity(3)
                    .spacing(6)
                    .width(Length::Fill)
                    .push(widget::text::title4("Serviços Web (22)"))
                    .push(widget::text::caption(match avg_ms {
                        Some(ms) => format!("Latência média: {ms:.0} ms"),
                        None => "Aguardando sondagem...".to_string(),
                    }))
                    .push(ui::wrap_row(vec![
                        charts::status_pill(format!("Online: {online_svcs}"), charts::COLOR_GREEN),
                        charts::status_pill(
                            format!("Atenção: {attention_svcs}"),
                            if attention_svcs > 0 {
                                charts::COLOR_AMBER
                            } else {
                                charts::COLOR_MUTED
                            },
                        ),
                        charts::status_pill(
                            format!("Offline: {offline_svcs}"),
                            if offline_svcs > 0 {
                                charts::COLOR_RED
                            } else {
                                charts::COLOR_MUTED
                            },
                        ),
                    ])),
            ),
        Length::Fill,
    );

    let htel = &app.snapshot.homelab_telemetry;
    for bad_c in &htel.containers_unhealthy {
        alert_items.push((format!("Container {bad_c} (instável)"), charts::COLOR_RED));
    }
    for d in &htel.disks {
        if d.used_percent >= 85.0 {
            alert_items.push((
                format!("Disco {} em {:.0}%", d.mount_point, d.used_percent),
                charts::COLOR_AMBER,
            ));
        }
    }

    let hl_cpu_col = charts::color_for_percent(htel.cpu_percent);
    let hl_ram_col = if htel.ram_percent >= 85.0 {
        charts::COLOR_RED
    } else if htel.ram_percent >= 70.0 {
        charts::COLOR_AMBER
    } else {
        charts::COLOR_PURPLE
    };
    let mut hw_head = widget::row::with_capacity(4)
        .spacing(6)
        .align_y(Alignment::Center)
        .push(widget::text::title4("Hardware umbrelOS"))
        .push(widget::space::horizontal());
    if htel.online {
        hw_head = hw_head.push(
            widget::text::body(format!("CPU {:.0}%", htel.cpu_percent))
                .class(cosmic::theme::Text::Color(hl_cpu_col)),
        );
        if let Some(t) = htel.cpu_temp_c {
            hw_head = hw_head.push(charts::status_pill(
                format!("{t:.0}°C"),
                charts::color_for_temp(t),
            ));
        }
    } else {
        hw_head = hw_head.push(charts::status_pill("SSH Offline", charts::COLOR_MUTED));
    }

    let docker_pill = if !htel.online {
        charts::status_pill("Docker: —", charts::COLOR_MUTED)
    } else if !htel.containers_unhealthy.is_empty() {
        charts::status_pill(
            format!(
                "Docker: {}/{} ({} alerta)",
                htel.containers_running,
                htel.containers_total,
                htel.containers_unhealthy.len()
            ),
            charts::COLOR_RED,
        )
    } else {
        charts::status_pill(
            format!(
                "Docker: {}/{} ativos",
                htel.containers_running, htel.containers_total
            ),
            charts::COLOR_CYAN,
        )
    };

    let hw_card = charts::metric_card(
        widget::column::with_capacity(4)
            .spacing(6)
            .push(hw_head)
            .push(charts::sparkline(
                app.telemetry.homelab_cpu_pct.iter().copied().collect(),
                100.0,
                hl_cpu_col,
                Length::Fill,
                34.0,
            ))
            .push(
                widget::row::with_capacity(2)
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(widget::text::caption(if htel.ram_total_gib > 0.0 {
                        format!(
                            "RAM {:.1}/{:.1} GiB ({:.0}%)",
                            htel.ram_used_gib, htel.ram_total_gib, htel.ram_percent
                        )
                    } else {
                        "RAM: aguardando SSH...".to_string()
                    }))
                    .push(widget::space::horizontal())
                    .push(docker_pill),
            )
            .push(charts::usage_bar(htel.ram_percent / 100.0, hl_ram_col, 6.0)),
        Length::Fill,
    );

    let mut disks_col = widget::column::with_capacity(htel.disks.len() + 2).spacing(5);
    disks_col = disks_col.push(widget::text::title4("Discos do Homelab"));
    if htel.disks.is_empty() {
        disks_col = disks_col.push(widget::text::caption(
            "Aguardando telemetria SSH dos discos...",
        ));
    } else {
        for d in htel.disks.iter().take(4) {
            let col = charts::color_for_percent(d.used_percent);
            disks_col = disks_col.push(
                widget::column::with_capacity(2)
                    .spacing(2)
                    .push(
                        widget::row::with_capacity(3)
                            .spacing(6)
                            .push(widget::text::caption(d.mount_point.clone()))
                            .push(widget::space::horizontal())
                            .push(widget::text::caption(format!(
                                "{}/{} ({:.0}%)",
                                d.used_str, d.size_str, d.used_percent
                            ))),
                    )
                    .push(charts::usage_bar(d.used_percent / 100.0, col, 6.0)),
            );
        }
    }
    let disks_card = charts::metric_card(disks_col, Length::Fill);

    let top_telemetry_row = widget::row::with_capacity(3)
        .spacing(12)
        .push(services_summary_card)
        .push(hw_card)
        .push(disks_card);

    // ========================================================================
    // 2. Grade Visual dos 22 Serviços Web (Gráfico + Status em cima do Botão)
    // ========================================================================
    let attention_total = attention_svcs + offline_svcs;
    let net_row = ui::wrap_row(vec![
        widget::text::body("Rede:").into(),
        net_btn(
            "Local (LAN)",
            HomelabNetworkMode::Local,
            app.homelab_network_mode,
        ),
        net_btn(
            "Tailscale",
            HomelabNetworkMode::Tailscale,
            app.homelab_network_mode,
        ),
        widget::text::body("  Endereço:").into(),
        addr_btn(
            "DNS (*.pk.local)",
            HomelabAddressMode::Dns,
            app.homelab_address_mode,
        ),
        addr_btn(
            "IP (:porta)",
            HomelabAddressMode::Ip,
            app.homelab_address_mode,
        ),
        widget::text::body("  Filtro:").into(),
        filter_btn(
            format!("Todos ({total_svcs})"),
            HomelabServiceFilter::All,
            app.homelab_service_filter,
        ),
        filter_btn(
            format!("Online ({online_svcs})"),
            HomelabServiceFilter::Online,
            app.homelab_service_filter,
        ),
        filter_btn(
            format!("Atenção/Offline ({attention_total})"),
            HomelabServiceFilter::Attention,
            app.homelab_service_filter,
        ),
    ]);

    let domain = if app.snapshot.homelab_domain.is_empty() {
        "pk.local"
    } else {
        app.snapshot.homelab_domain.as_str()
    };

    let mut service_cards: Vec<Element<'_, Message>> = Vec::with_capacity(HOMELAB_WEB_SERVICES.len());
    for svc in HOMELAB_WEB_SERVICES {
        let health_opt = health_map.get(svc.subdomain).copied();
        let state = health_opt.map(|h| h.state);

        match app.homelab_service_filter {
            HomelabServiceFilter::Online if state != Some(ServiceHealthState::Online) => continue,
            HomelabServiceFilter::Attention
                if !matches!(
                    state,
                    Some(ServiceHealthState::Attention) | Some(ServiceHealthState::Offline)
                ) =>
            {
                continue;
            }
            _ => {}
        }

        let (dot_col, status_txt) = match health_opt {
            Some(h) => {
                let col = match h.state {
                    ServiceHealthState::Online => charts::COLOR_GREEN,
                    ServiceHealthState::Attention => charts::COLOR_AMBER,
                    ServiceHealthState::Offline => charts::COLOR_RED,
                };
                (col, h.detail.clone())
            }
            None => (charts::COLOR_MUTED, "Sondando...".to_string()),
        };

        let hist: Vec<f32> = app
            .telemetry
            .homelab_service_latencies
            .get(svc.subdomain)
            .map(|dq| dq.iter().copied().collect())
            .unwrap_or_default();
        let hist_max = hist.iter().copied().fold(30.0_f32, f32::max);

        let url = match app.homelab_address_mode {
            HomelabAddressMode::Dns => format!("https://{}.{domain}", svc.subdomain),
            HomelabAddressMode::Ip => {
                if svc.port == 80 {
                    format!("http://{active_host}")
                } else {
                    format!("http://{active_host}:{}", svc.port)
                }
            }
        };
        let btn_label = match app.homelab_address_mode {
            HomelabAddressMode::Dns => format!("Abrir {}", svc.subdomain),
            HomelabAddressMode::Ip => format!("Abrir :{}", svc.port),
        };

        let card = charts::metric_card(
            widget::column::with_capacity(3)
                .spacing(6)
                .push(
                    widget::row::with_capacity(3)
                        .spacing(6)
                        .align_y(Alignment::Center)
                        .push(charts::status_dot(dot_col, 9.0))
                        .push(widget::text::body(svc.name).width(Length::Fill))
                        .push(
                            widget::text::caption(status_txt)
                                .class(cosmic::theme::Text::Color(dot_col)),
                        ),
                )
                .push(charts::sparkline(
                    hist,
                    hist_max,
                    dot_col,
                    Length::Fill,
                    26.0,
                ))
                .push(
                    widget::button::standard(btn_label)
                        .width(Length::Fill)
                        .on_press(Message::LaunchUrl(url)),
                ),
            Length::Fixed(215.0),
        );
        service_cards.push(card);
    }

    let services_grid: Element<'_, Message> = if service_cards.is_empty() {
        widget::container(widget::text::caption(
            "Nenhum serviço corresponde ao filtro selecionado.",
        ))
        .padding(12)
        .into()
    } else {
        ui::wrap_row(service_cards)
    };

    let web_section = settings::section()
        .title("Monitor & Acessos Web Rápidos (22 Serviços)")
        .add(widget::container(net_row).padding([6, 10]))
        .add(widget::container(services_grid).padding([6, 10]));

    let restore_service_row = widget::row::with_capacity(2)
        .spacing(space_s)
        .align_y(Alignment::Center)
        .push(
            widget::text_input("immich, jellyfin, nextcloud, ha...", &app.homelab_service_input)
                .on_input(Message::HomelabServiceInputChanged)
                .width(Length::Fixed(240.0)),
        )
        .push(
            widget::button::suggested("Restaurar Serviço")
                .on_press(Message::RunHomelabRestoreService),
        );

    let quick_restore_sec = settings::section()
        .title("Restauração Direcionada")
        .add(
            settings::item::builder("Restaurar Serviço Específico")
                .description("Executa homelab_restaurar_servicos.sh --service <nome> via SSH.")
                .control(restore_service_row),
        );

    let mut col = widget::column::with_capacity(12)
        .spacing(space_m)
        .push(header)
        .push(top_telemetry_row);

    // Banner de Atenção (exibido somente quando há serviços offline/lentos/5xx, containers instáveis ou discos >= 85%)
    if !alert_items.is_empty() {
        let pills: Vec<Element<'_, Message>> = alert_items
            .into_iter()
            .take(10)
            .map(|(txt, col)| charts::status_pill(txt, col))
            .collect();
        let alert_card = charts::metric_card(
            widget::column::with_capacity(2)
                .spacing(8)
                .push(
                    widget::row::with_capacity(3)
                        .spacing(8)
                        .align_y(Alignment::Center)
                        .push(charts::status_dot(charts::COLOR_AMBER, 10.0))
                        .push(
                            widget::text::title4("Itens que Precisam de Atenção")
                                .width(Length::Fill),
                        )
                        .push(
                            widget::button::standard("Auditar Quedas")
                                .on_press(Message::RunHomelabAction("hl_quedas".to_string())),
                        ),
                )
                .push(ui::wrap_row(pills)),
            Length::Fill,
        );
        col = col.push(alert_card);
    }

    col = col.push(web_section).push(quick_restore_sec);

    let groups = [
        "Saúde & Diagnóstico",
        "Recuperação & Manutenção",
        "Stacks Docker",
        "Backups & Rollback",
    ];

    for group_name in groups {
        let mut sec = settings::section().title(group_name);
        for act in HOMELAB_UTIL_ACTIONS.iter().filter(|a| a.group == group_name) {
            let desc = if act.interactive {
                format!("{} (Interativo no Console PTY)", act.subtitle)
            } else {
                act.subtitle.to_string()
            };
            sec = sec.add(
                settings::item::builder(act.title)
                    .description(desc)
                    .control(
                        widget::button::standard("Executar")
                            .on_press(Message::RunHomelabAction(act.id.to_string())),
                    ),
            );
        }
        col = col.push(sec);
    }

    let setup_toggle = settings::section()
        .title("Provisionamento Base do Servidor (scripts/setup/)")
        .add(
            settings::item::builder("Exibir Módulos de Setup do umbrelOS (01..07)")
                .description("Módulos de instalação inicial do servidor (rodar apenas em manutenção/setup).")
                .control(
                    widget::toggler(app.show_homelab_setup)
                        .on_toggle(Message::ToggleHomelabSetupSection),
                ),
        );
    col = col.push(setup_toggle);

    if app.show_homelab_setup {
        let mut setup_sec = settings::section().title("Módulos Setup umbrelOS");
        for act in HOMELAB_SETUP_MODULES {
            setup_sec = setup_sec.add(
                settings::item::builder(act.title)
                    .description(act.subtitle)
                    .control(
                        widget::button::destructive("Executar Setup")
                            .on_press(Message::RunHomelabAction(act.id.to_string())),
                    ),
            );
        }
        col = col.push(setup_sec);
    }

    ui::page_scroll(col)
}

fn net_btn(
    label: &'static str,
    target: HomelabNetworkMode,
    active: HomelabNetworkMode,
) -> Element<'static, Message> {
    if target == active {
        widget::button::suggested(label)
            .on_press(Message::SetHomelabNetworkMode(target))
            .into()
    } else {
        widget::button::standard(label)
            .on_press(Message::SetHomelabNetworkMode(target))
            .into()
    }
}

fn addr_btn(
    label: &'static str,
    target: HomelabAddressMode,
    active: HomelabAddressMode,
) -> Element<'static, Message> {
    if target == active {
        widget::button::suggested(label)
            .on_press(Message::SetHomelabAddressMode(target))
            .into()
    } else {
        widget::button::standard(label)
            .on_press(Message::SetHomelabAddressMode(target))
            .into()
    }
}

fn filter_btn<'a>(
    label: String,
    target: HomelabServiceFilter,
    active: HomelabServiceFilter,
) -> Element<'a, Message> {
    if target == active {
        widget::button::suggested(label)
            .on_press(Message::SetHomelabServiceFilter(target))
            .into()
    } else {
        widget::button::standard(label)
            .on_press(Message::SetHomelabServiceFilter(target))
            .into()
    }
}
