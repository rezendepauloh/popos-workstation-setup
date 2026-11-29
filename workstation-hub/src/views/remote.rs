use crate::app::{AppModel, Message};
use crate::models::status::{HomelabNetworkMode, NetworkHostStatus, SamsungTarget};
use crate::views::{charts, ui};
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget::{self, settings};

fn find_host_status<'a>(app: &'a AppModel, label: &str) -> Option<&'a NetworkHostStatus> {
    app.snapshot
        .network_info
        .hosts
        .iter()
        .find(|h| h.label == label)
}

fn device_status_widget<'a>(
    app: &'a AppModel,
    host_label: &str,
    fallback_online: Option<bool>,
    target_text: String,
) -> Element<'a, Message> {
    let net_host = find_host_status(app, host_label);
    let (online, pill_text, pill_color) = match net_host {
        Some(h) if h.online => (
            true,
            format!("Online · {}", h.latency_ms),
            charts::color_for_latency(h.latency_val_ms, true),
        ),
        Some(h) => {
            if fallback_online == Some(true) {
                (true, "Online (TCP)".to_string(), charts::COLOR_GREEN)
            } else {
                (false, h.latency_ms.clone(), charts::COLOR_RED)
            }
        }
        None => match fallback_online {
            Some(true) => (true, "Online".to_string(), charts::COLOR_GREEN),
            Some(false) => (false, "Offline".to_string(), charts::COLOR_RED),
            None => (false, "Verificando...".to_string(), charts::COLOR_MUTED),
        },
    };

    let hist: Vec<f32> = app
        .telemetry
        .host_latencies
        .get(host_label)
        .map(|dq| dq.iter().copied().collect())
        .unwrap_or_default();
    let hist_max = hist.iter().copied().fold(25.0_f32, f32::max);
    let spark_col = if online { pill_color } else { charts::COLOR_RED };

    widget::row::with_capacity(3)
        .spacing(10)
        .align_y(Alignment::Center)
        .push(widget::text::caption(target_text))
        .push(charts::sparkline(
            hist,
            hist_max,
            spark_col,
            Length::Fixed(84.0),
            24.0,
        ))
        .push(charts::status_pill(pill_text, pill_color))
        .into()
}

pub fn view(app: &AppModel) -> Element<'_, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let space_m = cosmic::theme::spacing().space_m;
    let rd = &app.snapshot.remote_devices;
    let mode_suffix = match app.remote_network_mode {
        HomelabNetworkMode::Local => "LAN",
        HomelabNetworkMode::Tailscale => "Tailscale",
    };

    let win_net_label = format!("{} ({mode_suffix})", rd.win_label);
    let android_net_label = format!("{} ({mode_suffix})", rd.android_label);
    let tablet_net_label = format!("{} ({mode_suffix})", rd.tablet_label);
    let tv_net_label = rd.tv_label.clone();
    let proj_net_label = rd.projector_label.clone();
    let semp_net_label = rd.semp_tv_label.clone();
    let ha_net_label = "Home Assistant";

    let device_probes = [
        ("Windows 11", win_net_label.as_str(), rd.win_online),
        ("Android", android_net_label.as_str(), None),
        ("Tablet", tablet_net_label.as_str(), None),
        ("Smart TV", tv_net_label.as_str(), None),
        ("Projetor", proj_net_label.as_str(), None),
        ("TV SEMP", semp_net_label.as_str(), None),
        ("Home Assistant", ha_net_label, None),
    ];

    let mut online_count = 0usize;
    let mut mini_pills: Vec<Element<'_, Message>> = Vec::with_capacity(device_probes.len() + 1);
    mini_pills.push(charts::status_pill(
        if rd.rustdesk_service_active {
            "RustDesk: Ativo"
        } else {
            "RustDesk: Inativo"
        },
        if rd.rustdesk_service_active {
            charts::COLOR_GREEN
        } else {
            charts::COLOR_MUTED
        },
    ));

    for (short_name, probe_label, fallback) in device_probes {
        let host = find_host_status(app, probe_label);
        let is_up = host.is_some_and(|h| h.online) || fallback == Some(true);
        if is_up {
            online_count += 1;
        }
        let col = if is_up {
            charts::color_for_latency(host.and_then(|h| h.latency_val_ms), true)
        } else {
            charts::COLOR_RED
        };
        let label = if is_up {
            match host.and_then(|h| h.latency_val_ms) {
                Some(ms) => format!("{short_name} · {ms:.0}ms"),
                None => format!("{short_name} · Online"),
            }
        } else {
            format!("{short_name} · Offline")
        };
        mini_pills.push(charts::status_pill(label, col));
    }

    let total_devices = device_probes.len();
    let reach_frac = online_count as f32 / total_devices as f32;
    let reach_col = if online_count == total_devices {
        charts::COLOR_GREEN
    } else if online_count > 0 {
        charts::COLOR_CYAN
    } else {
        charts::COLOR_RED
    };

    let header = widget::row::with_capacity(4)
        .spacing(space_s)
        .align_y(Alignment::Center)
        .push(widget::text::title2("Dispositivos & Controle Remoto").width(Length::Fill))
        .push(net_btn("Local (LAN)", HomelabNetworkMode::Local, app.remote_network_mode))
        .push(net_btn("Tailscale", HomelabNetworkMode::Tailscale, app.remote_network_mode))
        .push(
            widget::button::suggested("Escanear Rede")
                .on_press(Message::RunRemoteAction("net_scan".to_string())),
        );

    // Resumo visual de acessibilidade dos dispositivos remotos
    let overview_card = charts::metric_card(
        widget::row::with_capacity(2)
            .spacing(14)
            .align_y(Alignment::Center)
            .push(charts::donut_gauge(
                reach_frac,
                reach_col,
                format!("{online_count}/{total_devices}"),
                "Online",
                74.0,
            ))
            .push(
                widget::column::with_capacity(2)
                    .spacing(8)
                    .width(Length::Fill)
                    .push(widget::text::title4(format!(
                        "Acessibilidade dos Dispositivos ({mode_suffix})"
                    )))
                    .push(ui::wrap_row(mini_pills)),
            ),
        Length::Fill,
    );

    // 1. RustDesk
    let (rustdesk_pill_txt, rustdesk_pill_col) = if !rd.rustdesk_installed {
        (
            "Não instalado (execute módulo 23)".to_string(),
            charts::COLOR_AMBER,
        )
    } else if rd.rustdesk_service_active {
        let id_str = if rd.rustdesk_id.is_empty() {
            "ID indisponível".to_string()
        } else {
            format!("ID: {}", rd.rustdesk_id)
        };
        (format!("Serviço ativo · {id_str}"), charts::COLOR_GREEN)
    } else {
        ("Serviço parado".to_string(), charts::COLOR_RED)
    };

    let rustdesk_controls = ui::wrap_row(vec![
        widget::text_input("ID remoto (ex: computador da Kamila)", &app.rustdesk_target_id)
            .on_input(Message::RustDeskTargetChanged)
            .width(Length::Fixed(280.0))
            .into(),
        ui::btn_suggested("Conectar", Message::RustDeskConnect).into(),
        ui::btn_standard("Abrir RustDesk", Message::RustDeskOpen).into(),
        ui::btn_standard("Ativar/Reiniciar Serviço", Message::RustDeskToggleService).into(),
    ]);

    let rustdesk_sec = settings::section()
        .title("🖥️ RustDesk (Acesso Remoto P2P v1.5.3)")
        .add(
            settings::item::builder("Status & Meu ID")
                .control(charts::status_pill(rustdesk_pill_txt, rustdesk_pill_col)),
        )
        .add(widget::container(rustdesk_controls).padding(4));

    // 2. Windows 11 Remoto
    let win_host = match app.remote_network_mode {
        HomelabNetworkMode::Local => rd.win_lan_host.as_str(),
        HomelabNetworkMode::Tailscale => {
            if rd.win_ts_host.is_empty() {
                rd.win_lan_host.as_str()
            } else {
                rd.win_ts_host.as_str()
            }
        }
    };
    let win_target = if win_host.is_empty() {
        "não configurado (.env)".to_string()
    } else if rd.win_user.is_empty() {
        win_host.to_string()
    } else {
        format!("{}@{win_host}", rd.win_user)
    };

    let win_btns = ui::wrap_row(vec![
        ui::btn_standard("Testar SSH/RDP", Message::RunRemoteAction("win_check".to_string())).into(),
        ui::btn_standard("Status & Disco", Message::RunRemoteAction("win_status".to_string())).into(),
        ui::btn_suggested("Limpar Cache & Temp", Message::RunRemoteAction("win_clean".to_string())).into(),
        ui::btn_standard("Winget Upgrade", Message::RunRemoteAction("win_winget".to_string())).into(),
        ui::btn_suggested("Abrir Tela (Moonlight)", Message::RunRemoteAction("win_moonlight".to_string())).into(),
        ui::btn_standard("Abrir RDP", Message::RunRemoteAction("win_rdp".to_string())).into(),
        ui::btn_standard("Ligar (WoL)", Message::RunRemoteAction("win_wol".to_string())).into(),
        ui::btn_standard("Setup OpenSSH", Message::RunRemoteAction("win_setup_ssh".to_string())).into(),
    ]);

    let win_sec = settings::section()
        .title(format!("💻 {} (Windows 11)", rd.win_label))
        .add(settings::item::builder("Estado & Latência").control(device_status_widget(
            app,
            &win_net_label,
            rd.win_online,
            win_target,
        )))
        .add(widget::container(win_btns).padding(4));

    // 3. Android Smartphone
    let android_host = match app.remote_network_mode {
        HomelabNetworkMode::Local => rd.android_lan_host.as_str(),
        HomelabNetworkMode::Tailscale => {
            if rd.android_ts_host.is_empty() {
                rd.android_lan_host.as_str()
            } else {
                rd.android_ts_host.as_str()
            }
        }
    };
    let android_info = if android_host.is_empty() {
        "Configure REMOTE_ANDROID_LAN_HOST no .env".to_string()
    } else {
        format!("ADB: {android_host}:{}", rd.android_port)
    };

    let android_btns = ui::wrap_row(vec![
        ui::btn_standard("Conectar ADB", Message::RunRemoteAction("android_connect".to_string())).into(),
        ui::btn_standard("Status & Espaço", Message::RunRemoteAction("android_status".to_string())).into(),
        ui::btn_suggested("Limpar Cache Apps", Message::RunRemoteAction("android_clean".to_string())).into(),
        ui::btn_suggested("Espelhar Tela (scrcpy)", Message::RunRemoteAction("android_scrcpy".to_string())).into(),
        ui::btn_destructive("Desconectar", Message::RunRemoteAction("android_disconnect".to_string())).into(),
    ]);

    let android_sec = settings::section()
        .title(format!("📱 {} (ADB Wi-Fi + scrcpy)", rd.android_label))
        .add(settings::item::builder("Destino & Acesso").control(device_status_widget(
            app,
            &android_net_label,
            None,
            android_info,
        )))
        .add(widget::container(android_btns).padding(4));

    // 4. Tablet Android
    let tablet_host = match app.remote_network_mode {
        HomelabNetworkMode::Local => rd.tablet_lan_host.as_str(),
        HomelabNetworkMode::Tailscale => {
            if rd.tablet_ts_host.is_empty() {
                rd.tablet_lan_host.as_str()
            } else {
                rd.tablet_ts_host.as_str()
            }
        }
    };
    let tablet_info = if tablet_host.is_empty() {
        "Configure REMOTE_TABLET_ANDROID_LAN_HOST no .env".to_string()
    } else {
        format!("ADB: {tablet_host}:{}", rd.tablet_port)
    };

    let tablet_btns = ui::wrap_row(vec![
        ui::btn_standard("Conectar ADB", Message::RunRemoteAction("tablet_connect".to_string())).into(),
        ui::btn_standard("Status & Espaço", Message::RunRemoteAction("tablet_status".to_string())).into(),
        ui::btn_suggested("Limpar Cache Apps", Message::RunRemoteAction("tablet_clean".to_string())).into(),
        ui::btn_suggested("Espelhar Tela (scrcpy)", Message::RunRemoteAction("tablet_scrcpy".to_string())).into(),
        ui::btn_destructive("Desconectar", Message::RunRemoteAction("tablet_disconnect".to_string())).into(),
    ]);

    let tablet_sec = settings::section()
        .title(format!("📲 {} (ADB Wi-Fi + scrcpy)", rd.tablet_label))
        .add(settings::item::builder("Destino & Acesso").control(device_status_widget(
            app,
            &tablet_net_label,
            None,
            tablet_info,
        )))
        .add(widget::container(tablet_btns).padding(4));

    // 5. Smart TV & Projetor Samsung
    let tv_sec = samsung_card(
        app,
        format!("📺 {} (Tizen LAN + WoL)", rd.tv_label),
        &tv_net_label,
        &rd.tv_ip,
        "Configure REMOTE_TV_IP no .env",
        SamsungTarget::Tv,
    );

    let projector_sec = samsung_card(
        app,
        format!("📽️ {} (Tizen LAN + WoL)", rd.projector_label),
        &proj_net_label,
        &rd.projector_ip,
        "Configure REMOTE_PROJECTOR_IP no .env",
        SamsungTarget::Projector,
    );

    let semp_btns = ui::wrap_row(vec![
        ui::btn_suggested(
            "Diagnóstico & Apps",
            Message::NavigateTo(crate::app::Page::TvDiagnostics),
        )
        .into(),
        ui::btn_standard(
            "Ligar (WoL)",
            Message::RunTvDiagAction {
                target: "semp".to_string(),
                action: "wol".to_string(),
                app: None,
            },
        )
        .into(),
        ui::btn_destructive(
            "Power (ADB)",
            Message::RunTvDiagAction {
                target: "semp".to_string(),
                action: "key:KEY_POWER".to_string(),
                app: None,
            },
        )
        .into(),
        ui::btn_standard(
            "Home (ADB)",
            Message::RunTvDiagAction {
                target: "semp".to_string(),
                action: "key:KEY_HOME".to_string(),
                app: None,
            },
        )
        .into(),
        ui::btn_standard(
            "Limpar Cache (ADB)",
            Message::RunTvDiagAction {
                target: "semp".to_string(),
                action: "clear-cache".to_string(),
                app: None,
            },
        )
        .into(),
    ]);

    let semp_addr = if rd.semp_tv_ip.is_empty() {
        "Configure SEMP_REMOTE_TV_IP no .env".to_string()
    } else {
        format!("{}:{}", rd.semp_tv_ip, rd.semp_tv_adb_port)
    };

    let semp_sec = settings::section()
        .title(format!("📺 {} (Google TV / Android TV)", rd.semp_tv_label))
        .add(
            settings::item::builder("Endereço & Acesso")
                .description("Monitor secundário / Google TV. Diagnóstico completo na aba TVs & Diagnóstico.")
                .control(device_status_widget(
                    app,
                    &semp_net_label,
                    if rd.semp_tv_ip.is_empty() {
                        Some(false)
                    } else {
                        None
                    },
                    semp_addr,
                )),
        )
        .add(widget::container(semp_btns).padding(4));

    // 6. Alexa / Home Assistant & Apple
    let alexa_ctrl = ui::wrap_row(vec![
        widget::text_input("Falar na Alexa (TTS via Home Assistant)...", &app.alexa_tts_input)
            .on_input(Message::AlexaTtsInputChanged)
            .on_submit(|_| Message::SendAlexaTts)
            .width(Length::Fixed(300.0))
            .into(),
        ui::btn_suggested("Enviar TTS", Message::SendAlexaTts).into(),
        ui::btn_standard("Testar HA API", Message::RunRemoteAction("ha_check".to_string())).into(),
    ]);

    let other_sec = settings::section()
        .title("🔊 Alexa (Home Assistant) & 🍏 Apple (iPhone / iPad)")
        .add(
            settings::item::builder("Alexa / Home Assistant")
                .description(if rd.ha_configured {
                    "Integrado via HA_URL e HA_TOKEN do .env."
                } else {
                    "Preencha HA_URL e HA_TOKEN em Configurações -> .env para enviar rotinas/TTS."
                })
                .control(device_status_widget(
                    app,
                    ha_net_label,
                    if rd.ha_configured { None } else { Some(false) },
                    if rd.ha_configured {
                        "API Configurada".to_string()
                    } else {
                        "Não configurado".to_string()
                    },
                )),
        )
        .add(widget::container(alexa_ctrl).padding(4))
        .add(
            settings::item::builder("iPhone & iPad (iOS / iPadOS)")
                .description("Por restrição da Apple, não há SSH/RDP ou limpeza remota via rede. Use 'Escanear Rede' para presença mDNS, LocalSend para arquivos ou cabo USB (libimobiledevice) para backups.")
                .control(charts::status_pill("mDNS / LocalSend / USB", charts::COLOR_MUTED)),
        );

    let col = widget::column::with_capacity(10)
        .spacing(space_m)
        .push(header)
        .push(overview_card)
        .push(rustdesk_sec)
        .push(win_sec)
        .push(android_sec)
        .push(tablet_sec)
        .push(tv_sec)
        .push(projector_sec)
        .push(semp_sec)
        .push(other_sec);

    ui::page_scroll(col)
}

fn samsung_card<'a>(
    app: &'a AppModel,
    title: String,
    probe_label: &str,
    ip: &'a str,
    empty_hint: &'static str,
    target: SamsungTarget,
) -> settings::Section<'a, Message> {
    let btns = ui::wrap_row(vec![
        ui::btn_standard("Status API", Message::RunSamsungTargetAction(target, "status".to_string())).into(),
        ui::btn_suggested("Ligar (WoL)", Message::RunSamsungTargetAction(target, "wol".to_string())).into(),
        ui::btn_destructive("Power", Message::RunSamsungTargetAction(target, "KEY_POWER".to_string())).into(),
        ui::btn_standard("Vol +", Message::RunSamsungTargetAction(target, "KEY_VOLUP".to_string())).into(),
        ui::btn_standard("Vol -", Message::RunSamsungTargetAction(target, "KEY_VOLDOWN".to_string())).into(),
        ui::btn_standard("Mute", Message::RunSamsungTargetAction(target, "KEY_MUTE".to_string())).into(),
        ui::btn_standard("Home", Message::RunSamsungTargetAction(target, "KEY_HOME".to_string())).into(),
        ui::btn_standard("Source", Message::RunSamsungTargetAction(target, "KEY_SOURCE".to_string())).into(),
    ]);

    let target_str = if ip.is_empty() {
        empty_hint.to_string()
    } else {
        ip.to_string()
    };

    settings::section()
        .title(title)
        .add(settings::item::builder("Endereço & Acesso").control(device_status_widget(
            app,
            probe_label,
            None,
            target_str,
        )))
        .add(widget::container(btns).padding(4))
}

fn net_btn(
    label: &'static str,
    target: HomelabNetworkMode,
    active: HomelabNetworkMode,
) -> Element<'static, Message> {
    if target == active {
        widget::button::suggested(label)
            .on_press(Message::SetRemoteNetworkMode(target))
            .into()
    } else {
        widget::button::standard(label)
            .on_press(Message::SetRemoteNetworkMode(target))
            .into()
    }
}
