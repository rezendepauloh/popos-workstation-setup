use crate::app::{AppModel, Message};
use crate::models::env_entry::EnvTarget;
use crate::views::{charts, ui};
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget::{self, settings};

pub fn view(app: &AppModel) -> Element<'_, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let space_m = cosmic::theme::spacing().space_m;

    let header = widget::row::with_capacity(2)
        .spacing(space_s)
        .align_y(Alignment::Center)
        .push(widget::text::title2("Configurações & Cofre .env Seguro").width(Length::Fill));

    let paths_section = settings::section()
        .title("Caminhos dos Repositórios")
        .add(
            settings::item::builder("popos-workstation-setup")
                .description("Diretório contendo setup_popos.sh, scripts/, util/ e tests/.")
                .control(
                    widget::text_input("Caminho do repositório Pop!_OS", &app.popos_path_input)
                        .on_input(Message::PoposPathInputChanged)
                        .width(Length::Fixed(420.0)),
                ),
        )
        .add(
            settings::item::builder("umbrelos-scripts (Homelab)")
                .description("Diretório contendo setup_umbrelos.sh, scripts/utils/ e config.env.")
                .control(
                    widget::text_input("Caminho do repositório Homelab", &app.homelab_path_input)
                        .on_input(Message::HomelabPathInputChanged)
                        .width(Length::Fixed(420.0)),
                ),
        )
        .add(
            settings::item::builder("Persistir Caminhos")
                .description("Salva em ~/.config/workstation-hub/paths.json com permissão 0600.")
                .control(
                    widget::button::suggested("Salvar Caminhos")
                        .on_press(Message::SaveRepoPaths),
                ),
        );

    let env_toolbar = ui::wrap_row(vec![
        target_btn(EnvTarget::Popos, app.env_target),
        target_btn(EnvTarget::Homelab, app.env_target),
        widget::text_input("Filtrar variável...", &app.env_search)
            .on_input(Message::EnvSearchChanged)
            .width(Length::Fixed(240.0))
            .into(),
        ui::btn_standard("Recarregar", Message::ReloadCurrentEnv).into(),
        ui::btn_suggested("Salvar (chmod 0600)", Message::SaveCurrentEnv).into(),
    ]);

    let total_vars = app.env_entries.len();
    let filled_vars = app
        .env_entries
        .iter()
        .filter(|e| !e.value.trim().is_empty())
        .count();
    let secret_vars = app.env_entries.iter().filter(|e| e.is_secret).count();
    let filled_frac = if total_vars > 0 {
        filled_vars as f32 / total_vars as f32
    } else {
        0.0
    };

    let vault_card = charts::metric_card(
        widget::row::with_capacity(2)
            .spacing(14)
            .align_y(Alignment::Center)
            .push(charts::donut_gauge(
                filled_frac,
                charts::COLOR_PURPLE,
                format!("{:.0}%", filled_frac * 100.0),
                format!("{filled_vars}/{total_vars}"),
                70.0,
            ))
            .push(
                widget::column::with_capacity(2)
                    .spacing(6)
                    .width(Length::Fill)
                    .push(widget::text::title4(format!(
                        "Cofre Seguro · {}",
                        app.env_target.label()
                    )))
                    .push(ui::wrap_row(vec![
                        charts::status_pill(
                            format!("Preenchidas: {filled_vars}/{total_vars}"),
                            charts::COLOR_GREEN,
                        ),
                        charts::status_pill(
                            format!("Segredos protegidos: {secret_vars}"),
                            charts::COLOR_PURPLE,
                        ),
                        charts::status_pill(
                            if app.env_loaded_from_example {
                                "Origem: .env.example (salve para criar)"
                            } else {
                                "Permissão: chmod 0600"
                            },
                            if app.env_loaded_from_example {
                                charts::COLOR_AMBER
                            } else {
                                charts::COLOR_CYAN
                            },
                        ),
                    ])),
            ),
        Length::Fill,
    );

    let mut col = widget::column::with_capacity(17)
        .spacing(space_m)
        .push(header)
        .push(paths_section)
        .push(vault_card)
        .push(env_toolbar);

    if let Some(msg) = &app.env_status_msg {
        col = col.push(
            settings::section()
                .title(format!("Editor {}", app.env_target.label()))
                .add(
                    settings::item::builder("Status do Arquivo")
                        .control(widget::text::caption(msg.clone())),
                ),
        );
    }

    let query = app.env_search.trim().to_ascii_lowercase();
    let mut section_order: Vec<String> = Vec::new();
    let mut grouped: std::collections::HashMap<String, Vec<(usize, &crate::models::env_entry::EnvVarItem)>> =
        std::collections::HashMap::new();

    for (idx, item) in app.env_entries.iter().enumerate() {
        if !query.is_empty()
            && !item.key.to_ascii_lowercase().contains(&query)
            && !item.section.to_ascii_lowercase().contains(&query)
            && !item.comment.to_ascii_lowercase().contains(&query)
        {
            continue;
        }
        let sec_name = if item.section.trim().is_empty() {
            "Geral".to_string()
        } else {
            item.section.clone()
        };
        if !grouped.contains_key(&sec_name) {
            section_order.push(sec_name.clone());
        }
        grouped.entry(sec_name).or_default().push((idx, item));
    }

    for sec_name in section_order {
        let mut sec = settings::section().title(sec_name.clone());
        if let Some(items) = grouped.get(&sec_name) {
            for (idx, item) in items {
                let idx = *idx;
                let mut input = widget::text_input("Valor...", &item.value)
                    .on_input(move |v| Message::EnvValueChanged(idx, v))
                    .width(Length::Fixed(320.0));
                if item.is_secret && !item.revealed {
                    input = input.password();
                }

                let mut ctrl = widget::row::with_capacity(2)
                    .spacing(space_s)
                    .align_y(Alignment::Center)
                    .push(input);

                if item.is_secret {
                    ctrl = ctrl.push(
                        widget::button::standard(if item.revealed { "Ocultar" } else { "Revelar" })
                            .on_press(Message::ToggleEnvReveal(idx)),
                    );
                }

                sec = sec.add(
                    settings::item::builder(&item.key)
                        .description(item.comment.clone())
                        .control(ctrl),
                );
            }
        }
        col = col.push(sec);
    }

    ui::page_scroll(col)
}

fn target_btn(target: EnvTarget, active: EnvTarget) -> Element<'static, Message> {
    if target == active {
        widget::button::suggested(target.label())
            .on_press(Message::SwitchEnvTarget(target))
            .into()
    } else {
        widget::button::standard(target.label())
            .on_press(Message::SwitchEnvTarget(target))
            .into()
    }
}
