use crate::app::{AppModel, Message};
use crate::models::status::{PanelAppletInfo, PanelSegment, PanelTarget};
use crate::views::{charts, ui};
use cosmic::iced::{Alignment, Border, Color, Length};
use cosmic::prelude::*;
use cosmic::widget::{self, icon, settings};
use std::path::Path;

fn render_real_icon(icon_spec: &str, size: u16) -> Element<'static, Message> {
    let trimmed = icon_spec.trim();
    if trimmed.is_empty() {
        return icon::from_name("application-x-executable-symbolic")
            .size(size)
            .into();
    }
    if Path::new(trimmed).is_absolute() && Path::new(trimmed).exists() {
        icon::icon(icon::from_path(std::path::PathBuf::from(trimmed)))
            .size(size)
            .into()
    } else {
        icon::from_name(trimmed.to_string()).size(size).into()
    }
}

fn draggable_panel_tile(
    applet: &PanelAppletInfo,
    dragging_id: Option<&str>,
    hover_id: Option<&str>,
) -> Element<'static, Message> {
    let is_dragging = dragging_id == Some(applet.id.as_str());
    let is_drop_target = dragging_id.is_some()
        && !is_dragging
        && hover_id == Some(applet.id.as_str());

    let tile_content = widget::column::with_capacity(2)
        .spacing(4)
        .align_x(Alignment::Center)
        .push(render_real_icon(&applet.icon, 26))
        .push(widget::text::caption(applet.name.clone()));

    let styled = widget::container(tile_content)
        .padding([8, 10])
        .class(cosmic::theme::Container::custom(move |_theme| {
            let (bg, border_color, width) = if is_dragging {
                (
                    Color::from_rgba(0.48, 0.35, 0.97, 0.28),
                    Color::from_rgb(0.48, 0.35, 0.97),
                    2.0,
                )
            } else if is_drop_target {
                (
                    Color::from_rgba(0.16, 0.72, 0.85, 0.25),
                    Color::from_rgb(0.16, 0.72, 0.85),
                    2.0,
                )
            } else {
                (
                    Color::from_rgba(1.0, 1.0, 1.0, 0.05),
                    Color::from_rgba(1.0, 1.0, 1.0, 0.14),
                    1.0,
                )
            };
            cosmic::iced::widget::container::Style {
                background: Some(cosmic::iced::Background::Color(bg)),
                border: Border {
                    color: border_color,
                    width,
                    radius: 8.0.into(),
                },
                ..Default::default()
            }
        }));

    let id_press = applet.id.clone();
    let id_enter = applet.id.clone();
    let id_release = applet.id.clone();
    let seg = applet.segment;

    widget::mouse_area(styled)
        .on_press(Message::StartDragPanelApplet(id_press))
        .on_enter(Message::HoverDragPanelApplet(Some(id_enter)))
        .on_exit(Message::HoverDragPanelApplet(None))
        .on_release(Message::DropPanelAppletOn(id_release, seg))
        .into()
}

fn segment_drop_zone<'a>(
    label: &'static str,
    seg: PanelSegment,
    items: &[&PanelAppletInfo],
    dragging_id: Option<&str>,
    hover_id: Option<&str>,
) -> Element<'a, Message> {
    let mut row = widget::row::with_capacity(items.len().max(1))
        .spacing(8)
        .align_y(Alignment::Center);

    if items.is_empty() {
        row = row.push(widget::text::caption("Solte aqui"));
    } else {
        for applet in items {
            row = row.push(draggable_panel_tile(applet, dragging_id, hover_id));
        }
    }

    let header = widget::mouse_area(
        widget::container(widget::text::caption(label))
            .padding([4, 8])
            .class(cosmic::theme::Container::custom(move |_theme| {
                cosmic::iced::widget::container::Style {
                    background: Some(cosmic::iced::Background::Color(Color::from_rgba(
                        1.0, 1.0, 1.0, 0.08,
                    ))),
                    border: Border {
                        color: Color::from_rgba(1.0, 1.0, 1.0, 0.18),
                        width: 1.0,
                        radius: 6.0.into(),
                    },
                    ..Default::default()
                }
            })),
    )
    .on_release(Message::DropPanelAppletOn(String::new(), seg));

    widget::column::with_capacity(2)
        .spacing(6)
        .push(header)
        .push(row)
        .into()
}

fn applet_row(
    applet: &PanelAppletInfo,
    idx_in_seg: usize,
    seg_len: usize,
    dragging_id: Option<&str>,
) -> Element<'static, Message> {
    let visible = applet.segment != PanelSegment::Hidden;
    let id_for_toggle = applet.id.clone();

    let mut actions = widget::row::with_capacity(6)
        .spacing(6)
        .align_y(Alignment::Center);

    if visible {
        if idx_in_seg > 0 {
            actions = actions.push(
                widget::button::standard("↑")
                    .on_press(Message::MovePanelAppletStep(applet.id.clone(), -1)),
            );
        }
        if idx_in_seg + 1 < seg_len {
            actions = actions.push(
                widget::button::standard("↓")
                    .on_press(Message::MovePanelAppletStep(applet.id.clone(), 1)),
            );
        }
        if applet.segment != PanelSegment::Start {
            actions = actions.push(
                widget::button::standard("Início")
                    .on_press(Message::SetPanelAppletSegment(
                        applet.id.clone(),
                        PanelSegment::Start,
                    )),
            );
        }
        if applet.segment != PanelSegment::Center {
            actions = actions.push(
                widget::button::standard("Centro")
                    .on_press(Message::SetPanelAppletSegment(
                        applet.id.clone(),
                        PanelSegment::Center,
                    )),
            );
        }
        if applet.segment != PanelSegment::End {
            actions = actions.push(
                widget::button::standard("Fim")
                    .on_press(Message::SetPanelAppletSegment(
                        applet.id.clone(),
                        PanelSegment::End,
                    )),
            );
        }
    }

    actions = actions.push(widget::toggler(visible).on_toggle(move |on| {
        let target = if on {
            PanelSegment::End
        } else {
            PanelSegment::Hidden
        };
        Message::SetPanelAppletSegment(id_for_toggle.clone(), target)
    }));

    let desc = if applet.comment.is_empty() {
        applet.id.clone()
    } else {
        applet.comment.clone()
    };

    let is_dragging = dragging_id == Some(applet.id.as_str());
    let title_label = if is_dragging {
        format!("⠿ {} (arrastando...)", applet.name)
    } else if visible {
        format!("⠿ {}", applet.name)
    } else {
        applet.name.clone()
    };

    let row_el = settings::item_row(vec![
        render_real_icon(&applet.icon, 28),
        widget::column::with_capacity(2)
            .spacing(2)
            .width(Length::Fill)
            .push(widget::text::body(title_label))
            .push(widget::text::caption(desc))
            .into(),
        actions.into(),
    ]);

    if visible {
        widget::mouse_area(row_el)
            .on_press(Message::StartDragPanelApplet(applet.id.clone()))
            .on_enter(Message::HoverDragPanelApplet(Some(applet.id.clone())))
            .on_release(Message::DropPanelAppletOn(applet.id.clone(), applet.segment))
            .into()
    } else {
        row_el.into()
    }
}

pub fn view(app: &AppModel) -> Element<'_, Message> {
    let info = &app.snapshot.panel_tray_info;
    let active_tab = app.panel_tray_tab;
    let is_dock = active_tab == PanelTarget::Dock;
    let active_applets: &[PanelAppletInfo] = if is_dock {
        &info.dock_applets
    } else {
        &info.applets
    };
    let dragging_id = app.dragging_panel_applet.as_deref();
    let hover_id = app.drag_hover_panel_applet.as_deref();

    let header = widget::row::with_capacity(3)
        .spacing(12)
        .align_y(Alignment::Center)
        .push(widget::text::title2("Painel, Dock & Bandeja (Tray)"))
        .push(widget::space::horizontal())
        .push(widget::button::standard("Atualizar Ícones").on_press(Message::RefreshSnapshot));

    let tab_panel_btn = if !is_dock {
        widget::button::suggested("Painel Superior & Tray")
    } else {
        widget::button::standard("Painel Superior & Tray")
    }
    .on_press(Message::SelectPanelTrayTab(PanelTarget::Panel));

    let tab_dock_btn = if is_dock {
        widget::button::suggested("Dock Inferior")
    } else {
        widget::button::standard("Dock Inferior")
    }
    .on_press(Message::SelectPanelTrayTab(PanelTarget::Dock));

    let subtabs = widget::row::with_capacity(2)
        .spacing(8)
        .align_y(Alignment::Center)
        .push(tab_panel_btn)
        .push(tab_dock_btn);

    let start_items: Vec<&PanelAppletInfo> = active_applets
        .iter()
        .filter(|a| a.segment == PanelSegment::Start)
        .collect();
    let center_items: Vec<&PanelAppletInfo> = active_applets
        .iter()
        .filter(|a| a.segment == PanelSegment::Center)
        .collect();
    let end_items: Vec<&PanelAppletInfo> = active_applets
        .iter()
        .filter(|a| a.segment == PanelSegment::End)
        .collect();
    let hidden_items: Vec<&PanelAppletInfo> = active_applets
        .iter()
        .filter(|a| a.segment == PanelSegment::Hidden)
        .collect();

    let total_applets = active_applets.len();
    let start_cnt = start_items.len();
    let center_cnt = center_items.len();
    let end_cnt = end_items.len();
    let visible_cnt = start_cnt + center_cnt + end_cnt;
    let vis_frac = if total_applets > 0 {
        visible_cnt as f32 / total_applets as f32
    } else {
        0.0
    };
    let active_ind = info.managed_indicators.iter().filter(|i| i.active).count();
    let total_ind = info.managed_indicators.len();

    let summary_card = charts::metric_card(
        widget::row::with_capacity(2)
            .spacing(14)
            .align_y(Alignment::Center)
            .push(charts::donut_gauge(
                vis_frac,
                charts::COLOR_PURPLE,
                format!("{visible_cnt}/{total_applets}"),
                "Visíveis",
                72.0,
            ))
            .push(
                widget::column::with_capacity(2)
                    .spacing(6)
                    .width(Length::Fill)
                    .push(widget::text::title4("Distribuição do Painel & Bandeja"))
                    .push(ui::wrap_row(vec![
                        charts::status_pill(format!("Início: {start_cnt}"), charts::COLOR_CYAN),
                        charts::status_pill(format!("Centro: {center_cnt}"), charts::COLOR_BLUE),
                        charts::status_pill(format!("Fim: {end_cnt}"), charts::COLOR_PURPLE),
                        charts::status_pill(
                            format!("Tray Ativos: {}", info.tray_items.len()),
                            charts::COLOR_GREEN,
                        ),
                        charts::status_pill(
                            format!("Indicadores: {active_ind}/{total_ind}"),
                            if active_ind == total_ind && total_ind > 0 {
                                charts::COLOR_GREEN
                            } else {
                                charts::COLOR_AMBER
                            },
                        ),
                    ])),
            ),
        Length::Fill,
    );

    // 0. Interactive COSMIC Top Panel Strip (Click & Drag to Reorder — includes YapCap, Minimon, etc.)
    let scope_name = if is_dock {
        "Dock Inferior COSMIC"
    } else {
        "Painel Superior COSMIC"
    };
    let end_zone_label = if is_dock {
        "Fim (Direita)"
    } else {
        "Fim (Direita — inclui Sysmon, Status Hub)"
    };
    let panel_bar = widget::row::with_capacity(5)
        .spacing(18)
        .padding([10, 14])
        .align_y(Alignment::Start)
        .push(segment_drop_zone(
            "Início (Esquerda)",
            PanelSegment::Start,
            &start_items,
            dragging_id,
            hover_id,
        ))
        .push(segment_drop_zone(
            "Centro",
            PanelSegment::Center,
            &center_items,
            dragging_id,
            hover_id,
        ))
        .push(segment_drop_zone(
            end_zone_label,
            PanelSegment::End,
            &end_items,
            dragging_id,
            hover_id,
        ));

    let mut panel_preview_sec = settings::section().title(format!(
        "Prévia Interativa — {scope_name} (Clique e arraste um ícone sobre outro para reposicionar)"
    ));
    if let Some(drag_id) = dragging_id {
        let drag_name = active_applets
            .iter()
            .find(|a| a.id == drag_id)
            .map(|a| a.name.as_str())
            .unwrap_or(drag_id);
        panel_preview_sec = panel_preview_sec.add(settings::item_row(vec![
            widget::text::body(format!(
                "Arrastando: {drag_name} — solte sobre outro ícone ou sobre o título de um segmento."
            ))
            .width(Length::Fill)
            .into(),
            widget::button::standard("Cancelar")
                .on_press(Message::CancelDragPanelApplet)
                .into(),
        ]));
    }
    panel_preview_sec = panel_preview_sec.add(widget::scrollable(panel_bar).direction(
        cosmic::iced::widget::scrollable::Direction::Horizontal(Default::default()),
    ));

    // 1. Visual strip of active Tray Icons (Click & Drag to reorder via Status Hub!)
    let dragging_tray = app.dragging_tray_item.as_deref();
    let hover_tray = app.drag_hover_tray_item.as_deref();

    let mut tray_strip = widget::row::with_capacity(12)
        .spacing(10)
        .padding([10, 14])
        .align_y(Alignment::Center);

    if info.tray_items.is_empty() {
        tray_strip = tray_strip.push(widget::text::caption(
            "Nenhum ícone ativo encontrado na bandeja StatusNotifierWatcher.",
        ));
    } else {
        for item in &info.tray_items {
            let is_dragging = dragging_tray == Some(item.id.as_str());
            let is_drop_target =
                dragging_tray.is_some() && !is_dragging && hover_tray == Some(item.id.as_str());
            let label = if item.pinned {
                format!("📌 {}", item.title)
            } else {
                item.title.clone()
            };
            let tile = widget::column::with_capacity(2)
                .spacing(4)
                .align_x(Alignment::Center)
                .push(render_real_icon(&item.icon, 30))
                .push(widget::text::caption(label));

            let is_pinned = item.pinned;
            let styled = widget::container(tile)
                .padding([8, 10])
                .class(cosmic::theme::Container::custom(move |_theme| {
                    let (bg, border_color, width) = if is_dragging {
                        (
                            Color::from_rgba(0.48, 0.35, 0.97, 0.28),
                            Color::from_rgb(0.48, 0.35, 0.97),
                            2.0,
                        )
                    } else if is_drop_target {
                        (
                            Color::from_rgba(0.16, 0.72, 0.85, 0.25),
                            Color::from_rgb(0.16, 0.72, 0.85),
                            2.0,
                        )
                    } else if is_pinned {
                        (
                            Color::from_rgba(0.18, 0.75, 0.45, 0.14),
                            Color::from_rgba(0.18, 0.75, 0.45, 0.45),
                            1.0,
                        )
                    } else {
                        (
                            Color::from_rgba(1.0, 1.0, 1.0, 0.05),
                            Color::from_rgba(1.0, 1.0, 1.0, 0.14),
                            1.0,
                        )
                    };
                    cosmic::iced::widget::container::Style {
                        background: Some(cosmic::iced::Background::Color(bg)),
                        border: Border {
                            color: border_color,
                            width,
                            radius: 8.0.into(),
                        },
                        ..Default::default()
                    }
                }));

            if info.status_hub_active {
                let id_press = item.id.clone();
                let id_enter = item.id.clone();
                let id_release = item.id.clone();
                tray_strip = tray_strip.push(
                    widget::mouse_area(styled)
                        .on_press(Message::StartDragTrayItem(id_press))
                        .on_enter(Message::HoverDragTrayItem(Some(id_enter)))
                        .on_exit(Message::HoverDragTrayItem(None))
                        .on_release(Message::DropTrayItemOn(id_release)),
                );
            } else {
                tray_strip = tray_strip.push(
                    widget::button::custom(styled)
                        .padding(0)
                        .on_press(Message::ActivateTrayItem(
                            item.bus_name.clone(),
                            item.object_path.clone(),
                        )),
                );
            }
        }
    }

    let strip_title = if info.status_hub_active {
        "Bandeja Ativa — Status Hub (Clique e arraste para reordenar • 📌 = Fixado no painel)"
    } else {
        "Prévia Visual da Bandeja Ativa (Clique no ícone para abrir/ativar)"
    };
    let mut strip_sec = settings::section().title(strip_title);
    if let Some(drag_id) = dragging_tray {
        let drag_name = info
            .tray_items
            .iter()
            .find(|i| i.id == drag_id)
            .map(|i| i.title.as_str())
            .unwrap_or(drag_id);
        strip_sec = strip_sec.add(settings::item_row(vec![
            widget::text::body(format!(
                "Arrastando na bandeja: {drag_name} — solte sobre outro ícone para reposicionar."
            ))
            .width(Length::Fill)
            .into(),
            widget::button::standard("Cancelar")
                .on_press(Message::CancelDragTrayItem)
                .into(),
        ]));
    }
    strip_sec = strip_sec.add(widget::scrollable(tray_strip).direction(
        cosmic::iced::widget::scrollable::Direction::Horizontal(Default::default()),
    ));

    // 2. Managed Tray Indicators (Exibir / Ocultar ao vivo)
    let mut managed_sec =
        settings::section().title("Indicadores de Bandeja (Exibir / Ocultar)");
    for ind in &info.managed_indicators {
        let unit_toggle = ind.unit.clone();
        let unit_restart = ind.unit.clone();
        managed_sec = managed_sec.add(settings::item_row(vec![
            render_real_icon(&ind.icon, 28),
            widget::column::with_capacity(2)
                .spacing(2)
                .width(Length::Fill)
                .push(widget::text::body(ind.label.clone()))
                .push(widget::text::caption(format!(
                    "{} — {}",
                    ind.unit,
                    if ind.active { "Visível na bandeja" } else { "Oculto (parado)" }
                )))
                .into(),
            widget::row::with_capacity(2)
                .spacing(8)
                .align_y(Alignment::Center)
                .push(
                    widget::button::standard("Reiniciar")
                        .on_press(Message::RestartTrayIndicator(unit_restart)),
                )
                .push(widget::toggler(ind.active).on_toggle(move |show| {
                    Message::ToggleTrayIndicator(unit_toggle.clone(), show)
                }))
                .into(),
        ]));
    }

    // 3. All active D-Bus StatusNotifierItem apps
    let mut sni_sec = settings::section().title("Apps Ativos na Bandeja (StatusNotifierItem)");
    let tray_len = info.tray_items.len();
    for (idx, item) in info.tray_items.iter().enumerate() {
        let mut btns = widget::row::with_capacity(5)
            .spacing(6)
            .align_y(Alignment::Center);

        if info.status_hub_active {
            if idx > 0 {
                btns = btns.push(
                    widget::button::standard("↑")
                        .on_press(Message::MoveTrayItemStep(item.id.clone(), -1)),
                );
            }
            if idx + 1 < tray_len {
                btns = btns.push(
                    widget::button::standard("↓")
                        .on_press(Message::MoveTrayItemStep(item.id.clone(), 1)),
                );
            }
            let pin_label = if item.pinned {
                "📌 Na barra"
            } else {
                "Gaveta (Fixar)"
            };
            btns = btns.push(
                widget::button::standard(pin_label)
                    .on_press(Message::ToggleTrayItemPin(item.id.clone())),
            );
        }

        btns = btns.push(
            widget::button::standard("Abrir / Ativar").on_press(Message::ActivateTrayItem(
                item.bus_name.clone(),
                item.object_path.clone(),
            )),
        );
        if let Some(unit) = &item.systemd_unit {
            btns = btns.push(
                widget::button::destructive("Ocultar").on_press(Message::ToggleTrayIndicator(
                    unit.clone(),
                    false,
                )),
            );
        }

        let row_title = if info.status_hub_active {
            format!(
                "⠿ {}{}",
                item.title,
                if item.pinned { " (Fixado)" } else { "" }
            )
        } else {
            item.title.clone()
        };

        let row_el = settings::item_row(vec![
            render_real_icon(&item.icon, 26),
            widget::column::with_capacity(2)
                .spacing(2)
                .width(Length::Fill)
                .push(widget::text::body(row_title))
                .push(widget::text::caption(format!(
                    "ID: {} | Status: {} | D-Bus: {}",
                    item.id, item.status, item.bus_name
                )))
                .into(),
            btns.into(),
        ]);

        if info.status_hub_active {
            sni_sec = sni_sec.add(
                widget::mouse_area(row_el)
                    .on_press(Message::StartDragTrayItem(item.id.clone()))
                    .on_enter(Message::HoverDragTrayItem(Some(item.id.clone())))
                    .on_release(Message::DropTrayItemOn(item.id.clone())),
            );
        } else {
            sni_sec = sni_sec.add(row_el);
        }
    }

    // 4. COSMIC Panel/Dock Applets grouped by segment
    let mut start_sec = settings::section().title(format!("{scope_name} — Segmento Inicial"));
    let mut center_sec = settings::section().title(format!("{scope_name} — Segmento Central"));
    let mut end_sec = settings::section().title(format!("{scope_name} — Segmento Final"));
    let mut hidden_sec = settings::section().title("Miniaplicativos Ocultos / Disponíveis");

    for (idx, applet) in start_items.iter().enumerate() {
        start_sec = start_sec.add(applet_row(applet, idx, start_items.len(), dragging_id));
    }
    for (idx, applet) in center_items.iter().enumerate() {
        center_sec = center_sec.add(applet_row(applet, idx, center_items.len(), dragging_id));
    }
    for (idx, applet) in end_items.iter().enumerate() {
        end_sec = end_sec.add(applet_row(applet, idx, end_items.len(), dragging_id));
    }
    for (idx, applet) in hidden_items.iter().enumerate() {
        hidden_sec = hidden_sec.add(applet_row(applet, idx, hidden_items.len(), dragging_id));
    }

    if start_items.is_empty() {
        start_sec = start_sec.add(settings::item(
            "Vazio",
            widget::text::caption("Nenhum miniaplicativo neste segmento."),
        ));
    }
    if center_items.is_empty() {
        center_sec = center_sec.add(settings::item(
            "Vazio",
            widget::text::caption("Nenhum miniaplicativo neste segmento."),
        ));
    }
    if end_items.is_empty() {
        end_sec = end_sec.add(settings::item(
            "Vazio",
            widget::text::caption("Nenhum miniaplicativo neste segmento."),
        ));
    }
    if hidden_items.is_empty() {
        hidden_sec = hidden_sec.add(settings::item(
            "Todos ativos",
            widget::text::caption("Todos os miniaplicativos detectados estão visíveis no painel."),
        ));
    }

    let mut content = widget::column::with_capacity(11)
        .spacing(16)
        .push(header)
        .push(subtabs)
        .push(summary_card)
        .push(panel_preview_sec);

    if !is_dock {
        content = content.push(strip_sec).push(managed_sec).push(sni_sec);
    }

    content = content
        .push(start_sec)
        .push(center_sec)
        .push(end_sec)
        .push(hidden_sec);

    ui::page_scroll(content)
}
