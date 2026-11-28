use crate::app::{AppModel, Message, TestTarget};
use crate::services::log_service::{TestRunMetrics, parse_test_execution_metrics};
use crate::views::{charts, ui};
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget::{self, settings};
use std::collections::HashMap;

pub fn view(app: &AppModel) -> Element<'_, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let space_m = cosmic::theme::spacing().space_m;

    // Extrai métricas reais das execuções de testes registradas no histórico do Hub
    let runs: Vec<TestRunMetrics> = app
        .snapshot
        .hub_executions
        .iter()
        .filter_map(parse_test_execution_metrics)
        .collect();

    let mut latest_by_suite: HashMap<&str, &TestRunMetrics> = HashMap::new();
    for r in &runs {
        latest_by_suite.entry(r.suite_key.as_str()).or_insert(r);
    }

    let total_passed: usize = runs.iter().map(|r| r.passed).sum();
    let total_failed: usize = runs.iter().map(|r| r.failed).sum();
    let total_ignored: usize = runs.iter().map(|r| r.ignored).sum();
    let total_cases = total_passed + total_failed + total_ignored;
    let overall_rate = if total_passed + total_failed > 0 {
        total_passed as f32 / (total_passed + total_failed) as f32
    } else {
        0.0
    };
    let overall_col = if total_cases == 0 {
        charts::COLOR_MUTED
    } else if total_failed == 0 {
        charts::COLOR_GREEN
    } else if overall_rate >= 0.8 {
        charts::COLOR_AMBER
    } else {
        charts::COLOR_RED
    };

    let header = widget::row::with_capacity(2)
        .spacing(space_s)
        .align_y(Alignment::Center)
        .push(widget::text::title2("Suítes de Testes Automatizados").width(Length::Fill))
        .push(widget::button::standard("Atualizar Histórico").on_press(Message::RefreshSnapshot));

    // ========================================================================
    // 1. Painel Visual de Resultados (Donut + Histórico de Aprovação)
    // ========================================================================
    let summary_bar_segments = if total_cases > 0 {
        let sum = total_cases as f32;
        vec![
            (total_passed as f32 / sum, charts::COLOR_GREEN),
            (total_failed as f32 / sum, charts::COLOR_RED),
            (total_ignored as f32 / sum, charts::COLOR_MUTED),
        ]
    } else {
        vec![]
    };

    let approval_card = charts::metric_card(
        widget::row::with_capacity(2)
            .spacing(14)
            .align_y(Alignment::Center)
            .push(charts::donut_gauge(
                overall_rate,
                overall_col,
                if total_cases > 0 {
                    format!("{:.0}%", overall_rate * 100.0)
                } else {
                    "—".to_string()
                },
                "Aprovação",
                78.0,
            ))
            .push(
                widget::column::with_capacity(3)
                    .spacing(6)
                    .width(Length::Fill)
                    .push(widget::text::title4(format!(
                        "Resumo Geral ({} execuções)",
                        runs.len()
                    )))
                    .push(ui::wrap_row(vec![
                        charts::status_pill(
                            format!("Passaram: {total_passed}"),
                            if total_passed > 0 {
                                charts::COLOR_GREEN
                            } else {
                                charts::COLOR_MUTED
                            },
                        ),
                        charts::status_pill(
                            format!("Falharam: {total_failed}"),
                            if total_failed > 0 {
                                charts::COLOR_RED
                            } else {
                                charts::COLOR_MUTED
                            },
                        ),
                        charts::status_pill(
                            format!("Ignorados: {total_ignored}"),
                            charts::COLOR_MUTED,
                        ),
                    ]))
                    .push(charts::segmented_bar(summary_bar_segments, 8.0)),
            ),
        Length::Fill,
    );

    // Histórico cronológico (mais antigo -> mais recente) da taxa de aprovação por execução
    let mut history_series: Vec<f32> = runs
        .iter()
        .take(20)
        .map(TestRunMetrics::pass_rate_percent)
        .collect();
    history_series.reverse();

    let last_run_pill = match runs.first() {
        Some(last) => {
            let col = if last.failed == 0 && last.succeeded {
                charts::COLOR_GREEN
            } else {
                charts::COLOR_RED
            };
            charts::status_pill(
                format!(
                    "Última: {}/{} ({})",
                    last.passed,
                    last.passed + last.failed,
                    last.timestamp
                ),
                col,
            )
        }
        None => charts::status_pill("Nenhuma execução registrada ainda", charts::COLOR_MUTED),
    };

    let history_card = charts::metric_card(
        widget::column::with_capacity(2)
            .spacing(8)
            .push(
                widget::row::with_capacity(3)
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(widget::text::title4("Histórico de Aprovação"))
                    .push(widget::space::horizontal())
                    .push(last_run_pill),
            )
            .push(charts::area_chart(
                history_series,
                100.0,
                overall_col,
                68.0,
                Some("100%".to_string()),
            )),
        Length::Fill,
    );

    let top_row = widget::row::with_capacity(2)
        .spacing(12)
        .push(approval_card)
        .push(history_card);

    // ========================================================================
    // 2. Suítes Pop!_OS & Homelab com Indicador da Última Execução
    // ========================================================================
    let popos_sec = settings::section()
        .title("Workstation Pop!_OS (popos-workstation-setup)")
        .add(suite_row(
            "Suíte Unificada (tests/run_all.py)",
            "Valida sintaxe Bash, daemons Python, patch binário, segurança e coerência dos 28 módulos.",
            latest_by_suite.get("popos_full").copied(),
            "Executar Suíte Pop!_OS",
            true,
            TestTarget::PoposFull,
        ))
        .add(suite_row(
            "Workstation Hub Rust (cargo test)",
            "Executa testes unitários e de integração do próprio aplicativo GUI em Rust.",
            latest_by_suite.get("hub_rust").copied(),
            "Executar cargo test",
            false,
            TestTarget::HubRust,
        ))
        .add(suite_row(
            "Sandbox End-to-End em Docker (tests/test_in_docker.sh)",
            "Constrói e executa validação isolada em container Docker com binários mockados.",
            latest_by_suite.get("popos_docker").copied(),
            "Executar Sandbox Docker",
            false,
            TestTarget::PoposDocker,
        ));

    let homelab_sec = settings::section()
        .title("Homelab umbrelOS (umbrelos-scripts)")
        .add(suite_row(
            "Suíte Completa do Homelab (tests/run_all.py)",
            "Executa todos os testes unitários e de integração remota via SSH.",
            latest_by_suite.get("homelab_full").copied(),
            "Executar Tudo",
            true,
            TestTarget::HomelabFull,
        ))
        .add(suite_row(
            "Apenas Testes Unitários (--unit)",
            "Valida sintaxe Bash, Compose YAML e consistência sem acessar o Mini PC.",
            latest_by_suite.get("homelab_unit").copied(),
            "Unitários (--unit)",
            false,
            TestTarget::HomelabUnit,
        ))
        .add(suite_row(
            "Apenas Integração Remota (--integration)",
            "Verifica discos/montagens, Samba, containers Docker, HTTP e túneis zrok/Tailscale.",
            latest_by_suite.get("homelab_integration").copied(),
            "Integração (--integration)",
            false,
            TestTarget::HomelabIntegration,
        ));

    let col = widget::column::with_capacity(4)
        .spacing(space_m)
        .push(header)
        .push(top_row)
        .push(popos_sec)
        .push(homelab_sec);

    ui::page_scroll(col)
}

fn suite_row<'a>(
    title: &'static str,
    description: &'static str,
    last: Option<&TestRunMetrics>,
    btn_label: &'static str,
    suggested: bool,
    target: TestTarget,
) -> Element<'a, Message> {
    let status_pill = match last {
        Some(m) => {
            let active = m.passed + m.failed;
            let col = if m.failed == 0 && m.succeeded {
                charts::COLOR_GREEN
            } else {
                charts::COLOR_RED
            };
            let txt = if m.failed == 0 {
                format!("✔ {}/{} ({:.0}%)", m.passed, active.max(1), m.pass_rate_percent())
            } else {
                format!("✖ {} falha(s) ({}/{})", m.failed, m.passed, active)
            };
            charts::status_pill(txt, col)
        }
        None => charts::status_pill("Sem histórico", charts::COLOR_MUTED),
    };

    let btn: Element<'a, Message> = if suggested {
        widget::button::suggested(btn_label)
            .on_press(Message::RunTestTarget(target))
            .into()
    } else {
        widget::button::standard(btn_label)
            .on_press(Message::RunTestTarget(target))
            .into()
    };

    let mut left_col = widget::column::with_capacity(3)
        .spacing(4)
        .width(Length::Fill)
        .push(widget::text::body(title))
        .push(widget::text::caption(description));

    if let Some(m) = last {
        let total = m.total().max(1) as f32;
        left_col = left_col.push(
            widget::container(charts::segmented_bar(
                vec![
                    (m.passed as f32 / total, charts::COLOR_GREEN),
                    (m.failed as f32 / total, charts::COLOR_RED),
                    (m.ignored as f32 / total, charts::COLOR_MUTED),
                ],
                5.0,
            ))
            .width(Length::Fixed(220.0)),
        );
    }

    settings::item_row(vec![
        left_col.into(),
        status_pill,
        btn,
    ])
    .into()
}
