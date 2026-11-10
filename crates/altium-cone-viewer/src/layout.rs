use altium_viewer_core::{ContextAction, SourceObjectId, Tab};
use rune::tok::theme;
use rune::{El, col, el, text};

use crate::app::RuneApp;
use crate::cone_view::render_cone;
use crate::context_menu::context_menu_for;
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
    let context_menu = state
        .core
        .as_ref()
        .and_then(|core| core.project().design.pins().next())
        .map(|pin| {
            context_menu_for(&[ContextAction::AddToNewCone(altium_cone_engine::Seed::Pin(
                pin.id(),
            ))])
        });
    let body = col()
        .w_full()
        .h_full()
        .gap(12.0)
        .padding(16.0)
        .fill(colors.bg)
        .child(text("Open a .PrjPcb or .SchDoc project").color(colors.text))
        .child(text(project_status).color(colors.text_secondary))
        .child(text(status).color(colors.text_secondary))
        .child(context_menu.unwrap_or_else(|| col().child(text("No context actions"))))
        .child(content);
    col()
        .w_full()
        .h_full()
        .fill(colors.bg)
        .child(header)
        .child(body)
}

#[allow(dead_code)]
fn _source_object_for_pin(pin: altium_connectivity::PinId) -> SourceObjectId {
    SourceObjectId::Pin(pin)
}
