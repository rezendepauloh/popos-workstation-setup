use cosmic::iced::{Alignment, Background, Border, Color, Length};
use cosmic::widget::{self, container, row, text};
use cosmic::Element;

use crate::app::Message;
use crate::services::printer_service::{parse_hex_color, PrinterSnapshot};
use crate::views::ui::{btn_destructive, btn_standard, btn_suggested, page_scroll, wrap_row};

fn badge<'a>(label: &'a str, bg: Color) -> Element<'a, Message> {
    container(text::caption(label))
        .padding([3, 8])
        .style(move |_theme| container::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.15),
                width: 1.0,
                radius: 6.0.into(),
            },
            text_color: Some(Color::WHITE),
            ..Default::default()
        })
        .into()
}

fn card<'a>(content: Element<'a, Message>) -> Element<'a, Message> {
    container(content)
        .padding(14)
        .width(Length::Fill)
        .style(|theme: &cosmic::Theme| container::Style {
            background: Some(Background::Color(theme.cosmic().bg_component_color().into())),
            border: Border {
                color: theme.cosmic().bg_divider().into(),
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        })
        .into()
}

fn translate_state(state: &str) -> (&'static str, Color) {
    match state {
        "idle" => ("Ociosa", Color::from_rgb8(22, 163, 74)),
        "processing" => ("Imprimindo", Color::from_rgb8(37, 99, 235)),
        "stopped" => ("Parada / Atenção", Color::from_rgb8(220, 38, 38)),
        _ => ("Desconhecido", Color::from_rgb8(202, 138, 4)),
    }
}

pub fn view<'a>(snap: &'a PrinterSnapshot, loading: bool) -> Element<'a, Message> {
    let (state_label, state_color) = translate_state(&snap.state);

    let subtitle = if let Some(model) = &snap.model {
        format!("{} · Atualizado às {}", model, snap.collected_at)
    } else {
        format!("Atualizado às {}", snap.collected_at)
    };

    let header = row![
        widget::column::with_children(vec![
            text::title2("Impressora").into(),
            text::caption(subtitle).into(),
        ])
        .spacing(2)
        .width(Length::Fill),
        btn_standard(
            if loading { "Atualizando..." } else { "Atualizar" },
            Message::PrinterRefresh,
        ),
    ]
    .align_y(Alignment::Center)
    .spacing(12);

    // 1. Cartão de Status & Ações Rápidas
    let mut info_items: Vec<Element<'a, Message>> = vec![
        wrap_row(vec![
            text::title4(&snap.display_name).into(),
            badge(state_label, state_color),
            badge(
                if snap.is_default {
                    "Padrão do sistema"
                } else {
                    "Não definida como padrão"
                },
                if snap.is_default {
                    Color::from_rgb8(22, 163, 74)
                } else {
                    Color::from_rgb8(202, 138, 4)
                },
            ),
        ]),
    ];

    if let Some(q) = &snap.queue_name {
        info_items.push(text::caption(format!("Fila CUPS: {}", q)).into());
    }
    if let Some(h) = &snap.host {
        info_items.push(text::caption(format!("Endereço de rede: {}", h)).into());
    }
    if let Some(accepting) = snap.accepting_jobs {
        info_items.push(
            text::caption(format!(
                "Aceitando trabalhos: {}",
                if accepting { "Sim" } else { "Não" }
            ))
            .into(),
        );
    }
    if !snap.state_reasons.is_empty() {
        info_items.push(text::body(format!("Alertas: {}", snap.state_reasons.join(", "))).into());
    }
    if let Some(err) = &snap.error {
        info_items.push(text::caption(format!("Aviso: {}", err)).into());
    }

    let mut actions: Vec<Element<'a, Message>> = Vec::new();
    if let Some(q) = &snap.queue_name {
        if !snap.is_default {
            actions.push(
                btn_suggested("Definir como padrão", Message::PrinterSetDefault(q.clone())).into(),
            );
        }
        actions.push(btn_standard("Página de teste", Message::PrinterTestPage(q.clone())).into());
    }
    if let Some(h) = &snap.host {
        actions.push(
            btn_standard("Painel web", Message::LaunchUrl(format!("http://{}", h))).into(),
        );
    }
    actions.push(
        btn_standard(
            "Abrir CUPS",
            Message::LaunchUrl("http://localhost:631".to_string()),
        )
        .into(),
    );
    info_items.push(wrap_row(actions));

    let status_card = card(widget::column::with_children(info_items).spacing(8).into());

    // 2. Cartão de Níveis de Tinta (com barras coloridas reais)
    let mut ink_items: Vec<Element<'a, Message>> = vec![text::title4("Níveis de Tinta").into()];
    if snap.ink_supplies.is_empty() {
        ink_items.push(text::body("Nenhum nível de tinta reportado via IPP neste momento.").into());
    } else {
        for ink in &snap.ink_supplies {
            let (r, g, b) = parse_hex_color(&ink.color_hex);
            let ink_color = Color::from_rgb8(r, g, b);
            let swatch = container(widget::Space::new().width(14).height(14)).style(
                move |_theme| container::Style {
                    background: Some(Background::Color(ink_color)),
                    border: Border {
                        color: Color::from_rgba(0.6, 0.6, 0.6, 0.7),
                        width: 1.0,
                        radius: 4.0.into(),
                    },
                    ..Default::default()
                },
            );

            let label_row = row![
                swatch,
                text::body(&ink.name).width(Length::Fill),
                text::body(format!("{}%", ink.level)),
                badge(
                    if ink.is_low() { "Baixo" } else { "OK" },
                    if ink.is_low() {
                        Color::from_rgb8(220, 38, 38)
                    } else {
                        Color::from_rgb8(22, 163, 74)
                    },
                ),
            ]
            .spacing(8)
            .align_y(Alignment::Center);

            let filled_portion = (ink.level as u16).max(1);
            let empty_portion = 100u16.saturating_sub(ink.level as u16);

            let mut bar_children: Vec<Element<'a, Message>> = vec![
                container(widget::Space::new().width(Length::Fill).height(12))
                    .width(Length::FillPortion(filled_portion))
                    .style(move |_theme| container::Style {
                        background: Some(Background::Color(ink_color)),
                        border: Border {
                            radius: 6.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    })
                    .into(),
            ];
            if empty_portion > 0 {
                bar_children.push(
                    widget::Space::new()
                        .width(Length::FillPortion(empty_portion))
                        .height(12)
                        .into(),
                );
            }

            let track = container(row::with_children(bar_children).width(Length::Fill))
                .width(Length::Fill)
                .style(|_theme| container::Style {
                    background: Some(Background::Color(Color::from_rgba(0.5, 0.5, 0.5, 0.22))),
                    border: Border {
                        color: Color::from_rgba(0.5, 0.5, 0.5, 0.35),
                        width: 1.0,
                        radius: 6.0.into(),
                    },
                    ..Default::default()
                });

            ink_items.push(
                widget::column::with_children(vec![label_row.into(), track.into()])
                    .spacing(4)
                    .into(),
            );
        }
    }
    let ink_card = card(widget::column::with_children(ink_items).spacing(12).into());

    // 3. Cartão de Fila de Impressão
    let mut job_items: Vec<Element<'a, Message>> =
        vec![text::title4(format!("Fila de Impressão ({})", snap.jobs.len())).into()];
    if snap.jobs.is_empty() {
        job_items.push(text::body("Nenhum trabalho pendente na fila.").into());
    } else {
        for job in &snap.jobs {
            job_items.push(
                row![
                    widget::column::with_children(vec![
                        text::body(&job.id).into(),
                        text::caption(format!("Usuário: {} · Tamanho: {}", job.user, job.size))
                            .into(),
                    ])
                    .width(Length::Fill),
                    btn_destructive("Cancelar", Message::PrinterCancelJob(job.id.clone())),
                ]
                .spacing(8)
                .align_y(Alignment::Center)
                .into(),
            );
        }
    }
    let jobs_card = card(widget::column::with_children(job_items).spacing(8).into());

    // 4. Cartão de Scanner
    let mut scanner_items: Vec<Element<'a, Message>> = vec![
        row![
            text::title4(format!("Scanner ({})", snap.scanners.len())).width(Length::Fill),
            btn_suggested("Abrir Document Scanner", Message::PrinterOpenScanner),
        ]
        .align_y(Alignment::Center)
        .into(),
    ];
    if snap.scanners.is_empty() {
        scanner_items.push(text::body("Nenhum scanner detectado pelo SANE.").into());
    } else {
        for sc in &snap.scanners {
            scanner_items.push(
                widget::column::with_children(vec![
                    text::body(&sc.description).into(),
                    text::caption(&sc.uri).into(),
                ])
                .spacing(2)
                .into(),
            );
        }
    }
    let scanner_card = card(widget::column::with_children(scanner_items).spacing(8).into());

    page_scroll(
        widget::column::with_children(vec![
            header.into(),
            status_card,
            ink_card,
            jobs_card,
            scanner_card,
        ])
        .spacing(16),
    )
}
