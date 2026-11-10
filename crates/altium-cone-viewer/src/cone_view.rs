use altium_cone_engine::{ConeNode, ConeTarget, ConeView};
use altium_connectivity::EndpointId;
use altium_viewer_core::Command;
use rune::tok::theme;
use rune::{El, col, el, text};

use crate::app::RuneApp;

pub type RuneCanvas = El;

pub fn render_cone(view: &ConeView, selection: Option<EndpointId>) -> RuneCanvas {
    let colors = theme(true);
    let mut canvas = col()
        .w_full()
        .h_full()
        .padding(12.0)
        .gap(6.0)
        .fill(colors.bg)
        .child(text("Cone expansion").color(colors.text));

    for node in &view.nodes {
        let (label, selected) = match node {
            ConeNode::Endpoint(endpoint) => {
                (format!("endpoint {endpoint}"), Some(*endpoint) == selection)
            }
            ConeNode::Net(net) => (format!("net {net}"), false),
        };
        canvas = canvas.child(
            el().size(420.0, 30.0)
                .radius(4.0)
                .fill(if selected {
                    colors.indicator
                } else {
                    colors.card
                })
                .child(text(label).color(colors.text)),
        );
    }

    for target in &view.frontier {
        let label = match target {
            ConeTarget::Endpoint(endpoint) => format!("Expand endpoint {endpoint}"),
            ConeTarget::Net(net) => format!("Expand net {net}"),
        };
        let command = match target {
            ConeTarget::Endpoint(endpoint) => Command::Expand(*endpoint),
            ConeTarget::Net(net) => Command::ExpandNet(*net),
        };
        canvas = canvas.child(
            el().size(420.0, 30.0)
                .fill(colors.card_border)
                .child(text(label).color(colors.text_secondary))
                .on_press(move |state: &mut RuneApp| {
                    if let Some(core) = state.core.as_mut() {
                        if let Err(error) = core.dispatch(command.clone()) {
                            state.status = error.to_string();
                        } else {
                            state.status = "Cone expanded one level".to_owned();
                        }
                    }
                }),
        );
    }
    if !view.diagnostics.is_empty() {
        canvas = canvas.child(
            text(format!("{} diagnostics", view.diagnostics.len())).color(colors.text_secondary),
        );
    }
    canvas
}
