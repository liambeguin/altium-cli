use rune::tok::theme;
use rune::{El, col, el, text};

use crate::app::RuneApp;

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
    let body = col()
        .w_full()
        .h_full()
        .gap(12.0)
        .padding(16.0)
        .fill(colors.bg)
        .child(text("Open a .PrjPcb or .SchDoc project").color(colors.text))
        .child(text(project_status).color(colors.text_secondary))
        .child(text(status).color(colors.text_secondary));
    col()
        .w_full()
        .h_full()
        .fill(colors.bg)
        .child(header)
        .child(body)
}
