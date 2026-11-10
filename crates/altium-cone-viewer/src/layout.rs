use altium_viewer_core::{Command, Tab};
use rune::tok::theme;
use rune::{El, col, el, text};

use crate::app::RuneApp;
use crate::cone_view::render_cone;
use crate::source_view::render_source_scene;

pub fn build_layout(state: &RuneApp) -> El {
    let colors = theme(true);
    let status = state.status.as_str();
    let project_status = if state.core.is_some() {
        "Project loaded"
    } else {
        "No project loaded"
    };
    let header = el()
        .w_full()
        .h(48.0)
        .fill(colors.card)
        .child(text("ALTIUM CONE EXPLORER").color(colors.text));
    let tabs = state
        .core
        .as_ref()
        .map(|core| {
            let active = core.active_tab().map(|(id, _)| id);
            let mut bar = col().w_full().h(38.0).gap(4.0);
            for (tab_id, tab) in core.tabs() {
                let label = match tab {
                    Tab::Source(document) => format!("Source {document}"),
                    Tab::Cone(cone) => format!("Cone {cone:?}"),
                };
                let command = Command::ActivateTab(tab_id);
                bar = bar.child(
                    el().w_full()
                        .h(30.0)
                        .fill(if Some(tab_id) == active {
                            colors.indicator
                        } else {
                            colors.card
                        })
                        .child(text(label).color(colors.text))
                        .on_press(move |state: &mut RuneApp| {
                            if let Some(core) = state.core.as_mut() {
                                if let Err(error) = core.dispatch(command.clone()) {
                                    state.status = error.to_string();
                                }
                            }
                        }),
                );
            }
            bar
        })
        .unwrap_or_else(|| col().h(0.0));
    let content = state
        .core
        .as_ref()
        .and_then(|core| core.active_tab().map(|(_, tab)| (core, tab)))
        .map_or_else(
            || {
                col()
                    .w_full()
                    .h_full()
                    .child(text("Open a project to begin"))
            },
            |(core, tab)| match tab {
                Tab::Cone(cone_id) => core
                    .cone(cone_id)
                    .map(|cone| render_cone(&cone.view(), None))
                    .unwrap_or_else(|| col().child(text("Cone tab is unavailable"))),
                Tab::Source(document_id) => core
                    .project()
                    .documents
                    .iter()
                    .find(|document| document.id == document_id)
                    .map(|document| render_source_scene(&document.scene, None))
                    .unwrap_or_else(|| col().child(text("Source document is unavailable"))),
            },
        );
    let body = col()
        .w_full()
        .h_full()
        .gap(12.0)
        .padding(16.0)
        .fill(colors.bg)
        .child(text("Open a .PrjPcb or .SchDoc project").color(colors.text))
        .child(text(project_status).color(colors.text_secondary))
        .child(text(status).color(colors.text_secondary))
        .child(tabs)
        .child(content);
    col()
        .w_full()
        .h_full()
        .fill(colors.bg)
        .child(header)
        .child(body)
}
