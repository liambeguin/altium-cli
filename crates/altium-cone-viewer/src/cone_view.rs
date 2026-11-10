use altium_cone_engine::{ConeNode, ConeView};
use altium_connectivity::EndpointId;
use rune::tok::theme;
use rune::{El, col, el, text};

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

    if !view.frontier.is_empty() {
        canvas = canvas.child(
            el().size(420.0, 30.0).fill(colors.card_border).child(
                text(format!("expandable endpoints: {}", view.frontier.len()))
                    .color(colors.text_secondary),
            ),
        );
    }
    if !view.diagnostics.is_empty() {
        canvas = canvas.child(
            text(format!("{} diagnostics", view.diagnostics.len())).color(colors.text_secondary),
        );
    }
    canvas
}
