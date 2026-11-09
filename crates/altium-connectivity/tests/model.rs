use altium_connectivity::{
    Component, ComponentId, CoordPoint, Design, Document, DocumentId, Endpoint, EndpointId,
    Net, NetId, Pin, PinId, SourceLocation,
};
use altium_format_types::Coord;

fn point(x: i32, y: i32) -> CoordPoint {
    CoordPoint::new(
        Coord::from_mils(x).expect("test coordinate must fit"),
        Coord::from_mils(y).expect("test coordinate must fit"),
    )
}

#[test]
fn model_lookups_preserve_typed_ids_and_source_locations() {
    let location = SourceLocation::new(DocumentId::from_raw(7), "U1.1", point(10, 20));
    let pin = Pin::new(
        PinId::from_raw(11),
        ComponentId::from_raw(12),
        "1",
        "VIN",
        location.clone(),
    );
    let endpoint = Endpoint::pin(
        EndpointId::from_raw(13),
        PinId::from_raw(11),
        location.clone(),
    );
    let net = Net::new(NetId::from_raw(14), Some("VIN".to_owned()), vec![endpoint.id()]);
    let component = Component::new(
        ComponentId::from_raw(12),
        "U1".to_owned(),
        "LM317".to_owned(),
        vec![pin.id()],
        location.clone(),
    );
    let document = Document::new(
        DocumentId::from_raw(7),
        "power.SchDoc".to_owned(),
        vec![component.id()],
    );
    let document_id = document.id();
    let net_id = net.id();
    let endpoint_id = endpoint.id();
    let pin_id = pin.id();
    let design = Design::from_parts(
        vec![document],
        vec![component],
        vec![pin],
        vec![endpoint],
        vec![net],
    );

    assert_eq!(design.document(document_id).expect("document").name(), "power.SchDoc");
    assert_eq!(design.net(net_id).expect("net").endpoints(), &[endpoint_id]);
    assert_eq!(design.endpoint(endpoint_id).expect("endpoint").location(), point(10, 20));
    assert_eq!(design.pin(pin_id).expect("pin").source_location(), &location);
    assert!(design.document(DocumentId::from_raw(999)).is_none());
    assert!(design.net(NetId::from_raw(999)).is_none());
    assert!(design.endpoint(EndpointId::from_raw(999)).is_none());
}

#[test]
fn ids_are_typed_even_when_raw_values_match() {
    let document = DocumentId::from_raw(1);
    let net = NetId::from_raw(1);
    let endpoint = EndpointId::from_raw(1);

    assert_eq!(document.raw(), net.raw());
    assert_eq!(net.raw(), endpoint.raw());
}
