use crate::app::{AppModel, Message};
use crate::views::{charts, ui};
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget::{self, settings};

pub fn view(app: &AppModel) -> Element<'_, Message> {
    let net = &app.snapshot.network_info;
    let hw = &app.snapshot.hardware_info;
    let tel = &app.telemetry;

    let online_count = net.hosts.iter().filter(|h| h.online).count();
    let total_count = net.hosts.len();
    let online_frac = if total_count > 0 {
        online_count as f32 / total_count as f32
    } else {
        0.0
    };

    let latencies: Vec<f32> = net
        .hosts
        .iter()
        .filter_map(|h| if h.online { h.latency_val_ms } else { None })
        .collect();
    let avg_latency = if latencies.is_empty() {
        None
    } else {
        Some(latencies.iter().sum::<f32>() / latencies.len() as f32)
    };
    let max_latency_scale = latencies
        .iter()
        .copied()
        .fold(60.0_f32, f32::max);

    let header = widget::row::with_capacity(3)
        .spacing(12)
        .align_y(Alignment::Center)
        .push(widget::text::title2("Monitoramento de Rede (LAN + Tailscale)"))
        .push(widget::space::horizontal())
        .push(widget::button::standard("Atualizar Latência & Scan").on_press(Message::RefreshSnapshot));

    // ========================================================================
    // 0. Cards Visuais: Disponibilidade + Tráfego RX/TX ao Vivo
    // ========================================================================
    let avail_card = charts::metric_card(
        widget::row::with_capacity(2)
            .spacing(12)
            .align_y(Alignment::Center)
            .push(charts::donut_gauge(
                online_frac,
                charts::COLOR_GREEN,
                format!("{online_count}/{total_count}"),
                "Online",
                76.0,
            ))
            .push(
                widget::column::with_capacity(3)
                    .spacing(6)
                    .width(Length::Fill)
                    .push(widget::text::title4("Disponibilidade & Latência"))
                    .push(widget::text::caption(match avg_latency {
                        Some(avg) => format!(
                            "Latência média: {avg:.1} ms · Tailscale peers: {}",
                            net.tailscale_peers.len()
                        ),
                        None => format!("Aguardando ping... · Tailscale peers: {}", net.tailscale_peers.len()),
                    }))
                    .push(ui::wrap_row(vec![
                        charts::status_pill(
                            format!("Online: {online_count}"),
                            charts::COLOR_GREEN,
                        ),
                        charts::status_pill(
                            format!("Offline: {}", total_count.saturating_sub(online_count)),
                            if total_count > online_count {
                                charts::COLOR_RED
                            } else {
                                charts::COLOR_MUTED
                            },
                        ),
                    ])),
            ),
        Length::Fill,
    );

    let rx_series: Vec<f32> = tel.net_rx_kib_s.iter().copied().collect();
    let tx_series: Vec<f32> = tel.net_tx_kib_s.iter().copied().collect();
    let max_net = rx_series
        .iter()
        .chain(tx_series.iter())
        .copied()
        .fold(16.0_f32, f32::max);
    let traffic_card = charts::metric_card(
        widget::column::with_capacity(2)
            .spacing(6)
            .push(
                widget::row::with_capacity(4)
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(widget::text::title4("Tráfego Local"))
                    .push(widget::space::horizontal())
                    .push(charts::status_pill(
                        format!("↓ {}", charts::format_rate_kib(hw.net_rx_kib_s)),
                        charts::COLOR_CYAN,
                    ))
                    .push(charts::status_pill(
                        format!("↑ {}", charts::format_rate_kib(hw.net_tx_kib_s)),
                        charts::COLOR_AMBER,
                    )),
            )
            .push(charts::dual_area_chart(
                rx_series,
                charts::COLOR_CYAN,
                tx_series,
                charts::COLOR_AMBER,
                16.0,
                64.0,
                Some(charts::format_rate_kib(max_net)),
            )),
        Length::Fill,
    );

    let summary_row = widget::row::with_capacity(2)
        .spacing(12)
        .push(avail_card)
        .push(traffic_card);

    // ========================================================================
    // 1. Dispositivos Monitorados (Barras de Latência + Sparkline)
    // ========================================================================
    let mut hosts_sec = settings::section().title(format!(
        "Dispositivos & Serviços Monitorados ({online_count}/{total_count} online)"
    ));

    if net.hosts.is_empty() {
        hosts_sec = hosts_sec.add(settings::item(
            "Aguardando coleta...",
            widget::text::caption("Clique em Atualizar Latência & Scan para verificar a rede."),
        ));
    } else {
        for h in &net.hosts {
            let lat_color = charts::color_for_latency(h.latency_val_ms, h.online);
            let bar_frac = if h.online {
                let v = h.latency_val_ms.unwrap_or(1.0);
                (v / max_latency_scale).clamp(0.04, 1.0)
            } else {
                0.0
            };
            let hist: Vec<f32> = tel
                .host_latencies
                .get(&h.label)
                .map(|dq| dq.iter().copied().collect())
                .unwrap_or_default();
            let hist_max = hist.iter().copied().fold(20.0_f32, f32::max);

            let status_txt = if h.online {
                h.latency_ms.clone()
            } else {
                h.latency_ms.clone()
            };
            let title = format!("[{}] {}", h.network_type, h.label);
            let sub = format!("Host: {}", h.host);

            hosts_sec = hosts_sec.add(settings::item_row(vec![
                widget::column::with_capacity(2)
                    .spacing(2)
                    .width(Length::FillPortion(4))
                    .push(widget::text::body(title))
                    .push(widget::text::caption(sub))
                    .into(),
                widget::container(charts::usage_bar(bar_frac, lat_color, 8.0))
                    .width(Length::FillPortion(3))
                    .align_y(Alignment::Center)
                    .into(),
                charts::sparkline(hist, hist_max, lat_color, Length::Fixed(86.0), 26.0),
                charts::status_pill(status_txt, lat_color),
            ]));
        }
    }

    // ========================================================================
    // 2. Ferramentas de Diagnóstico Rápido
    // ========================================================================
    let tools_sec = settings::section()
        .title("Diagnóstico & Descoberta de Rede")
        .add(
            widget::container(ui::wrap_row(vec![
                ui::btn_suggested(
                    "Varrer Rede Local (Ping Sweep)",
                    Message::RunNetworkAction("lan_sweep".to_string()),
                )
                .into(),
                ui::btn_standard(
                    "Testar DNS & Internet",
                    Message::RunNetworkAction("dns_check".to_string()),
                )
                .into(),
                ui::btn_standard(
                    "Portas Abertas (ss)",
                    Message::RunNetworkAction("listening_ports".to_string()),
                )
                .into(),
                ui::btn_standard(
                    "Tailscale Status Completo",
                    Message::RunNetworkAction("tailscale_status".to_string()),
                )
                .into(),
            ]))
            .padding([8, 12]),
        );

    // ========================================================================
    // 3. Nós da Malha Tailscale
    // ========================================================================
    let mut ts_sec = settings::section().title("Nós na Rede Tailscale (Mesh VPN)");
    if net.tailscale_peers.is_empty() {
        ts_sec = ts_sec.add(settings::item(
            "Tailscale",
            widget::text::caption("Nenhum nó retornado (Tailscale desconectado ou sem resposta)."),
        ));
    } else {
        for p in &net.tailscale_peers {
            let is_offline = p.status.to_ascii_lowercase().contains("offline");
            let col = if is_offline {
                charts::COLOR_MUTED
            } else {
                charts::COLOR_CYAN
            };
            ts_sec = ts_sec.add(settings::item(
                format!("{} ({})", p.hostname, p.os),
                charts::status_pill(format!("{} — {}", p.ip, p.status), col),
            ));
        }
    }

    // ========================================================================
    // 4. Interfaces Locais & Tabela ARP
    // ========================================================================
    let mut local_sec = settings::section().title("Interfaces Locais & Vizinhos ARP (LAN)");
    if !net.gateway_ip.is_empty() {
        local_sec = local_sec.add(settings::item(
            "Gateway Padrão (Roteador)",
            widget::text::body(net.gateway_ip.clone()),
        ));
    }
    for iface in &net.local_interfaces {
        local_sec = local_sec.add(settings::item(
            "Interface",
            widget::text::caption(iface.clone()),
        ));
    }
    for neigh in &net.lan_neighbors {
        local_sec = local_sec.add(settings::item(
            "Dispositivo ARP",
            widget::text::caption(neigh.clone()),
        ));
    }

    let content = widget::column::with_capacity(6)
        .spacing(16)
        .push(header)
        .push(summary_row)
        .push(hosts_sec)
        .push(tools_sec)
        .push(ts_sec)
        .push(local_sec);

    ui::page_scroll(content)
}
