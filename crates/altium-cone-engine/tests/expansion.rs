use std::sync::Arc;

use altium_cone_engine::{ConeNode, ConeState, Seed};
use altium_connectivity::{
    Component, ComponentId, CoordPoint, Design, Document, DocumentId, Endpoint, EndpointId, Net,
    NetId, Pin, PinId, SourceLocation,
};
use altium_format_types::Coord;

fn point(x: i32, y: i32) -> CoordPoint {
    CoordPoint::new(
        Coord::from_mils(x).expect("coordinate fits"),
        Coord::from_mils(y).expect("coordinate fits"),
    )
}

fn design() -> Design {
    let document = Document::new(DocumentId::from_raw(1), "sheet".to_owned(), vec![]);
    let location_a = SourceLocation::new(DocumentId::from_raw(1), "U1.1", point(0, 0));
    let location_b = SourceLocation::new(DocumentId::from_raw(1), "U2.1", point(100, 0));
    let pin_a = Pin::new(
        PinId::from_raw(1),
        ComponentId::from_raw(1),
        "1",
        "A",
        location_a.clone(),
    );
    let pin_b = Pin::new(
        PinId::from_raw(2),
        ComponentId::from_raw(2),
        "1",
        "B",
        location_b.clone(),
    );
    let endpoint_a = Endpoint::pin(EndpointId::from_raw(1), pin_a.id(), location_a);
    let endpoint_b = Endpoint::pin(EndpointId::from_raw(2), pin_b.id(), location_b);
    let net = Net::new(
        NetId::from_raw(1),
        Some("SIG".to_owned()),
        vec![endpoint_a.id(), endpoint_b.id()],
    );
    let component_a = Component::new(
        ComponentId::from_raw(1),
        "U1".to_owned(),
        "A".to_owned(),
        vec![pin_a.id()],
        pin_a.source_location().clone(),
    );
    let component_b = Component::new(
        ComponentId::from_raw(2),
        "U2".to_owned(),
        "B".to_owned(),
        vec![pin_b.id()],
        pin_b.source_location().clone(),
    );
    Design::from_parts(
        vec![document],
        vec![component_a, component_b],
        vec![pin_a, pin_b],
        vec![endpoint_a, endpoint_b],
        vec![net],
    )
}

#[test]
fn pin_expands_to_net_and_net_expands_to_endpoints() {
    let mut cone =
        ConeState::new(Arc::new(design()), Seed::Pin(PinId::from_raw(1))).expect("pin seed exists");
    assert_eq!(cone.view().nodes.len(), 1);

    let result = cone.expand(EndpointId::from_raw(1)).expect("expand pin");
    assert!(result.changed);
    assert!(
        cone.view()
            .nodes
            .contains(&ConeNode::Net(NetId::from_raw(1)))
    );

    cone.expand_net(NetId::from_raw(1)).expect("expand net");
    let view = cone.view();
    assert!(
        view.nodes
            .contains(&ConeNode::Endpoint(EndpointId::from_raw(2)))
    );
}

#[test]
fn undo_replays_shared_branch_without_duplicate_nodes() {
    let mut cone =
        ConeState::new(Arc::new(design()), Seed::Pin(PinId::from_raw(1))).expect("pin seed exists");
    cone.expand(EndpointId::from_raw(1)).expect("expand pin");
    cone.expand_net(NetId::from_raw(1)).expect("expand net");
    let expanded = cone.view();
    cone.undo().expect("undo net expansion");
    cone.expand_net(NetId::from_raw(1)).expect("re-expand net");
    assert_eq!(cone.view(), expanded);
}

#[test]
fn net_seed_exposes_net_frontier_and_expands() {
    let mut cone =
        ConeState::new(Arc::new(design()), Seed::Net(NetId::from_raw(1))).expect("net seed exists");
    assert!(cone.view().frontier.iter().any(|target| {
        matches!(target, altium_cone_engine::ConeTarget::Net(net) if *net == NetId::from_raw(1))
    }));
    cone.expand_net(NetId::from_raw(1))
        .expect("expand seeded net");
    assert!(
        cone.view()
            .nodes
            .contains(&ConeNode::Endpoint(EndpointId::from_raw(2)))
    );
}

#[test]
fn expansion_rejects_endpoint_outside_visible_cone() {
    let mut cone =
        ConeState::new(Arc::new(design()), Seed::Pin(PinId::from_raw(1))).expect("pin seed exists");
    assert!(matches!(
        cone.expand(EndpointId::from_raw(2)),
        Err(altium_cone_engine::ConeError::NotVisible)
    ));
}
