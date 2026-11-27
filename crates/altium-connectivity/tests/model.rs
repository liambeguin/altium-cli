use altium_connectivity::{
    BuildInput, Component, ComponentId, CoordPoint, Design, Document, DocumentId, Endpoint,
    EndpointId, InputBus, InputComponent, InputLabel, InputPin, InputWire, Net, NetId, Pin, PinId,
    SourceLocation, build_design,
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
    let net = Net::new(
        NetId::from_raw(14),
        Some("VIN".to_owned()),
        vec![endpoint.id()],
    );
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

    assert_eq!(
        design.document(document_id).expect("document").name(),
        "power.SchDoc"
    );
    assert_eq!(design.net(net_id).expect("net").endpoints(), &[endpoint_id]);
    assert_eq!(
        design.endpoint(endpoint_id).expect("endpoint").location(),
        point(10, 20)
    );
    assert_eq!(
        design.pin(pin_id).expect("pin").source_location(),
        &location
    );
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

fn input_pin(id: u64, _component: u64, number: &str, x: i32, y: i32) -> InputPin {
    InputPin {
        id: PinId::from_raw(id),
        number: number.to_owned(),
        name: number.to_owned(),
        hidden_net_name: String::new(),
        location: point(x, y),
    }
}

fn input_component(id: u64, pins: Vec<InputPin>) -> InputComponent {
    InputComponent {
        id: ComponentId::from_raw(id),
        designator: format!("U{id}"),
        lib_reference: "TEST".to_owned(),
        location: point(0, 0),
        pins,
    }
}

#[test]
fn wire_endpoint_connects_pin_and_label_into_one_net() {
    let design = build_design(BuildInput {
        document: DocumentId::from_raw(1),
        name: "sheet".to_owned(),
        components: vec![input_component(1, vec![input_pin(1, 1, "1", 100, 0)])],
        wires: vec![InputWire {
            id: "W1".to_owned(),
            vertices: vec![point(0, 0), point(100, 0)],
        }],
        labels: vec![InputLabel {
            id: "L1".to_owned(),
            name: "VIN".to_owned(),
            location: point(0, 0),
        }],
        ..BuildInput::default()
    })
    .expect("valid topology");

    let nets: Vec<_> = design.nets().collect();
    assert_eq!(nets.len(), 1);
    assert_eq!(nets[0].name(), Some("VIN"));
    assert_eq!(nets[0].endpoints().len(), 2);
}

#[test]
fn repeated_label_merges_three_independent_wire_groups() {
    let design = build_design(BuildInput {
        document: DocumentId::from_raw(1),
        name: "sheet".to_owned(),
        wires: vec![
            InputWire {
                id: "W1".to_owned(),
                vertices: vec![point(0, 0), point(100, 0)],
            },
            InputWire {
                id: "W2".to_owned(),
                vertices: vec![point(200, 0), point(300, 0)],
            },
            InputWire {
                id: "W3".to_owned(),
                vertices: vec![point(400, 0), point(500, 0)],
            },
        ],
        labels: vec![
            InputLabel {
                id: "L1".to_owned(),
                name: "SHARED".to_owned(),
                location: point(0, 0),
            },
            InputLabel {
                id: "L2".to_owned(),
                name: "SHARED".to_owned(),
                location: point(200, 0),
            },
            InputLabel {
                id: "L3".to_owned(),
                name: "SHARED".to_owned(),
                location: point(400, 0),
            },
        ],
        ..BuildInput::default()
    })
    .expect("valid topology");

    let nets: Vec<_> = design.nets().collect();
    assert_eq!(nets.len(), 1);
    assert_eq!(nets[0].name(), Some("SHARED"));
    assert_eq!(nets[0].endpoints().len(), 3);
}

#[test]
fn label_on_wire_midpoint_is_connected() {
    let design = build_design(BuildInput {
        document: DocumentId::from_raw(1),
        name: "sheet".to_owned(),
        wires: vec![InputWire {
            id: "W1".to_owned(),
            vertices: vec![point(0, 0), point(100, 0)],
        }],
        labels: vec![InputLabel {
            id: "L1".to_owned(),
            name: "MID".to_owned(),
            location: point(50, 0),
        }],
        ..BuildInput::default()
    })
    .expect("valid topology");

    assert_eq!(
        design.nets().next().expect("midpoint net").name(),
        Some("MID")
    );
}

#[test]
fn document_scoped_ids_do_not_collide_between_sheets() {
    let make = |document| {
        build_design(BuildInput {
            document,
            name: format!("sheet-{document:?}"),
            components: vec![input_component(1, vec![input_pin(1, 1, "1", 100, 0)])],
            wires: vec![InputWire {
                id: "W1".to_owned(),
                vertices: vec![point(0, 0), point(100, 0)],
            }],
            ..BuildInput::default()
        })
        .expect("valid topology")
    };
    let first = make(DocumentId::from_raw(1));
    let second = make(DocumentId::from_raw(2));

    let first_endpoint = first.endpoints().next().expect("first endpoint").id();
    let second_endpoint = second.endpoints().next().expect("second endpoint").id();
    let first_net = first.nets().next().expect("first net").id();
    let second_net = second.nets().next().expect("second net").id();
    assert_ne!(first_endpoint, second_endpoint);
    assert_ne!(first_net, second_net);
}

#[test]
fn hidden_pin_net_name_creates_a_named_net_without_a_wire() {
    let mut pin = input_pin(1, 1, "1", 100, 0);
    pin.hidden_net_name = "VCC".to_owned();
    let design = build_design(BuildInput {
        document: DocumentId::from_raw(1),
        name: "sheet".to_owned(),
        components: vec![input_component(1, vec![pin])],
        ..BuildInput::default()
    })
    .expect("hidden net topology");
    assert_eq!(
        design.nets().next().expect("hidden net").name(),
        Some("VCC")
    );
}

#[test]
fn no_connect_pin_is_not_added_to_a_net() {
    let design = build_design(BuildInput {
        document: DocumentId::from_raw(1),
        name: "sheet".to_owned(),
        components: vec![input_component(1, vec![input_pin(1, 1, "1", 100, 0)])],
        wires: vec![InputWire {
            id: "W1".to_owned(),
            vertices: vec![point(0, 0), point(100, 0)],
        }],
        no_connects: vec![point(100, 0)],
        ..BuildInput::default()
    })
    .expect("valid topology");

    assert!(
        design
            .net_for_endpoint(EndpointId::from_raw(stable_endpoint_id()))
            .is_none()
    );

    let connected = build_design(BuildInput {
        document: DocumentId::from_raw(1),
        name: "sheet".to_owned(),
        components: vec![input_component(1, vec![input_pin(1, 1, "1", 100, 0)])],
        wires: vec![InputWire {
            id: "W1".to_owned(),
            vertices: vec![point(0, 0), point(100, 0)],
        }],
        ..BuildInput::default()
    })
    .expect("connected topology");
    assert!(
        connected
            .net_for_endpoint(EndpointId::from_raw(stable_endpoint_id()))
            .is_some()
    );
}

fn stable_endpoint_id() -> u64 {
    altium_connectivity::stable_id(DocumentId::from_raw(1), "endpoint:1")
}

#[test]
fn label_beyond_wire_extent_on_the_same_infinite_line_is_not_connected() {
    let design = build_design(BuildInput {
        document: DocumentId::from_raw(1),
        name: "sheet".to_owned(),
        wires: vec![InputWire {
            id: "W1".to_owned(),
            vertices: vec![point(0, 0), point(0, 10)],
        }],
        labels: vec![InputLabel {
            id: "L1".to_owned(),
            name: "FAR".to_owned(),
            location: point(0, 1000),
        }],
        ..BuildInput::default()
    })
    .expect("valid topology");

    assert_eq!(design.nets().count(), 0);
    assert!(
        design
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.message().contains("not connected to a wire"))
    );
}

#[test]
fn buses_are_retained_as_grouped_relations_without_scalar_members() {
    let design = build_design(BuildInput {
        document: DocumentId::from_raw(1),
        name: "sheet".to_owned(),
        buses: vec![InputBus {
            id: "B1".to_owned(),
            vertices: vec![point(0, 0), point(100, 0)],
            members: vec!["DATA[0..7]".to_owned()],
        }],
        ..BuildInput::default()
    })
    .expect("valid topology");

    assert_eq!(design.nets().count(), 0);
    assert!(
        design
            .diagnostics()
            .iter()
            .any(|diagnostic| { diagnostic.message().contains("bus") })
    );
}
