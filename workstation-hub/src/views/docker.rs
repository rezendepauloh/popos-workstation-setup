use crate::app::{AppModel, Message};
use crate::models::status::DockerUpdateState;
use crate::services::probe_service::short_sha;
use crate::views::{charts, ui};
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget::{self, settings};

pub fn view(app: &AppModel) -> Element<'_, Message> {
    let info = &app.snapshot.docker_info;
    let running_count = info.containers.iter().filter(|c| c.running).count();
    let total_count = info.containers.len();
    let running_frac = if total_count > 0 {
        running_count as f32 / total_count as f32
    } else {
        0.0
    };

    let total_disk_bytes: u64 = info.df_entries.iter().map(|e| e.size_bytes).sum();
    let total_reclaim_bytes: u64 = info.df_entries.iter().map(|e| e.reclaimable_bytes).sum();

    let header = widget::row::with_capacity(3)
        .spacing(12)
        .align_y(Alignment::Center)
        .push(widget::text::title2("Docker (Pop!_OS)"))
        .push(widget::space::horizontal())
        .push(widget::button::standard("Atualizar Scan").on_press(Message::RefreshSnapshot));

    // ========================================================================
    // 0. Cards Visuais: Estado dos Containers + Distribuição de Disco
    // ========================================================================
    let daemon_col = if info.daemon_active {
        charts::COLOR_GREEN
    } else {
        charts::COLOR_MUTED
    };
    let containers_card = charts::metric_card(
        widget::row::with_capacity(2)
            .spacing(14)
            .align_y(Alignment::Center)
            .push(charts::donut_gauge(
                running_frac,
                charts::COLOR_CYAN,
                format!("{running_count}/{total_count}"),
                "Ativos",
                78.0,
            ))
            .push(
                widget::column::with_capacity(3)
                    .spacing(6)
                    .width(Length::Fill)
                    .push(widget::text::title4("Daemon & Containers"))
                    .push(charts::status_pill(
                        if info.daemon_active {
                            "Daemon Ativo"
                        } else {
                            "Daemon Inativo"
                        },
                        daemon_col,
                    ))
                    .push(widget::text::caption(format!(
                        "Espaço total: {} · Recuperável: {}",
                        charts::format_bytes(total_disk_bytes),
                        charts::format_bytes(total_reclaim_bytes)
                    ))),
            ),
        Length::Fill,
    );

    let mut disk_col = widget::column::with_capacity(info.df_entries.len() + 2).spacing(6);
    disk_col = disk_col.push(
        widget::row::with_capacity(3)
            .spacing(8)
            .align_y(Alignment::Center)
            .push(widget::text::title4("Uso de Disco (docker system df)"))
            .push(widget::space::horizontal())
            .push(charts::status_pill("Em uso (azul) · Recuperável (âmbar)", charts::COLOR_AMBER)),
    );

    if info.df_entries.is_empty() {
        disk_col = disk_col.push(widget::text::caption(
            "Sem dados (clique em Atualizar Scan ou inicie o Docker).",
        ));
    } else {
        let max_bytes = info
            .df_entries
            .iter()
            .map(|e| e.size_bytes)
            .max()
            .unwrap_or(1)
            .max(1) as f32;
        for entry in &info.df_entries {
            let total_frac = (entry.size_bytes as f32 / max_bytes).clamp(0.0, 1.0);
            let reclaim_clamped = entry.reclaimable_bytes.min(entry.size_bytes);
            let used_non_reclaim = entry.size_bytes.saturating_sub(reclaim_clamped);
            let used_frac = (used_non_reclaim as f32 / max_bytes).clamp(0.0, 1.0);
            let reclaim_frac = (reclaim_clamped as f32 / max_bytes).clamp(0.0, 1.0);
            let segments = if total_frac > 0.0 {
                vec![
                    (used_frac, charts::COLOR_BLUE),
                    (reclaim_frac, charts::COLOR_AMBER),
                ]
            } else {
                vec![]
            };
            disk_col = disk_col.push(
                widget::column::with_capacity(2)
                    .spacing(3)
                    .push(
                        widget::row::with_capacity(3)
                            .spacing(8)
                            .align_y(Alignment::Center)
                            .push(widget::text::caption(format!(
                                "{} ({} total, {} ativos)",
                                entry.kind, entry.total_count, entry.active_count
                            )))
                            .push(widget::space::horizontal())
                            .push(widget::text::caption(format!(
                                "{} (recup: {})",
                                entry.size_str, entry.reclaimable_str
                            ))),
                    )
                    .push(charts::segmented_bar(segments, 8.0)),
            );
        }
    }

    let disk_card = charts::metric_card(disk_col, Length::Fill);

    let top_row = widget::row::with_capacity(2)
        .spacing(12)
        .push(containers_card)
        .push(disk_card);

    // ========================================================================
    // 1. Análise de Atualizações & Manutenção Global
    // ========================================================================
    let mut global_sec = settings::section().title("Atualizações & Manutenção Global");

    if app.docker_updates_checking {
        global_sec = global_sec.add(settings::item(
            "Análise de Atualizações",
            charts::status_pill("Verificando digests remotos em paralelo...", charts::COLOR_AMBER),
        ));
    } else if !app.docker_update_results.is_empty() {
        let mut updates_avail = 0usize;
        let mut up_to_date = 0usize;
        let mut local_or_unverifiable = 0usize;
        let mut errors = 0usize;
        for res in app.docker_update_results.values() {
            match res.state {
                DockerUpdateState::UpdateAvailable { .. } => updates_avail += 1,
                DockerUpdateState::UpToDate => up_to_date += 1,
                DockerUpdateState::LocalOrUnverifiable => local_or_unverifiable += 1,
                DockerUpdateState::Error(_) => errors += 1,
            }
        }
        let sum = (updates_avail + up_to_date + local_or_unverifiable + errors).max(1) as f32;
        let checked_at = app
            .docker_updates_checked_at
            .as_deref()
            .unwrap_or("agora");

        let upd_block = widget::column::with_capacity(2)
            .spacing(6)
            .padding([8, 12])
            .push(ui::wrap_row(vec![
                widget::text::caption(format!("Última análise ({checked_at}):")).into(),
                charts::status_pill(format!("Atualizados: {up_to_date}"), charts::COLOR_GREEN),
                charts::status_pill(
                    format!("Atualização disponível: {updates_avail}"),
                    if updates_avail > 0 {
                        charts::COLOR_AMBER
                    } else {
                        charts::COLOR_MUTED
                    },
                ),
                charts::status_pill(
                    format!("Locais: {local_or_unverifiable}"),
                    charts::COLOR_MUTED,
                ),
                charts::status_pill(
                    format!("Erros: {errors}"),
                    if errors > 0 {
                        charts::COLOR_RED
                    } else {
                        charts::COLOR_MUTED
                    },
                ),
            ]))
            .push(charts::segmented_bar(
                vec![
                    (up_to_date as f32 / sum, charts::COLOR_GREEN),
                    (updates_avail as f32 / sum, charts::COLOR_AMBER),
                    (local_or_unverifiable as f32 / sum, charts::COLOR_MUTED),
                    (errors as f32 / sum, charts::COLOR_RED),
                ],
                8.0,
            ));
        global_sec = global_sec.add(upd_block);
    }

    let global_actions = ui::wrap_row(vec![
        ui::btn_standard(
            "Analisar Disco (df -v)",
            Message::RunDockerAction("df_verbose".to_string()),
        )
        .into(),
        ui::btn_standard(
            "Limpar Imagens Não Usadas",
            Message::RunDockerAction("prune_images".to_string()),
        )
        .into(),
        ui::btn_standard(
            "Limpar Build Cache",
            Message::RunDockerAction("prune_cache".to_string()),
        )
        .into(),
        ui::btn_destructive(
            "Limpeza Geral (Prune)",
            Message::RunDockerAction("prune_system".to_string()),
        )
        .into(),
    ]);

    let check_updates_btn = if app.docker_updates_checking {
        widget::button::standard("Analisando Atualizações...").into()
    } else {
        ui::btn_suggested("Analisar Atualizações", Message::CheckDockerUpdates).into()
    };

    let daemon_actions = ui::wrap_row(vec![
        check_updates_btn,
        ui::btn_standard(
            "Atualizar Todas Imagens (Pull)",
            Message::RunDockerAction("pull_all".to_string()),
        )
        .into(),
        ui::btn_standard(
            "Iniciar Daemon",
            Message::RunDockerAction("start_daemon".to_string()),
        )
        .into(),
        ui::btn_standard(
            "Reiniciar Daemon",
            Message::RunDockerAction("restart_daemon".to_string()),
        )
        .into(),
    ]);

    global_sec = global_sec.add(
        widget::column::with_capacity(2)
            .spacing(8)
            .padding([8, 12])
            .push(global_actions)
            .push(daemon_actions),
    );

    // ========================================================================
    // 2. Containers Detectados no Pop!_OS
    // ========================================================================
    let mut containers_sec = settings::section().title("Containers Detectados no Pop!_OS");
    if info.containers.is_empty() {
        containers_sec = containers_sec.add(settings::item(
            "Nenhum container encontrado",
            widget::text::caption("Verifique se o daemon Docker está ativo ou clique em Atualizar Scan."),
        ));
    } else {
        for c in &info.containers {
            let mut subtitle = if c.compose_dir.is_empty() {
                format!("Imagem: {} | Status: {}", c.image, c.status)
            } else {
                format!(
                    "Imagem: {} | Status: {}\nCompose: {}",
                    c.image, c.status, c.compose_dir
                )
            };

            if let Some(upd) = app.docker_update_results.get(&c.name) {
                let local_info = if upd.local_version.is_empty() {
                    short_sha(&upd.local_digest)
                } else {
                    format!(
                        "v{} | {}",
                        upd.local_version.trim_start_matches('v'),
                        short_sha(&upd.local_digest)
                    )
                };
                let status_line = match &upd.state {
                    DockerUpdateState::UpToDate => {
                        format!("✔ Atualizado (local: {local_info})")
                    }
                    DockerUpdateState::UpdateAvailable { remote_digest } => {
                        format!(
                            "⬆ Atualização disponível (local: {local_info} → remoto: {})",
                            short_sha(remote_digest)
                        )
                    }
                    DockerUpdateState::LocalOrUnverifiable => {
                        format!("⚠ Build local / não verificável remotamente (local: {local_info})")
                    }
                    DockerUpdateState::Error(err) => {
                        format!("✖ Erro ao verificar atualização: {err}")
                    }
                };
                subtitle.push('\n');
                subtitle.push_str(&status_line);
            }

            let mut btns = widget::row::with_capacity(6).spacing(6);
            if c.running {
                btns = btns
                    .push(
                        widget::button::destructive("Parar").on_press(
                            Message::RunDockerContainerAction {
                                name: c.name.clone(),
                                compose_dir: c.compose_dir.clone(),
                                action: "stop".to_string(),
                            },
                        ),
                    )
                    .push(
                        widget::button::standard("Reiniciar").on_press(
                            Message::RunDockerContainerAction {
                                name: c.name.clone(),
                                compose_dir: c.compose_dir.clone(),
                                action: "restart".to_string(),
                            },
                        ),
                    );
            } else {
                btns = btns.push(
                    widget::button::suggested("Iniciar").on_press(
                        Message::RunDockerContainerAction {
                            name: c.name.clone(),
                            compose_dir: c.compose_dir.clone(),
                            action: "start".to_string(),
                        },
                    ),
                );
            }

            btns = btns.push(
                widget::button::standard("Logs").on_press(Message::RunDockerContainerAction {
                    name: c.name.clone(),
                    compose_dir: c.compose_dir.clone(),
                    action: "logs".to_string(),
                }),
            );

            if !c.compose_dir.is_empty() {
                btns = btns
                    .push(
                        widget::button::standard("Atualizar").on_press(
                            Message::RunDockerContainerAction {
                                name: c.name.clone(),
                                compose_dir: c.compose_dir.clone(),
                                action: "compose_update".to_string(),
                            },
                        ),
                    )
                    .push(
                        widget::button::standard("Reconstruir").on_press(
                            Message::RunDockerContainerAction {
                                name: c.name.clone(),
                                compose_dir: c.compose_dir.clone(),
                                action: "compose_rebuild".to_string(),
                            },
                        ),
                    );
            } else {
                btns = btns.push(
                    widget::button::standard("Atualizar").on_press(
                        Message::RunDockerContainerAction {
                            name: c.name.clone(),
                            compose_dir: String::new(),
                            action: "standalone_update".to_string(),
                        },
                    ),
                );
            }

            let dot_col = if c.running {
                charts::COLOR_GREEN
            } else {
                charts::COLOR_MUTED
            };

            containers_sec = containers_sec.add(settings::item_row(vec![
                widget::column::with_capacity(2)
                    .spacing(3)
                    .width(Length::Fill)
                    .push(
                        widget::row::with_capacity(2)
                            .spacing(8)
                            .align_y(Alignment::Center)
                            .push(charts::status_dot(dot_col, 9.0))
                            .push(widget::text::body(c.name.clone())),
                    )
                    .push(widget::text::caption(subtitle))
                    .into(),
                btns.into(),
            ]));
        }
    }

    let content = widget::column::with_capacity(4)
        .spacing(16)
        .push(header)
        .push(top_row)
        .push(global_sec)
        .push(containers_sec);

    ui::page_scroll(content)
}
