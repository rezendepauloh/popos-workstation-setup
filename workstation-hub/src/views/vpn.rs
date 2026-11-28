use crate::app::{AppModel, Message};
use crate::views::{charts, ui};
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget::{self, settings};

pub fn view(app: &AppModel) -> Element<'_, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let space_m = cosmic::theme::spacing().space_m;
    let hw = &app.snapshot.hardware_info;
    let tel = &app.telemetry;
    let net = &app.snapshot.network_info;

    let mpms_online = app.snapshot.vpn_mpms_ip.is_some();
    let ts_online = app.snapshot.tailscale_ip.is_some();

    let header = widget::row::with_capacity(2)
        .spacing(space_s)
        .align_y(Alignment::Center)
        .push(widget::text::title2("Central de VPNs (MPMS & Tailscale)").width(Length::Fill))
        .push(widget::button::standard("Atualizar Status").on_press(Message::RefreshSnapshot));

    // ========================================================================
    // 1. Cards Visuais dos Túneis (Donut + Status + Tráfego RX/TX ao Vivo)
    // ========================================================================
    let mpms_col = if mpms_online {
        charts::COLOR_GREEN
    } else {
        charts::COLOR_RED
    };
    let mpms_rx: Vec<f32> = tel.vpn_mpms_rx_kib_s.iter().copied().collect();
    let mpms_tx: Vec<f32> = tel.vpn_mpms_tx_kib_s.iter().copied().collect();
    let mpms_max = mpms_rx
        .iter()
        .chain(mpms_tx.iter())
        .copied()
        .fold(8.0_f32, f32::max);

    let mpms_card = charts::metric_card(
        widget::column::with_capacity(2)
            .spacing(10)
            .push(
                widget::row::with_capacity(2)
                    .spacing(14)
                    .align_y(Alignment::Center)
                    .push(charts::donut_gauge(
                        if mpms_online { 1.0 } else { 0.0 },
                        mpms_col,
                        if mpms_online { "ON" } else { "OFF" },
                        "ppp0",
                        76.0,
                    ))
                    .push(
                        widget::column::with_capacity(3)
                            .spacing(6)
                            .width(Length::Fill)
                            .push(widget::text::title4("VPN Corporativa MPMS"))
                            .push(charts::status_pill(
                                match &app.snapshot.vpn_mpms_ip {
                                    Some(ip) => format!("Online · IP {ip}"),
                                    None => "Offline / Desconectada".to_string(),
                                },
                                mpms_col,
                            ))
                            .push(ui::wrap_row(vec![
                                charts::status_pill(
                                    format!("↓ {}", charts::format_rate_kib(hw.vpn_mpms_rx_kib_s)),
                                    charts::COLOR_CYAN,
                                ),
                                charts::status_pill(
                                    format!("↑ {}", charts::format_rate_kib(hw.vpn_mpms_tx_kib_s)),
                                    charts::COLOR_AMBER,
                                ),
                            ])),
                    ),
            )
            .push(charts::dual_area_chart(
                mpms_rx,
                charts::COLOR_CYAN,
                mpms_tx,
                charts::COLOR_AMBER,
                8.0,
                64.0,
                Some(charts::format_rate_kib(mpms_max)),
            )),
        Length::Fill,
    );

    // Tailscale Card
    let ts_peers_total = net.tailscale_peers.len();
    let ts_peers_online = net
        .tailscale_peers
        .iter()
        .filter(|p| !p.status.to_ascii_lowercase().contains("offline"))
        .count();
    let ts_col = if ts_online {
        charts::COLOR_GREEN
    } else {
        charts::COLOR_RED
    };
    let ts_donut_frac = if !ts_online {
        0.0
    } else if ts_peers_total > 0 {
        ts_peers_online as f32 / ts_peers_total as f32
    } else {
        1.0
    };
    let ts_donut_main = if !ts_online {
        "OFF".to_string()
    } else if ts_peers_total > 0 {
        format!("{ts_peers_online}/{ts_peers_total}")
    } else {
        "ON".to_string()
    };
    let ts_donut_sub = if ts_online && ts_peers_total > 0 {
        "Nós"
    } else {
        "Mesh"
    };

    let ts_rx: Vec<f32> = tel.vpn_ts_rx_kib_s.iter().copied().collect();
    let ts_tx: Vec<f32> = tel.vpn_ts_tx_kib_s.iter().copied().collect();
    let ts_max = ts_rx
        .iter()
        .chain(ts_tx.iter())
        .copied()
        .fold(8.0_f32, f32::max);

    let ts_card = charts::metric_card(
        widget::column::with_capacity(2)
            .spacing(10)
            .push(
                widget::row::with_capacity(2)
                    .spacing(14)
                    .align_y(Alignment::Center)
                    .push(charts::donut_gauge(
                        ts_donut_frac,
                        ts_col,
                        ts_donut_main,
                        ts_donut_sub,
                        76.0,
                    ))
                    .push(
                        widget::column::with_capacity(3)
                            .spacing(6)
                            .width(Length::Fill)
                            .push(widget::text::title4("Tailscale Mesh (WireGuard)"))
                            .push(charts::status_pill(
                                match &app.snapshot.tailscale_ip {
                                    Some(ip) => format!("Online · IP {ip}"),
                                    None => "Offline / Desconectado".to_string(),
                                },
                                ts_col,
                            ))
                            .push(ui::wrap_row(vec![
                                charts::status_pill(
                                    format!("↓ {}", charts::format_rate_kib(hw.vpn_ts_rx_kib_s)),
                                    charts::COLOR_CYAN,
                                ),
                                charts::status_pill(
                                    format!("↑ {}", charts::format_rate_kib(hw.vpn_ts_tx_kib_s)),
                                    charts::COLOR_AMBER,
                                ),
                            ])),
                    ),
            )
            .push(charts::dual_area_chart(
                ts_rx,
                charts::COLOR_CYAN,
                ts_tx,
                charts::COLOR_AMBER,
                8.0,
                64.0,
                Some(charts::format_rate_kib(ts_max)),
            )),
        Length::Fill,
    );

    let tunnels_row = widget::row::with_capacity(2)
        .spacing(12)
        .push(mpms_card)
        .push(ts_card);

    // ========================================================================
    // 2. Controles VPN Corporativa MPMS
    // ========================================================================
    let mpms_pill = match &app.snapshot.vpn_mpms_ip {
        Some(ip) => charts::status_pill(format!("Conectado (ppp0 · IP: {ip})"), charts::COLOR_GREEN),
        None => charts::status_pill("Desconectado", charts::COLOR_RED),
    };

    let mpms_controls = ui::wrap_row(vec![
        ui::btn_suggested("Conectar VPN MPMS", Message::ConnectVpnMpms).into(),
        ui::btn_destructive("Desconectar", Message::StopRunningProcess).into(),
    ]);

    let mpms_sec = settings::section()
        .title("VPN Corporativa MPMS (FortiGate / openfortivpn)")
        .add(settings::item::builder("Status do Túnel").control(mpms_pill))
        .add(
            settings::item::builder("Token / OTP 2FA")
                .description("Código 2FA de 6 dígitos do aplicativo autenticador.")
                .control(
                    widget::text_input("Digite o código OTP...", &app.vpn_otp_input)
                        .on_input(Message::VpnOtpChanged)
                        .on_submit(|_| Message::ConnectVpnMpms)
                        .width(Length::Fixed(220.0)),
                ),
        )
        .add(
            settings::item::builder("Senha MPMS (Opcional)")
                .description("Preencha apenas se o helper não possuir senha salva.")
                .control(
                    widget::text_input("Senha (opcional)", &app.vpn_pass_input)
                        .on_input(Message::VpnPassChanged)
                        .password()
                        .width(Length::Fixed(220.0)),
                ),
        )
        .add(
            settings::item::builder("Ação")
                .description("Abre o painel colorido /usr/local/bin/vpn-mpms em uma janela dedicada do cosmic-term.")
                .control(mpms_controls),
        );

    // ========================================================================
    // 3. Controles Tailscale & Latência dos Nós da Malha
    // ========================================================================
    let ts_pill = match &app.snapshot.tailscale_ip {
        Some(ip) => charts::status_pill(format!("Conectado (IP: {ip})"), charts::COLOR_GREEN),
        None => charts::status_pill("Desconectado", charts::COLOR_RED),
    };

    let ts_controls = ui::wrap_row(vec![
        ui::btn_suggested("Conectar", Message::RunTailscale("up".to_string())).into(),
        ui::btn_destructive("Desconectar", Message::RunTailscale("down".to_string())).into(),
        ui::btn_standard("Ver Status", Message::RunTailscale("status".to_string())).into(),
    ]);

    let mut ts_sec = settings::section()
        .title("Tailscale Mesh VPN (WireGuard)")
        .add(settings::item::builder("Status da Rede").control(ts_pill))
        .add(
            settings::item::builder("Controle Rápido")
                .description("Gerencia a conexão ponto-a-ponto entre Pop!_OS e Homelab.")
                .control(ts_controls),
        );

    // Latência dos hosts Tailscale monitorados (com mini-sparkline)
    let ts_hosts: Vec<_> = net
        .hosts
        .iter()
        .filter(|h| h.network_type == "Tailscale")
        .collect();
    if !ts_hosts.is_empty() {
        for h in ts_hosts {
            let col = charts::color_for_latency(h.latency_val_ms, h.online);
            let hist: Vec<f32> = tel
                .host_latencies
                .get(&h.label)
                .map(|dq| dq.iter().copied().collect())
                .unwrap_or_default();
            let hist_max = hist.iter().copied().fold(25.0_f32, f32::max);
            ts_sec = ts_sec.add(settings::item_row(vec![
                widget::column::with_capacity(2)
                    .spacing(2)
                    .width(Length::Fill)
                    .push(widget::text::body(h.label.clone()))
                    .push(widget::text::caption(h.host.clone()))
                    .into(),
                charts::sparkline(hist, hist_max, col, Length::Fixed(90.0), 24.0),
                charts::status_pill(
                    if h.online {
                        format!("Online · {}", h.latency_ms)
                    } else {
                        h.latency_ms.clone()
                    },
                    col,
                ),
            ]));
        }
    }

    let col = widget::column::with_capacity(4)
        .spacing(space_m)
        .push(header)
        .push(tunnels_row)
        .push(mpms_sec)
        .push(ts_sec);

    ui::page_scroll(col)
}
