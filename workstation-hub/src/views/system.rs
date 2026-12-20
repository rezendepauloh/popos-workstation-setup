use crate::app::{AppModel, Message};
use crate::views::{charts, ui};
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget::{self, settings};
use std::path::PathBuf;

pub fn view(app: &AppModel) -> Element<'_, Message> {
    let hw = &app.snapshot.hardware_info;
    let tel = &app.telemetry;

    let header = widget::row::with_capacity(3)
        .spacing(12)
        .align_y(Alignment::Center)
        .push(widget::text::title2("Sistema & Hardware (Pop!_OS)"))
        .push(widget::space::horizontal())
        .push(widget::button::standard("Atualizar Painel").on_press(Message::RefreshSnapshot));

    // ========================================================================
    // 1. Monitoramento em Tempo Real (Estilo COSMIC System Monitor)
    // ========================================================================

    // Card CPU
    let cpu_color = if hw.cpu_percent >= 85.0 {
        charts::COLOR_RED
    } else if hw.cpu_percent >= 65.0 {
        charts::COLOR_AMBER
    } else {
        charts::COLOR_CYAN
    };
    let cpu_series: Vec<f32> = tel.cpu_pct.iter().copied().collect();
    let mut cpu_header = widget::row::with_capacity(4)
        .spacing(8)
        .align_y(Alignment::Center)
        .push(widget::text::title4("CPU"))
        .push(widget::space::horizontal())
        .push(
            widget::text::title4(format!("{:.1}%", hw.cpu_percent))
                .class(cosmic::theme::Text::Color(cpu_color)),
        );
    if let Some(t) = hw.cpu_temp_c {
        cpu_header = cpu_header.push(charts::status_pill(
            format!("{t:.0}°C"),
            charts::color_for_temp(t),
        ));
    }
    let cpu_card = charts::metric_card(
        widget::column::with_capacity(3)
            .spacing(8)
            .push(cpu_header)
            .push(widget::text::caption(if hw.cpu_load.is_empty() {
                "Coletando /proc/stat...".to_string()
            } else {
                hw.cpu_load.clone()
            }))
            .push(charts::area_chart(
                cpu_series,
                100.0,
                cpu_color,
                92.0,
                Some("100%".to_string()),
            )),
        Length::Fill,
    );

    // Card Memória RAM & Swap
    let ram_color = if hw.ram_percent >= 85.0 {
        charts::COLOR_RED
    } else if hw.ram_percent >= 70.0 {
        charts::COLOR_AMBER
    } else {
        charts::COLOR_PURPLE
    };
    let ram_series: Vec<f32> = tel.ram_pct.iter().copied().collect();
    let ram_top = widget::row::with_capacity(2)
        .spacing(12)
        .align_y(Alignment::Center)
        .push(charts::donut_gauge(
            hw.ram_percent / 100.0,
            ram_color,
            format!("{:.0}%", hw.ram_percent),
            "RAM",
            68.0,
        ))
        .push(
            widget::column::with_capacity(3)
                .spacing(4)
                .width(Length::Fill)
                .push(widget::text::title4("Memória RAM"))
                .push(widget::text::caption(if hw.ram_summary.is_empty() {
                    "Coletando /proc/meminfo...".to_string()
                } else {
                    hw.ram_summary.clone()
                }))
                .push(if hw.swap_total_gib > 0.05 {
                    widget::column::with_capacity(2)
                        .spacing(3)
                        .push(widget::text::caption(format!(
                            "Swap: {:.1} / {:.1} GiB ({:.0}%)",
                            hw.swap_used_gib, hw.swap_total_gib, hw.swap_percent
                        )))
                        .push(charts::usage_bar(
                            hw.swap_percent / 100.0,
                            charts::color_for_percent(hw.swap_percent),
                            6.0,
                        ))
                } else {
                    widget::column::with_capacity(1)
                        .push(widget::text::caption("Swap: não configurado"))
                }),
        );
    let ram_card = charts::metric_card(
        widget::column::with_capacity(2)
            .spacing(8)
            .push(ram_top)
            .push(charts::area_chart(
                ram_series,
                100.0,
                ram_color,
                68.0,
                Some("100%".to_string()),
            )),
        Length::Fill,
    );

    // Card GPU NVIDIA
    let gpu_color = if hw.gpu_util_percent >= 85.0 {
        charts::COLOR_RED
    } else if hw.gpu_util_percent >= 65.0 {
        charts::COLOR_AMBER
    } else {
        charts::COLOR_GREEN
    };
    let gpu_series: Vec<f32> = tel.gpu_util_pct.iter().copied().collect();
    let vram_frac = if hw.gpu_vram_total_mib > 0.0 {
        (hw.gpu_vram_used_mib / hw.gpu_vram_total_mib).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut gpu_header = widget::row::with_capacity(4)
        .spacing(8)
        .align_y(Alignment::Center)
        .push(widget::text::title4(if hw.gpu_name.is_empty() {
            "GPU NVIDIA".to_string()
        } else {
            hw.gpu_name.clone()
        }))
        .push(widget::space::horizontal());
    if hw.gpu_detected {
        gpu_header = gpu_header.push(
            widget::text::title4(format!("{:.0}%", hw.gpu_util_percent))
                .class(cosmic::theme::Text::Color(gpu_color)),
        );
        if let Some(t) = hw.gpu_temp_c {
            gpu_header = gpu_header.push(charts::status_pill(
                format!("{t:.0}°C"),
                charts::color_for_temp(t),
            ));
        }
    } else {
        gpu_header = gpu_header.push(charts::status_pill("Não detectada", charts::COLOR_MUTED));
    }

    let gpu_card = charts::metric_card(
        widget::column::with_capacity(3)
            .spacing(8)
            .push(gpu_header)
            .push(charts::area_chart(
                gpu_series,
                100.0,
                gpu_color,
                76.0,
                Some("100%".to_string()),
            ))
            .push(if hw.gpu_detected && hw.gpu_vram_total_mib > 0.0 {
                widget::column::with_capacity(2)
                    .spacing(4)
                    .push(widget::text::caption(format!(
                        "VRAM: {:.0} / {:.0} MiB ({:.0}%)",
                        hw.gpu_vram_used_mib,
                        hw.gpu_vram_total_mib,
                        vram_frac * 100.0
                    )))
                    .push(charts::usage_bar(
                        vram_frac,
                        charts::color_for_percent(vram_frac * 100.0),
                        7.0,
                    ))
            } else {
                widget::column::with_capacity(1)
                    .push(widget::text::caption("nvidia-smi indisponível ou sem GPU NVIDIA"))
            }),
        Length::Fill,
    );

    // Card Tráfego de Rede (RX / TX em tempo real)
    let rx_series: Vec<f32> = tel.net_rx_kib_s.iter().copied().collect();
    let tx_series: Vec<f32> = tel.net_tx_kib_s.iter().copied().collect();
    let max_net = rx_series
        .iter()
        .chain(tx_series.iter())
        .copied()
        .fold(16.0_f32, f32::max);
    let net_header = widget::row::with_capacity(4)
        .spacing(8)
        .align_y(Alignment::Center)
        .push(widget::text::title4("Tráfego de Rede"))
        .push(widget::space::horizontal())
        .push(charts::status_pill(
            format!("↓ {}", charts::format_rate_kib(hw.net_rx_kib_s)),
            charts::COLOR_CYAN,
        ))
        .push(charts::status_pill(
            format!("↑ {}", charts::format_rate_kib(hw.net_tx_kib_s)),
            charts::COLOR_AMBER,
        ));
    let net_card = charts::metric_card(
        widget::column::with_capacity(3)
            .spacing(8)
            .push(net_header)
            .push(widget::text::caption("Download (ciano) vs Upload (âmbar) — atualização a cada 2s"))
            .push(charts::dual_area_chart(
                rx_series,
                charts::COLOR_CYAN,
                tx_series,
                charts::COLOR_AMBER,
                16.0,
                92.0,
                Some(charts::format_rate_kib(max_net)),
            )),
        Length::Fill,
    );

    let monitors_row_1 = widget::row::with_capacity(2)
        .spacing(12)
        .push(cpu_card)
        .push(ram_card);
    let monitors_row_2 = widget::row::with_capacity(2)
        .spacing(12)
        .push(gpu_card)
        .push(net_card);

    // ========================================================================
    // 2. Armazenamento & Discos (Barras de Ocupação)
    // ========================================================================
    let mut disks_sec = settings::section().title("Armazenamento & Partições (SSDs / NVMe)");
    if hw.disk_entries.is_empty() {
        disks_sec = disks_sec.add(settings::item(
            "Discos",
            widget::text::caption("Aguardando leitura do df..."),
        ));
    } else {
        for d in &hw.disk_entries {
            let bar_col = charts::color_for_percent(d.used_percent);
            let disk_row = widget::column::with_capacity(2)
                .spacing(6)
                .padding([6, 12])
                .push(
                    widget::row::with_capacity(4)
                        .spacing(8)
                        .align_y(Alignment::Center)
                        .push(widget::text::body(d.mount_point.clone()))
                        .push(widget::space::horizontal())
                        .push(widget::text::caption(format!(
                            "{} / {} ({} livre)",
                            d.used_str, d.size_str, d.avail_str
                        )))
                        .push(charts::status_pill(format!("{:.0}%", d.used_percent), bar_col)),
                )
                .push(charts::usage_bar(d.used_percent / 100.0, bar_col, 9.0));
            disks_sec = disks_sec.add(disk_row);
        }
    }

    // ========================================================================
    // 3. Hardware, Áudio, Iluminação & Streaming
    // ========================================================================
    let mut devices_sec = settings::section().title("Hardware, Áudio, Iluminação & Streaming");
    devices_sec = devices_sec
        .add(settings::item(
            "Sunshine Game Streamer (TV / Moonlight)",
            charts::status_pill(
                if hw.sunshine_active { "Ativo" } else { "Inativo" },
                if hw.sunshine_active {
                    charts::COLOR_GREEN
                } else {
                    charts::COLOR_MUTED
                },
            ),
        ))
        .add(
            widget::column::with_capacity(2)
                .spacing(8)
                .padding([8, 12])
                .push(ui::wrap_row(vec![
                    ui::btn_suggested(
                        "Iniciar Sunshine",
                        Message::RunSystemAction("sunshine_start".to_string()),
                    )
                    .into(),
                    ui::btn_destructive(
                        "Parar Sunshine",
                        Message::RunSystemAction("sunshine_stop".to_string()),
                    )
                    .into(),
                    ui::btn_standard(
                        "Status Sunshine",
                        Message::RunSystemAction("sunshine_status".to_string()),
                    )
                    .into(),
                ]))
                .push(ui::wrap_row(vec![
                    ui::btn_standard(
                        "Áudio: Fone QCY H3S (BT)",
                        Message::RunSystemAction("audio_bt".to_string()),
                    )
                    .into(),
                    ui::btn_standard(
                        "Áudio: Caixas de Som",
                        Message::RunSystemAction("audio_speakers".to_string()),
                    )
                    .into(),
                    ui::btn_standard(
                        "Reiniciar PipeWire (Áudio)",
                        Message::RunSystemAction("audio_restart".to_string()),
                    )
                    .into(),
                ])),
        );

    // 3b. Iluminação RGB (OpenRGB)
    let rgb_sec = settings::section()
        .title("Iluminação RGB (OpenRGB — RAM + Placa-mãe/Ventoinhas)")
        .add(
            widget::column::with_capacity(3)
                .spacing(8)
                .padding([8, 12])
                .push(ui::wrap_row(vec![
                    ui::btn_suggested("Roxo COSMIC", Message::OpenRgbSetColor("7A5AF8".to_string())).into(),
                    ui::btn_standard("Ciano", Message::OpenRgbSetColor("00E5FF".to_string())).into(),
                    ui::btn_standard("Branco", Message::OpenRgbSetColor("FFFFFF".to_string())).into(),
                    ui::btn_standard("Vermelho", Message::OpenRgbSetColor("FF2A2A".to_string())).into(),
                    ui::btn_standard("Verde", Message::OpenRgbSetColor("00E676".to_string())).into(),
                    ui::btn_standard("Azul", Message::OpenRgbSetColor("2979FF".to_string())).into(),
                ]))
                .push(ui::wrap_row(vec![
                    ui::btn_standard(
                        "Modo Rainbow",
                        Message::RunSystemAction("openrgb_rainbow".to_string()),
                    )
                    .into(),
                    ui::btn_destructive(
                        "Desligar Todos LEDs",
                        Message::RunSystemAction("openrgb_off".to_string()),
                    )
                    .into(),
                    ui::btn_standard(
                        "Listar Dispositivos",
                        Message::RunSystemAction("openrgb_list".to_string()),
                    )
                    .into(),
                ]))
                .push(
                    widget::row::with_capacity(2)
                        .spacing(8)
                        .align_y(Alignment::Center)
                        .push(
                            widget::text_input("Cor HEX (ex: 7A5AF8)", &app.openrgb_hex_input)
                                .on_input(Message::OpenRgbHexChanged)
                                .on_submit(|_| Message::ApplyOpenRgbHex),
                        )
                        .push(
                            widget::button::suggested("Aplicar Cor HEX")
                                .on_press(Message::ApplyOpenRgbHex),
                        ),
                ),
        );

    // ========================================================================
    // 4. Nuvem & Backups
    // ========================================================================
    let mut backup_sec = settings::section().title("Nuvem & Backups");
    if !hw.rclone_entries.is_empty() {
        let pills: Vec<Element<'_, Message>> = hw
            .rclone_entries
            .iter()
            .map(|r| {
                let col = if r.mounted {
                    charts::COLOR_GREEN
                } else {
                    charts::COLOR_AMBER
                };
                let state = if r.mounted { "Montado" } else { "Offline" };
                charts::status_pill(format!("{}: {state}", r.label), col)
            })
            .collect();
        backup_sec = backup_sec.add(widget::container(ui::wrap_row(pills)).padding([8, 12]));
    }
    backup_sec = backup_sec
        .add(settings::item(
            "Backups Homelab (/mnt/storage_930/Backups_Homelab)",
            widget::text::caption(hw.homelab_backup_summary.clone()),
        ))
        .add(
            widget::column::with_capacity(2)
                .spacing(8)
                .padding([8, 12])
                .push(ui::wrap_row(vec![
                    ui::btn_suggested(
                        "Backup COSMIC (.config -> Google Drive)",
                        Message::RunSystemAction("backup_cosmic_gdrive".to_string()),
                    )
                    .into(),
                    ui::btn_suggested(
                        "Verificar & Sincronizar NVMe (/data/backups) -> Backups_Homelab",
                        Message::RunSystemAction("sync_homelab_nvme".to_string()),
                    )
                    .into(),
                ]))
                .push(ui::wrap_row(vec![
                    ui::btn_standard(
                        "Reiniciar Montagens Rclone",
                        Message::RunSystemAction("rclone_restart".to_string()),
                    )
                    .into(),
                    ui::btn_standard(
                        "Forçar Sync OneDrive (MPMS)",
                        Message::RunSystemAction("onedrive_sync".to_string()),
                    )
                    .into(),
                    ui::btn_standard(
                        "Abrir Backups_Homelab",
                        Message::OpenLocalFolder(PathBuf::from(
                            "/mnt/storage_930/Backups_Homelab",
                        )),
                    )
                    .into(),
                ])),
        );

    // ========================================================================
    // 5. Energia & Sessão COSMIC
    // ========================================================================
    let power_sec = settings::section()
        .title("Energia & Sessão COSMIC")
        .add(
            widget::container(ui::wrap_row(vec![
                ui::btn_standard(
                    "Reparar IDEs (Locks/GPU)",
                    Message::RunSystemAction("repair_ides".to_string()),
                )
                .into(),
                ui::btn_standard(
                    "Reiniciar COSMIC Panel",
                    Message::RunSystemAction("restart_cosmic_panel".to_string()),
                )
                .into(),
                ui::btn_standard(
                    "Suspender",
                    Message::RunSystemAction("power_suspend".to_string()),
                )
                .into(),
                ui::btn_destructive(
                    "Reiniciar PC",
                    Message::RunSystemAction("power_reboot".to_string()),
                )
                .into(),
                ui::btn_destructive(
                    "Desligar PC",
                    Message::RunSystemAction("power_off".to_string()),
                )
                .into(),
            ]))
            .padding([8, 12]),
        );

    let content = widget::column::with_capacity(8)
        .spacing(16)
        .push(header)
        .push(monitors_row_1)
        .push(monitors_row_2)
        .push(disks_sec)
        .push(devices_sec)
        .push(rgb_sec)
        .push(backup_sec)
        .push(power_sec);

    ui::page_scroll(content)
}
