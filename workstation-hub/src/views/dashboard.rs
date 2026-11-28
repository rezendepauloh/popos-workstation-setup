use crate::app::{AppModel, Message, Page, TestTarget};
use crate::models::catalog::SETUP_MODULES;
use crate::views::{charts, ui};
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget::{self, settings};

pub fn view(app: &AppModel) -> Element<'_, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let space_m = cosmic::theme::spacing().space_m;
    let hw = &app.snapshot.hardware_info;
    let tel = &app.telemetry;

    let completed = SETUP_MODULES
        .iter()
        .filter(|m| app.snapshot.completed_flags.contains(m.flag_name))
        .count();
    let total = SETUP_MODULES.len().max(1);
    let setup_frac = completed as f32 / total as f32;

    let running_containers = app
        .snapshot
        .docker_info
        .containers
        .iter()
        .filter(|c| c.running)
        .count();
    let total_containers = app.snapshot.docker_info.containers.len();
    let docker_frac = if total_containers > 0 {
        running_containers as f32 / total_containers as f32
    } else {
        0.0
    };

    let online_hosts = app
        .snapshot
        .network_info
        .hosts
        .iter()
        .filter(|h| h.online)
        .count();
    let total_hosts = app.snapshot.network_info.hosts.len();
    let net_frac = if total_hosts > 0 {
        online_hosts as f32 / total_hosts as f32
    } else {
        0.0
    };

    let header = widget::row::with_capacity(2)
        .spacing(space_s)
        .align_y(Alignment::Center)
        .push(widget::text::title2("Central da Workstation & Homelab").width(Length::Fill))
        .push(
            widget::button::standard(if app.is_probing {
                "Sondando..."
            } else {
                "Atualizar Painel"
            })
            .on_press(Message::RefreshSnapshot),
        );

    // ========================================================================
    // 1. Linha de Sparklines ao Vivo (CPU, RAM, GPU, Rede)
    // ========================================================================
    let cpu_color = if hw.cpu_percent >= 85.0 {
        charts::COLOR_RED
    } else if hw.cpu_percent >= 65.0 {
        charts::COLOR_AMBER
    } else {
        charts::COLOR_CYAN
    };
    let cpu_sub = hw
        .cpu_temp_c
        .map(|t| format!("{t:.0}°C · load {:.2}", hw.cpu_load_1m))
        .unwrap_or_else(|| format!("load {:.2}", hw.cpu_load_1m));
    let cpu_card = charts::metric_card(
        widget::column::with_capacity(3)
            .spacing(6)
            .push(
                widget::row::with_capacity(2)
                    .align_y(Alignment::Center)
                    .push(widget::text::caption("CPU").width(Length::Fill))
                    .push(
                        widget::text::title4(format!("{:.0}%", hw.cpu_percent))
                            .class(cosmic::theme::Text::Color(cpu_color)),
                    ),
            )
            .push(widget::text::caption(cpu_sub))
            .push(charts::sparkline(
                tel.cpu_pct.iter().copied().collect(),
                100.0,
                cpu_color,
                Length::Fill,
                42.0,
            )),
        Length::Fill,
    );

    let ram_color = if hw.ram_percent >= 85.0 {
        charts::COLOR_RED
    } else if hw.ram_percent >= 70.0 {
        charts::COLOR_AMBER
    } else {
        charts::COLOR_PURPLE
    };
    let ram_card = charts::metric_card(
        widget::column::with_capacity(3)
            .spacing(6)
            .push(
                widget::row::with_capacity(2)
                    .align_y(Alignment::Center)
                    .push(widget::text::caption("RAM").width(Length::Fill))
                    .push(
                        widget::text::title4(format!("{:.0}%", hw.ram_percent))
                            .class(cosmic::theme::Text::Color(ram_color)),
                    ),
            )
            .push(widget::text::caption(format!(
                "{:.1} / {:.1} GiB",
                hw.ram_used_gib, hw.ram_total_gib
            )))
            .push(charts::sparkline(
                tel.ram_pct.iter().copied().collect(),
                100.0,
                ram_color,
                Length::Fill,
                42.0,
            )),
        Length::Fill,
    );

    let gpu_color = if hw.gpu_detected {
        charts::COLOR_GREEN
    } else {
        charts::COLOR_MUTED
    };
    let gpu_val_str = if hw.gpu_detected {
        format!("{:.0}%", hw.gpu_util_percent)
    } else {
        "—".to_string()
    };
    let gpu_sub = if hw.gpu_detected {
        let t = hw
            .gpu_temp_c
            .map(|c| format!("{c:.0}°C"))
            .unwrap_or_else(|| "—".to_string());
        format!("{t} · {:.0} MiB", hw.gpu_vram_used_mib)
    } else {
        "Sem GPU NVIDIA".to_string()
    };
    let gpu_card = charts::metric_card(
        widget::column::with_capacity(3)
            .spacing(6)
            .push(
                widget::row::with_capacity(2)
                    .align_y(Alignment::Center)
                    .push(widget::text::caption("GPU").width(Length::Fill))
                    .push(
                        widget::text::title4(gpu_val_str)
                            .class(cosmic::theme::Text::Color(gpu_color)),
                    ),
            )
            .push(widget::text::caption(gpu_sub))
            .push(charts::sparkline(
                tel.gpu_util_pct.iter().copied().collect(),
                100.0,
                gpu_color,
                Length::Fill,
                42.0,
            )),
        Length::Fill,
    );

    let net_card = charts::metric_card(
        widget::column::with_capacity(3)
            .spacing(6)
            .push(
                widget::row::with_capacity(2)
                    .align_y(Alignment::Center)
                    .push(widget::text::caption("Rede RX/TX").width(Length::Fill))
                    .push(
                        widget::button::standard("Monitor")
                            .on_press(Message::NavigateTo(Page::System)),
                    ),
            )
            .push(widget::text::caption(format!(
                "↓ {} · ↑ {}",
                charts::format_rate_kib(hw.net_rx_kib_s),
                charts::format_rate_kib(hw.net_tx_kib_s)
            )))
            .push(charts::dual_area_chart(
                tel.net_rx_kib_s.iter().copied().collect(),
                charts::COLOR_CYAN,
                tel.net_tx_kib_s.iter().copied().collect(),
                charts::COLOR_AMBER,
                16.0,
                42.0,
                None,
            )),
        Length::Fill,
    );

    let sparklines_row = widget::row::with_capacity(4)
        .spacing(12)
        .push(cpu_card)
        .push(ram_card)
        .push(gpu_card)
        .push(net_card);

    // ========================================================================
    // 2. Linha de Medidores Circulares (Setup, Docker, Rede & Homelab)
    // ========================================================================
    let setup_gauge_card = charts::metric_card(
        widget::row::with_capacity(2)
            .spacing(12)
            .align_y(Alignment::Center)
            .push(charts::donut_gauge(
                setup_frac,
                charts::COLOR_PURPLE,
                format!("{:.0}%", setup_frac * 100.0),
                format!("{completed}/{total}"),
                74.0,
            ))
            .push(
                widget::column::with_capacity(3)
                    .spacing(4)
                    .width(Length::Fill)
                    .push(widget::text::title4("Pós-Formatação"))
                    .push(widget::text::caption(format!(
                        "{completed} de {total} módulos concluídos"
                    )))
                    .push(
                        widget::button::standard("Abrir Setup")
                            .on_press(Message::NavigateTo(Page::Setup)),
                    ),
            ),
        Length::Fill,
    );

    let docker_color = if app.snapshot.docker_active {
        charts::COLOR_CYAN
    } else {
        charts::COLOR_MUTED
    };
    let docker_sub = match (app.snapshot.docker_active, app.snapshot.winapps_running) {
        (true, true) => "Ativo · WinApps VM rodando",
        (true, false) => "Ativo · WinApps parada",
        (false, _) => "Daemon inativo / sob demanda",
    };
    let docker_gauge_card = charts::metric_card(
        widget::row::with_capacity(2)
            .spacing(12)
            .align_y(Alignment::Center)
            .push(charts::donut_gauge(
                docker_frac,
                docker_color,
                format!("{running_containers}/{total_containers}"),
                "Ativos",
                74.0,
            ))
            .push(
                widget::column::with_capacity(3)
                    .spacing(4)
                    .width(Length::Fill)
                    .push(widget::text::title4("Docker & WinApps"))
                    .push(widget::text::caption(docker_sub))
                    .push(
                        widget::button::standard("Abrir Docker")
                            .on_press(Message::NavigateTo(Page::Docker)),
                    ),
            ),
        Length::Fill,
    );

    let active_host = app.active_homelab_host();
    let (homelab_txt, homelab_col) = match app.snapshot.homelab_online {
        None => ("Verificando...".to_string(), charts::COLOR_AMBER),
        Some(true) => (format!("Online ({active_host})"), charts::COLOR_GREEN),
        Some(false) => (format!("Offline ({active_host})"), charts::COLOR_RED),
    };
    let net_gauge_card = charts::metric_card(
        widget::row::with_capacity(2)
            .spacing(12)
            .align_y(Alignment::Center)
            .push(charts::donut_gauge(
                net_frac,
                charts::COLOR_GREEN,
                format!("{online_hosts}/{total_hosts}"),
                "Online",
                74.0,
            ))
            .push(
                widget::column::with_capacity(3)
                    .spacing(4)
                    .width(Length::Fill)
                    .push(widget::text::title4("Rede & Homelab"))
                    .push(charts::status_pill(homelab_txt, homelab_col))
                    .push(
                        widget::button::standard("Abrir Rede")
                            .on_press(Message::NavigateTo(Page::Network)),
                    ),
            ),
        Length::Fill,
    );

    let gauges_row = widget::row::with_capacity(3)
        .spacing(12)
        .push(setup_gauge_card)
        .push(docker_gauge_card)
        .push(net_gauge_card);

    // ========================================================================
    // 3. Status Complementar, Ações Rápidas e Repositórios
    // ========================================================================
    let adb_pill = if app.snapshot.adb_devices.is_empty() {
        charts::status_pill("Nenhum celular conectado", charts::COLOR_MUTED)
    } else {
        charts::status_pill(
            format!("Conectado: {}", app.snapshot.adb_devices.join(", ")),
            charts::COLOR_GREEN,
        )
    };

    let vpn_pill = match &app.snapshot.vpn_mpms_ip {
        Some(ip) => charts::status_pill(format!("MPMS: {ip}"), charts::COLOR_GREEN),
        None => charts::status_pill("MPMS: Desconectada", charts::COLOR_MUTED),
    };
    let ts_pill = match &app.snapshot.tailscale_ip {
        Some(ip) => charts::status_pill(format!("Tailscale: {ip}"), charts::COLOR_CYAN),
        None => charts::status_pill("Tailscale: Offline", charts::COLOR_MUTED),
    };

    let status_section = settings::section()
        .title("Resumo do Ecossistema")
        .add(
            settings::item::builder("VPNs & Conectividade").control(
                widget::row::with_capacity(2)
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(vpn_pill)
                    .push(ts_pill),
            ),
        )
        .add(
            settings::item::builder("Dispositivo Android (ADB)").control(adb_pill),
        )
        .add(
            settings::item::builder("Google Antigravity IDE")
                .control(widget::text::body(app.snapshot.antigravity_version.clone())),
        );

    let quick_actions = settings::section()
        .title("Ações Rápidas")
        .add(
            settings::item::builder("Reparar IDEs (Antigravity & VS Code)")
                .description("Limpa locks residuais, caches Dawn/GPU e reaplica flags Wayland.")
                .control(
                    widget::button::suggested("Reparar IDEs")
                        .on_press(Message::RunLocalUtil("repair_ides".to_string())),
                ),
        )
        .add(
            settings::item::builder("Executar Suíte de Testes Pop!_OS")
                .description("Valida scripts Bash, daemons Python, segurança e módulos (tests/run_all.py).")
                .control(
                    widget::button::standard("Rodar Testes")
                        .on_press(Message::RunTestTarget(TestTarget::PoposFull)),
                ),
        )
        .add(
            settings::item::builder("Saúde & Hardware do Homelab")
                .description("Coleta CPU, temperatura, RAM, montagens, SMART dos 3 HDs e stacks via SSH.")
                .control(
                    widget::button::standard("Painel de Saúde")
                        .on_press(Message::RunHomelabAction("hl_dashboard".to_string())),
                ),
        )
        .add(
            settings::item::builder("Verificar Quedas no Homelab")
                .description("Audita erros EIO, containers reiniciando e falhas HTTP 502/503/504.")
                .control(
                    widget::button::standard("Verificar Quedas")
                        .on_press(Message::RunHomelabAction("hl_quedas".to_string())),
                ),
        )
        .add(
            settings::item::builder("Terminal SSH Direto (Homelab)")
                .description("Abre uma sessão SSH no cosmic-term para o servidor umbrelOS.")
                .control(
                    widget::button::standard("Abrir SSH")
                        .on_press(Message::OpenHomelabSshTerminal),
                ),
        );

    let repos_section = settings::section()
        .title("Repositórios Conectados")
        .add(
            settings::item::builder("popos-workstation-setup")
                .description(app.paths.popos_repo.to_string_lossy().to_string())
                .control(
                    widget::button::standard("Abrir Pasta")
                        .on_press(Message::OpenLocalFolder(app.paths.popos_repo.clone())),
                ),
        )
        .add(
            settings::item::builder("umbrelos-scripts (Homelab)")
                .description(app.paths.homelab_repo.to_string_lossy().to_string())
                .control(
                    widget::button::standard("Abrir Pasta")
                        .on_press(Message::OpenLocalFolder(app.paths.homelab_repo.clone())),
                ),
        );

    let body = widget::column::with_capacity(6)
        .spacing(space_m)
        .push(header)
        .push(sparklines_row)
        .push(gauges_row)
        .push(status_section)
        .push(quick_actions)
        .push(repos_section);

    ui::page_scroll(body)
}
