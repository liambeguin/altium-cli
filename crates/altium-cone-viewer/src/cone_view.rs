use altium_cone_engine::{ConeNode, ConeTarget, ConeView};
use altium_connectivity::{Component, Design, EndpointId, EndpointKind, Net};
use altium_viewer_core::Command;
use rune::tok::{Theme, accent, theme};
use rune::{Color, El, LineCap, Shape, canvas, col, el, text};

use crate::app::RuneApp;
use crate::graph_layout::{self, PositionedNode};

pub type RuneCanvas = El;

pub fn render_cone(view: &ConeView, design: &Design, zoom: f32) -> RuneCanvas {
    let colors = theme(true);
    let layout = graph_layout::layout_cone(view);

    let mut edges_shape = Shape::new();
    for edge in &layout.edges {
        let color = accent(graph_layout::relation_kind_index(edge.relation), true);
        let from = [edge.from[0] * zoom, edge.from[1] * zoom];
        let to = [edge.to[0] * zoom, edge.to[1] * zoom];
        edges_shape = if edge.dashed {
            draw_dashed(edges_shape, from, to, color)
        } else {
            edges_shape.line(from, to, 2.0, LineCap::Round, color)
        };
    }

    let mut content = canvas(edges_shape).size(layout.width * zoom, layout.height * zoom);
    for node in &layout.nodes {
        content = content.child(render_node(node, view, design, &colors, zoom));
    }

    let viewport = el()
        .w_full()
        .h_full()
        .scroll_xy()
        .fill(colors.bg)
        .child(content);

    let mut root = col()
        .w_full()
        .h_full()
        .gap(6.0)
        .padding(12.0)
        .fill(colors.bg)
        .child(text("Cone expansion").color(colors.text))
        .child(
            text("Solid = fully expanded · dashed = click to expand further")
                .color(colors.text_secondary),
        )
        .child(viewport);

    if !view.diagnostics.is_empty() {
        root = root.child(
            text(format!("{} diagnostics", view.diagnostics.len())).color(colors.text_secondary),
        );
    }
    root
}

fn render_node(
    positioned: &PositionedNode,
    view: &ConeView,
    design: &Design,
    colors: &Theme,
    zoom: f32,
) -> El {
    let dark = true;
    let (title, detail) = match &positioned.node {
        ConeNode::Endpoint(id) => endpoint_label(*id, design),
        ConeNode::Net(id) => {
            let name = design
                .net(*id)
                .and_then(Net::name)
                .map(str::to_owned)
                .unwrap_or_else(|| "(unnamed net)".to_owned());
            ("Net".to_owned(), name)
        }
    };

    let mut node_box = el()
        .absolute(positioned.x * zoom, positioned.y * zoom)
        .size(
            graph_layout::BOX_WIDTH * zoom,
            graph_layout::BOX_HEIGHT * zoom,
        )
        .padding(8.0)
        .radius(6.0)
        .fill(colors.card)
        .child(
            col()
                .gap(2.0)
                .child(text(title).color(colors.text))
                .child(text(detail).color(colors.text_secondary)),
        );

    if positioned.frontier {
        let frontier_color = accent(0, dark);
        node_box = node_box.border(2.0, frontier_color).border_dash(6.0, 5.0);
        let target = match positioned.node {
            ConeNode::Endpoint(id) => ConeTarget::Endpoint(id),
            ConeNode::Net(id) => ConeTarget::Net(id),
        };
        node_box = node_box.on_press(move |state: &mut RuneApp| {
            if let Some(core) = state.core.as_mut() {
                let command = match target {
                    ConeTarget::Endpoint(id) => Command::Expand(id),
                    ConeTarget::Net(id) => Command::ExpandNet(id),
                };
                if let Err(error) = core.dispatch(command) {
                    state.status = error.to_string();
                } else {
                    state.status = "Cone expanded one level".to_owned();
                }
            }
        });
    } else {
        node_box = node_box.border(1.0, colors.card_border);
        if let Some(location) = view
            .locations
            .iter()
            .find(|location| location.node == positioned.node)
            .map(|location| location.source.clone())
        {
            node_box = node_box.on_press(move |state: &mut RuneApp| {
                if let Some(core) = state.core.as_mut() {
                    if let Err(error) = core.dispatch(Command::FocusSource(location.clone())) {
                        state.status = error.to_string();
                    } else {
                        state.status = "Jumped to source".to_owned();
                    }
                }
            });
        }
    }

    node_box
}

fn endpoint_label(endpoint_id: EndpointId, design: &Design) -> (String, String) {
    let Some(endpoint) = design.endpoint(endpoint_id) else {
        return ("Pin".to_owned(), String::new());
    };
    match endpoint.kind() {
        EndpointKind::Pin(pin_id) => {
            let Some(pin) = design.pin(*pin_id) else {
                return ("Pin".to_owned(), String::new());
            };
            let designator = design
                .component(pin.component())
                .map(Component::designator)
                .unwrap_or("?");
            (
                format!("Pin {designator}.{}", pin.number()),
                pin.name().to_owned(),
            )
        }
        EndpointKind::Port { name } => ("Port".to_owned(), name.clone()),
        EndpointKind::SheetEntry { name } => ("Sheet entry".to_owned(), name.clone()),
        EndpointKind::Label { name } => ("Label".to_owned(), name.clone()),
        EndpointKind::Power { name } => ("Power".to_owned(), name.clone()),
    }
}

/// Synthesizes a dashed line as several short solid segments; [`Shape`] has no native dash
/// pattern support.
fn draw_dashed(shape: Shape, from: [f32; 2], to: [f32; 2], color: Color) -> Shape {
    const DASH: f32 = 6.0;
    const GAP: f32 = 5.0;
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let length = dx.hypot(dy);
    if length <= 0.0 {
        return shape;
    }
    let (ux, uy) = (dx / length, dy / length);
    let mut shape = shape;
    let mut traveled = 0.0;
    while traveled < length {
        let segment_end = (traveled + DASH).min(length);
        let a = [from[0] + ux * traveled, from[1] + uy * traveled];
        let b = [from[0] + ux * segment_end, from[1] + uy * segment_end];
        shape = shape.line(a, b, 2.0, LineCap::Butt, color);
        traveled = segment_end + GAP;
    }
    shape
}
