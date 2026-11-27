use altium_viewer_core::{Command, Tab};
use rune::tok::theme;
use rune::{El, col, el, row, text};

use crate::app::RuneApp;
use crate::cone_view::render_cone;
use crate::source_view::render_source_scene;

const ZOOM_STEP: f32 = 1.2;
const ZOOM_MIN: f32 = 0.25;
const ZOOM_MAX: f32 = 3.0;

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
                    .map(|cone| render_cone(&cone.view(), core.project().design.as_ref(), state.zoom))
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
    let is_cone_tab = state
        .core
        .as_ref()
        .and_then(|core| core.active_tab())
        .is_some_and(|(_, tab)| matches!(tab, Tab::Cone(_)));
    let zoom_controls = is_cone_tab.then(|| {
        row()
            .gap(6.0)
            .child(
                el()
                    .size(32.0, 28.0)
                    .radius(4.0)
                    .fill(colors.card)
                    .child(text("-").color(colors.text))
                    .on_press(|state: &mut RuneApp| {
                        state.zoom = (state.zoom / ZOOM_STEP).clamp(ZOOM_MIN, ZOOM_MAX);
                    }),
            )
            .child(
                el()
                    .size(56.0, 28.0)
                    .radius(4.0)
                    .fill(colors.card)
                    .child(text(format!("{:.0}%", state.zoom * 100.0)).color(colors.text))
                    .on_press(|state: &mut RuneApp| {
                        state.zoom = 1.0;
                    }),
            )
            .child(
                el()
                    .size(32.0, 28.0)
                    .radius(4.0)
                    .fill(colors.card)
                    .child(text("+").color(colors.text))
                    .on_press(|state: &mut RuneApp| {
                        state.zoom = (state.zoom * ZOOM_STEP).clamp(ZOOM_MIN, ZOOM_MAX);
                    }),
            )
    });
    let mut body = col()
        .w_full()
        .h_full()
        .gap(12.0)
        .padding(16.0)
        .fill(colors.bg)
        .child(text("Open a .PrjPcb or .SchDoc project").color(colors.text))
        .child(text(project_status).color(colors.text_secondary))
        .child(text(status).color(colors.text_secondary))
        .child(tabs);
    if let Some(zoom_controls) = zoom_controls {
        body = body.child(zoom_controls);
    }
    let body = body.child(content);
    col()
        .w_full()
        .h_full()
        .fill(colors.bg)
        .child(header)
        .child(body)
}
