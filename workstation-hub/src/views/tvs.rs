use crate::app::{AppModel, Message, Page};
use crate::models::status::{TvAppFilter, TvAppInfo, TvDeviceDiagnostic};
use crate::views::{charts, ui};
use cosmic::iced::{Alignment, Color, Length};
use cosmic::prelude::*;
use cosmic::widget::{self, settings};

fn health_color(score: u8, online: bool) -> Color {
    if !online {
        charts::COLOR_RED
    } else if score >= 80 {
        charts::COLOR_GREEN
    } else if score >= 55 {
        charts::COLOR_AMBER
    } else {
        charts::COLOR_RED
    }
}

fn alert_color(level: &str) -> Color {
    match level {
        "ok" => charts::COLOR_GREEN,
        "warn" => charts::COLOR_AMBER,
        "err" => charts::COLOR_RED,
        _ => charts::COLOR_CYAN,
    }
}

fn alert_label(level: &str) -> &'static str {
    match level {
        "ok" => "OK",
        "warn" => "Atenção",
        "err" => "Offline / Erro",
        _ => "Info",
    }
}

fn filter_btn<'a>(label: &'static str, filter: TvAppFilter, current: TvAppFilter) -> Element<'a, Message> {
    if filter == current {
        ui::btn_suggested(label, Message::TvDiagAppFilterChanged(filter)).into()
    } else {
        ui::btn_standard(label, Message::TvDiagAppFilterChanged(filter)).into()
    }
}

pub fn view(app: &AppModel) -> Element<'_, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let space_m = cosmic::theme::spacing().space_m;

    let refresh_label = if app.tv_diag_loading {
        "Diagnosticando..."
    } else {
        "Atualizar Diagnóstico"
    };

    let header = widget::row::with_capacity(3)
        .spacing(space_s)
        .align_y(Alignment::Center)
        .push(widget::text::title2("TVs & Projetor · Diagnóstico").width(Length::Fill))
        .push(ui::btn_standard("Configurar (.env)", Message::NavigateTo(Page::Settings)))
        .push(ui::btn_suggested(refresh_label, Message::RefreshTvDiagnostics));

    let mut col = widget::column::with_capacity(14)
        .spacing(space_m)
        .push(header);

    if let Some(err) = &app.tv_diag_error {
        col = col.push(charts::metric_card(
            widget::row::with_capacity(2)
                .spacing(10)
                .align_y(Alignment::Center)
                .push(charts::status_pill("Falha na Coleta", charts::COLOR_RED))
                .push(widget::text::body(err.clone())),
            Length::Fill,
        ));
    }

    let Some(report) = &app.tv_diag_report else {
        let placeholder = charts::metric_card(
            widget::column::with_capacity(3)
                .spacing(10)
                .push(widget::text::title4(if app.tv_diag_loading {
                    "Sondando TVs e Projetor na rede local..."
                } else {
                    "Nenhum diagnóstico coletado nesta sessão"
                }))
                .push(widget::text::body(
                    "Coleta status LAN, portas (API :8001, SDB :26101, Cast :8008, ADB :5555), aplicativos instalados, consumo de armazenamento e alertas de saúde das 3 TVs configuradas no .env.",
                ))
                .push(ui::btn_suggested(
                    refresh_label,
                    Message::RefreshTvDiagnostics,
                )),
            Length::Fill,
        );
        col = col.push(placeholder);
        return ui::page_scroll(col);
    };

    // 1. Hero Overview das 3 TVs
    let total_devs = report.devices.len();
    let online_devs = report.devices.iter().filter(|d| d.online).count();
    let dev_mode_devs = report
        .devices
        .iter()
        .filter(|d| d.sdb_connected || d.adb_connected)
        .count();
    let total_apps_all: usize = report.devices.iter().map(|d| d.summary.total_apps).sum();
    let total_bytes_all: u64 = report
        .devices
        .iter()
        .map(|d| d.summary.total_apps_bytes)
        .sum();
    let online_frac = if total_devs > 0 {
        online_devs as f32 / total_devs as f32
    } else {
        0.0
    };

    let hero_pills = ui::wrap_row(vec![
        charts::status_pill(
            format!("Online: {online_devs}/{total_devs}"),
            if online_devs > 0 {
                charts::COLOR_GREEN
            } else {
                charts::COLOR_RED
            },
        ),
        charts::status_pill(
            format!("SDB/ADB Profundo: {dev_mode_devs}/{total_devs}"),
            if dev_mode_devs > 0 {
                charts::COLOR_CYAN
            } else {
                charts::COLOR_MUTED
            },
        ),
        charts::status_pill(
            format!("Apps catalogados: {total_apps_all}"),
            charts::COLOR_PURPLE,
        ),
        charts::status_pill(
            format!("Armazenamento apps: {}", charts::format_bytes(total_bytes_all)),
            charts::COLOR_BLUE,
        ),
        charts::status_pill(
            format!("Coletado: {}", report.timestamp),
            charts::COLOR_MUTED,
        ),
    ]);

    let hero_card = charts::metric_card(
        widget::row::with_capacity(2)
            .spacing(16)
            .align_y(Alignment::Center)
            .push(charts::donut_gauge(
                online_frac,
                if online_devs == total_devs && total_devs > 0 {
                    charts::COLOR_GREEN
                } else if online_devs > 0 {
                    charts::COLOR_CYAN
                } else {
                    charts::COLOR_RED
                },
                format!("{online_devs}/{total_devs}"),
                "ONLINE",
                76.0,
            ))
            .push(
                widget::column::with_capacity(2)
                    .spacing(6)
                    .width(Length::Fill)
                    .push(widget::text::title4("Central de Diagnóstico de TVs & Projetor"))
                    .push(hero_pills),
            ),
        Length::Fill,
    );
    col = col.push(hero_card);

    // 2. Cards Seletores das 3 TVs
    let mut selector_row = widget::row::with_capacity(report.devices.len()).spacing(space_s);
    for dev in &report.devices {
        let is_selected = dev.id == app.tv_diag_selected;
        let hcol = health_color(dev.health_score, dev.online);
        let status_txt = if !dev.configured {
            "Sem IP no .env".to_string()
        } else if dev.online {
            match dev.latency_ms {
                Some(ms) => format!("Online · {:.0} ms", ms),
                None => "Online".to_string(),
            }
        } else {
            "Offline / Standby".to_string()
        };

        let icon_prefix = if dev.id == "projector" { "📽️" } else { "📺" };
        let select_btn = if is_selected {
            ui::btn_suggested("Selecionada", Message::SelectTvDiagnosticTarget(dev.id.clone()))
        } else {
            ui::btn_standard("Inspecionar", Message::SelectTvDiagnosticTarget(dev.id.clone()))
        };

        let card_content = widget::column::with_capacity(5)
            .spacing(6)
            .push(
                widget::row::with_capacity(2)
                    .spacing(6)
                    .align_y(Alignment::Center)
                    .push(charts::status_dot(hcol, 9.0))
                    .push(widget::text::title4(format!("{icon_prefix} {}", dev.label))),
            )
            .push(widget::text::caption(format!(
                "{} · {}",
                dev.platform_label,
                if dev.ip.is_empty() { "—" } else { &dev.ip }
            )))
            .push(widget::text::caption(format!(
                "{} · Saúde: {}/100",
                status_txt, dev.health_score
            )))
            .push(charts::usage_bar(dev.health_score as f32 / 100.0, hcol, 6.0))
            .push(select_btn);

        selector_row = selector_row.push(charts::metric_card(card_content, Length::FillPortion(1)));
    }
    col = col.push(selector_row);

    // 3. Detalhe da TV selecionada
    let selected_dev = report
        .devices
        .iter()
        .find(|d| d.id == app.tv_diag_selected)
        .or_else(|| report.devices.first());

    let Some(dev) = selected_dev else {
        return ui::page_scroll(col);
    };

    col = col.push(selected_overview_section(dev));
    col = col.push(analytics_charts_section(dev));
    col = col.push(alerts_section(dev));
    col = col.push(quick_actions_and_installer_section(app, dev));
    col = col.push(apps_manager_section(app, dev));
    col = col.push(maintenance_checklist_section(dev));

    ui::page_scroll(col)
}

fn selected_overview_section<'a>(dev: &'a TvDeviceDiagnostic) -> Element<'a, Message> {
    let hcol = health_color(dev.health_score, dev.online);
    let score_frac = dev.health_score as f32 / 100.0;

    let (second_frac, second_col, second_val, second_lbl) = if let Some(spct) = dev.storage_used_percent {
        (
            (spct / 100.0).clamp(0.0, 1.0),
            charts::color_for_percent(spct),
            format!("{:.0}%", spct),
            "DISCO",
        )
    } else if dev.summary.total_apps > 0 {
        let active_frac = dev.summary.active_apps as f32 / dev.summary.total_apps as f32;
        (
            active_frac,
            charts::COLOR_CYAN,
            format!("{}/{}", dev.summary.active_apps, dev.summary.total_apps),
            "APPS ATIVOS",
        )
    } else {
        let p_frac = (dev.open_ports.len() as f32 / 4.0).clamp(0.0, 1.0);
        (
            p_frac,
            if dev.online {
                charts::COLOR_BLUE
            } else {
                charts::COLOR_MUTED
            },
            format!("{}", dev.open_ports.len()),
            "PORTAS",
        )
    };

    let ports_text = if dev.open_ports.is_empty() {
        "Nenhuma".to_string()
    } else {
        dev.open_ports
            .iter()
            .map(|p| format!(":{p}"))
            .collect::<Vec<_>>()
            .join(", ")
    };

    let dev_badge = if dev.sdb_connected {
        charts::status_pill("SDB (:26101) Conectado", charts::COLOR_GREEN)
    } else if dev.adb_connected {
        charts::status_pill("ADB (:5555) Conectado", charts::COLOR_GREEN)
    } else if dev.developer_mode {
        charts::status_pill("Modo Dev Ativo", charts::COLOR_AMBER)
    } else {
        charts::status_pill("Modo Dev Desativado", charts::COLOR_MUTED)
    };

    let info_pills = ui::wrap_row(vec![
        charts::status_pill(
            if dev.online { "ONLINE" } else { "OFFLINE" },
            if dev.online {
                charts::COLOR_GREEN
            } else {
                charts::COLOR_RED
            },
        ),
        dev_badge,
        charts::status_pill(
            format!(
                "Modelo: {}",
                if dev.model_name.is_empty() {
                    "—"
                } else {
                    &dev.model_name
                }
            ),
            charts::COLOR_BLUE,
        ),
        charts::status_pill(format!("OS: {}", dev.os_version), charts::COLOR_PURPLE),
        charts::status_pill(
            format!(
                "Resolução: {}",
                if dev.resolution.is_empty() {
                    "—"
                } else {
                    &dev.resolution
                }
            ),
            charts::COLOR_CYAN,
        ),
        charts::status_pill(
            format!(
                "Energia: {}",
                if dev.power_state.is_empty() {
                    "—"
                } else {
                    &dev.power_state
                }
            ),
            charts::COLOR_MUTED,
        ),
        charts::status_pill(format!("Portas: {ports_text}"), charts::COLOR_MUTED),
    ]);

    let subtitle = format!(
        "Nome na rede: {} · IP: {} · MAC: {}{}",
        if dev.device_name.is_empty() {
            &dev.label
        } else {
            &dev.device_name
        },
        if dev.ip.is_empty() { "—" } else { &dev.ip },
        if dev.mac.is_empty() { "—" } else { &dev.mac },
        if dev.developer_ip.is_empty() {
            String::new()
        } else {
            format!(" · Host PC IP (Dev): {}", dev.developer_ip)
        }
    );

    charts::metric_card(
        widget::row::with_capacity(3)
            .spacing(16)
            .align_y(Alignment::Center)
            .push(charts::donut_gauge(
                score_frac,
                hcol,
                format!("{}%", dev.health_score),
                "SAÚDE",
                82.0,
            ))
            .push(charts::donut_gauge(
                second_frac,
                second_col,
                second_val,
                second_lbl,
                82.0,
            ))
            .push(
                widget::column::with_capacity(3)
                    .spacing(6)
                    .width(Length::Fill)
                    .push(widget::text::title3(format!(
                        "{} · {}",
                        dev.label, dev.platform_label
                    )))
                    .push(widget::text::caption(subtitle))
                    .push(info_pills),
            ),
        Length::Fill,
    )
}

fn analytics_charts_section<'a>(dev: &'a TvDeviceDiagnostic) -> Element<'a, Message> {
    let space_s = cosmic::theme::spacing().space_s;

    // Caso Android TV com métricas de RAM/Armazenamento coletadas via ADB
    let mut cards_col = widget::column::with_capacity(3).spacing(space_s);

    if dev.ram_total_mb.is_some() || dev.storage_total_mb.is_some() {
        let mut hw_row = widget::row::with_capacity(2).spacing(space_s);
        if let (Some(used), Some(total), Some(pct)) =
            (dev.ram_used_mb, dev.ram_total_mb, dev.ram_used_percent)
        {
            hw_row = hw_row.push(charts::metric_card(
                widget::column::with_capacity(3)
                    .spacing(6)
                    .push(widget::text::title4("Memória RAM (ADB)"))
                    .push(widget::text::caption(format!(
                        "{used:.0} MB / {total:.0} MB ({pct:.1}%)"
                    )))
                    .push(charts::usage_bar(
                        pct / 100.0,
                        charts::color_for_percent(pct),
                        10.0,
                    )),
                Length::FillPortion(1),
            ));
        }
        if let (Some(used), Some(total), Some(pct)) = (
            dev.storage_used_mb,
            dev.storage_total_mb,
            dev.storage_used_percent,
        ) {
            hw_row = hw_row.push(charts::metric_card(
                widget::column::with_capacity(3)
                    .spacing(6)
                    .push(widget::text::title4("Armazenamento /data (ADB)"))
                    .push(widget::text::caption(format!(
                        "{used:.0} MB / {total:.0} MB ({pct:.1}%)"
                    )))
                    .push(charts::usage_bar(
                        pct / 100.0,
                        charts::color_for_percent(pct),
                        10.0,
                    )),
                Length::FillPortion(1),
            ));
        }
        cards_col = cards_col.push(hw_row);
    }

    if dev.apps.is_empty() {
        let note = if !dev.online {
            "Ligue a TV (ou clique em 'Ligar (WoL)') e atualize o diagnóstico para visualizar os gráficos de apps."
        } else if dev.platform == "tizen" {
            "Gráficos de uso e armazenamento de apps exigem Modo Desenvolvedor ativo na TV Samsung (Apps → 12345 → Host PC IP → Reiniciar)."
        } else {
            "Gráficos de RAM, armazenamento e apps na TV SEMP exigem Depuração USB (ADB :5555) ativa em Opções do Desenvolvedor."
        };
        cards_col = cards_col.push(charts::metric_card(
            widget::column::with_capacity(2)
                .spacing(6)
                .push(widget::text::title4("Gráficos de Uso & Armazenamento de Apps"))
                .push(widget::text::body(note)),
            Length::Fill,
        ));
        return cards_col.into();
    }

    // Barra segmentada: Distribuição dos Apps
    let total = dev.summary.total_apps.max(1) as f32;
    let active_store = dev
        .apps
        .iter()
        .filter(|a| !a.is_dev_mode && a.use_count > 0)
        .count();
    let dev_count = dev.summary.dev_mode_apps;
    let unused_count = dev.summary.unused_apps;

    let seg_card = charts::metric_card(
        widget::column::with_capacity(3)
            .spacing(8)
            .push(widget::text::title4(format!(
                "Distribuição dos {} Apps Instalados ({})",
                dev.summary.total_apps,
                charts::format_bytes(dev.summary.total_apps_bytes)
            )))
            .push(charts::segmented_bar(
                vec![
                    (active_store as f32 / total, charts::COLOR_BLUE),
                    (dev_count as f32 / total, charts::COLOR_PURPLE),
                    (unused_count as f32 / total, charts::COLOR_AMBER),
                ],
                12.0,
            ))
            .push(ui::wrap_row(vec![
                charts::status_pill(format!("Loja (Ativos): {active_store}"), charts::COLOR_BLUE),
                charts::status_pill(
                    format!("Dev Mode / Sideload: {dev_count}"),
                    charts::COLOR_PURPLE,
                ),
                charts::status_pill(format!("Sem uso (0): {unused_count}"), charts::COLOR_AMBER),
            ])),
        Length::Fill,
    );
    cards_col = cards_col.push(seg_card);

    // Top 6 Mais Usados + Top 6 Maiores em Armazenamento lado a lado
    let mut by_usage: Vec<&TvAppInfo> = dev.apps.iter().collect();
    by_usage.sort_by(|a, b| b.use_count.cmp(&a.use_count).then(a.title.cmp(&b.title)));
    let max_use = by_usage.first().map(|a| a.use_count).unwrap_or(1).max(1) as f32;

    let mut usage_col = widget::column::with_capacity(7)
        .spacing(6)
        .push(widget::text::title4("Top Apps Mais Usados"));
    for app_item in by_usage.into_iter().take(6) {
        let frac = app_item.use_count as f32 / max_use;
        usage_col = usage_col.push(
            widget::column::with_capacity(2)
                .spacing(2)
                .push(
                    widget::row::with_capacity(2)
                        .push(widget::text::caption(app_item.title.clone()).width(Length::Fill))
                        .push(widget::text::caption(format!("{} usos", app_item.use_count))),
                )
                .push(charts::usage_bar(frac, charts::COLOR_CYAN, 7.0)),
        );
    }

    let mut by_size: Vec<&TvAppInfo> = dev.apps.iter().collect();
    by_size.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes).then(a.title.cmp(&b.title)));
    let max_size = by_size.first().map(|a| a.size_bytes).unwrap_or(1).max(1) as f32;

    let mut size_col = widget::column::with_capacity(7)
        .spacing(6)
        .push(widget::text::title4("Maiores Apps (Armazenamento)"));
    for app_item in by_size.into_iter().take(6) {
        let frac = app_item.size_bytes as f32 / max_size;
        let col = if app_item.use_count == 0 {
            charts::COLOR_AMBER
        } else {
            charts::COLOR_PURPLE
        };
        size_col = size_col.push(
            widget::column::with_capacity(2)
                .spacing(2)
                .push(
                    widget::row::with_capacity(2)
                        .push(widget::text::caption(app_item.title.clone()).width(Length::Fill))
                        .push(widget::text::caption(charts::format_bytes(
                            app_item.size_bytes,
                        ))),
                )
                .push(charts::usage_bar(frac, col, 7.0)),
        );
    }

    let bars_row = widget::row::with_capacity(2)
        .spacing(space_s)
        .push(charts::metric_card(usage_col, Length::FillPortion(1)))
        .push(charts::metric_card(size_col, Length::FillPortion(1)));

    cards_col = cards_col.push(bars_row);
    cards_col.into()
}

fn alerts_section<'a>(dev: &'a TvDeviceDiagnostic) -> Element<'a, Message> {
    let mut sec = settings::section().title("Alertas & Diagnóstico Inteligente");
    if dev.alerts.is_empty() {
        sec = sec.add(
            settings::item::builder("Nenhum alerta")
                .description("Tudo operando normalmente.")
                .control(charts::status_pill("OK", charts::COLOR_GREEN)),
        );
    } else {
        for al in &dev.alerts {
            sec = sec.add(
                settings::item::builder(al.title.clone())
                    .description(al.detail.clone())
                    .control(charts::status_pill(
                        alert_label(&al.level),
                        alert_color(&al.level),
                    )),
            );
        }
    }
    sec.into()
}

fn quick_actions_and_installer_section<'a>(
    app: &'a AppModel,
    dev: &'a TvDeviceDiagnostic,
) -> Element<'a, Message> {
    let target = dev.id.clone();

    let remote_btns = ui::wrap_row(vec![
        ui::btn_suggested(
            "Ligar (WoL)",
            Message::RunTvDiagAction {
                target: target.clone(),
                action: "wol".to_string(),
                app: None,
            },
        )
        .into(),
        ui::btn_destructive(
            "Power",
            Message::RunTvDiagAction {
                target: target.clone(),
                action: "key:KEY_POWER".to_string(),
                app: None,
            },
        )
        .into(),
        ui::btn_standard(
            "Vol +",
            Message::RunTvDiagAction {
                target: target.clone(),
                action: "key:KEY_VOLUP".to_string(),
                app: None,
            },
        )
        .into(),
        ui::btn_standard(
            "Vol -",
            Message::RunTvDiagAction {
                target: target.clone(),
                action: "key:KEY_VOLDOWN".to_string(),
                app: None,
            },
        )
        .into(),
        ui::btn_standard(
            "Mute",
            Message::RunTvDiagAction {
                target: target.clone(),
                action: "key:KEY_MUTE".to_string(),
                app: None,
            },
        )
        .into(),
        ui::btn_standard(
            "Home",
            Message::RunTvDiagAction {
                target: target.clone(),
                action: "key:KEY_HOME".to_string(),
                app: None,
            },
        )
        .into(),
        ui::btn_standard(
            "Source",
            Message::RunTvDiagAction {
                target: target.clone(),
                action: "key:KEY_SOURCE".to_string(),
                app: None,
            },
        )
        .into(),
        ui::btn_standard(
            if dev.platform == "android_tv" {
                "Limpar Cache (ADB)"
            } else {
                "Guia Limpeza Cache"
            },
            Message::RunTvDiagAction {
                target: target.clone(),
                action: "clear-cache".to_string(),
                app: None,
            },
        )
        .into(),
    ]);

    let pkg_placeholder = if dev.platform == "tizen" {
        "Caminho do pacote .wgt assinado (ex.: /home/.../app.wgt)..."
    } else {
        "Caminho do pacote .apk (ex.: /home/.../app.apk)..."
    };

    let installer_row = ui::wrap_row(vec![
        widget::text_input(pkg_placeholder, &app.tv_diag_package_input)
            .on_input(Message::TvDiagPackageInputChanged)
            .width(Length::Fixed(420.0))
            .into(),
        ui::btn_suggested(
            if dev.platform == "tizen" {
                "Instalar .wgt (SDB)"
            } else {
                "Instalar .apk (ADB)"
            },
            Message::InstallTvPackage(target),
        )
        .into(),
    ]);

    settings::section()
        .title("Controle Rápido & Sideload de Pacotes")
        .add(widget::container(remote_btns).padding(4))
        .add(
            settings::item::builder("Instalar Pacote Local (Dev Mode)")
                .description(if dev.platform == "tizen" {
                    "Envia e instala um pacote .wgt assinado via SDB (:26101)."
                } else {
                    "Instala um pacote .apk via ADB Wi-Fi (:5555)."
                })
                .control(installer_row),
        )
        .into()
}

fn apps_manager_section<'a>(app: &'a AppModel, dev: &'a TvDeviceDiagnostic) -> Element<'a, Message> {
    let toolbar = ui::wrap_row(vec![
        filter_btn("Todos", TvAppFilter::All, app.tv_diag_app_filter),
        filter_btn("Mais usados", TvAppFilter::MostUsed, app.tv_diag_app_filter),
        filter_btn("Sem uso (0)", TvAppFilter::Unused, app.tv_diag_app_filter),
        filter_btn("Dev Mode", TvAppFilter::DevMode, app.tv_diag_app_filter),
        widget::text_input("Buscar app por nome ou ID...", &app.tv_diag_app_search)
            .on_input(Message::TvDiagAppSearchChanged)
            .width(Length::Fixed(240.0))
            .into(),
    ]);

    let query = app.tv_diag_app_search.trim().to_ascii_lowercase();
    let mut filtered: Vec<&TvAppInfo> = dev
        .apps
        .iter()
        .filter(|item| {
            let filter_ok = match app.tv_diag_app_filter {
                TvAppFilter::All => true,
                TvAppFilter::MostUsed => item.use_count > 0,
                TvAppFilter::Unused => item.use_count == 0,
                TvAppFilter::DevMode => item.is_dev_mode,
            };
            if !filter_ok {
                return false;
            }
            if query.is_empty() {
                return true;
            }
            item.title.to_ascii_lowercase().contains(&query)
                || item.app_id.to_ascii_lowercase().contains(&query)
                || item.package_name.to_ascii_lowercase().contains(&query)
        })
        .collect();

    if app.tv_diag_app_filter == TvAppFilter::MostUsed {
        filtered.sort_by(|a, b| b.use_count.cmp(&a.use_count));
    }

    let mut sec = settings::section()
        .title(format!(
            "Gerenciador de Aplicativos ({}/{})",
            filtered.len(),
            dev.apps.len()
        ))
        .add(widget::container(toolbar).padding(4));

    if filtered.is_empty() {
        sec = sec.add(
            settings::item::builder("Nenhum aplicativo listado")
                .description(if dev.apps.is_empty() {
                    "Conecte via SDB (:26101) na Samsung ou ADB (:5555) na SEMP e clique em 'Atualizar Diagnóstico'."
                } else {
                    "Nenhum aplicativo corresponde ao filtro/busca atual."
                })
                .control(charts::status_pill("Vazio", charts::COLOR_MUTED)),
        );
        return sec.into();
    }

    for item in filtered {
        let launch_id = if dev.platform == "tizen" && !item.hub_id.is_empty() && item.hub_id.chars().all(|c| c.is_ascii_digit()) {
            item.hub_id.clone()
        } else {
            item.app_id.clone()
        };
        let pkg = if item.package_name.is_empty() {
            item.app_id.clone()
        } else {
            item.package_name.clone()
        };

        let desc = format!(
            "{} · {} · {} usos · v{} · {}",
            item.app_id,
            charts::format_bytes(item.size_bytes),
            item.use_count,
            if item.version.is_empty() { "—" } else { &item.version },
            if item.install_date.is_empty() {
                item.source.as_str()
            } else {
                item.install_date.as_str()
            }
        );

        let mut controls: Vec<Element<'_, Message>> = vec![
            charts::status_pill(
                item.source.clone(),
                if item.is_dev_mode {
                    charts::COLOR_PURPLE
                } else {
                    charts::COLOR_BLUE
                },
            ),
            ui::btn_standard(
                "Abrir",
                Message::RunTvDiagAction {
                    target: dev.id.clone(),
                    action: "launch".to_string(),
                    app: Some(launch_id),
                },
            )
            .into(),
        ];

        if dev.sdb_connected || dev.adb_connected {
            controls.push(
                ui::btn_standard(
                    "Encerrar",
                    Message::RunTvDiagAction {
                        target: dev.id.clone(),
                        action: "kill".to_string(),
                        app: Some(pkg.clone()),
                    },
                )
                .into(),
            );
        }

        if item.is_dev_mode && (dev.sdb_connected || dev.adb_connected) {
            controls.push(
                ui::btn_destructive(
                    "Desinstalar",
                    Message::RunTvDiagAction {
                        target: dev.id.clone(),
                        action: "uninstall".to_string(),
                        app: Some(pkg),
                    },
                )
                .into(),
            );
        } else if dev.platform == "tizen" {
            controls.push(charts::status_pill("Remover pela TV", charts::COLOR_MUTED));
        }

        sec = sec.add(
            settings::item::builder(item.title.clone())
                .description(desc)
                .control(ui::wrap_row(controls)),
        );
    }

    sec.into()
}

fn maintenance_checklist_section<'a>(dev: &'a TvDeviceDiagnostic) -> Element<'a, Message> {
    let mut sec = settings::section().title(format!(
        "Guia de Manutenção & Performance ({})",
        dev.platform_label
    ));
    for (idx, tip) in dev.maintenance_tips.iter().enumerate() {
        sec = sec.add(
            settings::item::builder(format!("Passo {}", idx + 1))
                .description(tip.clone())
                .control(charts::status_pill("Recomendado", charts::COLOR_CYAN)),
        );
    }
    sec.into()
}
