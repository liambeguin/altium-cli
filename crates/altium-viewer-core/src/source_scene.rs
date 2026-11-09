use altium_connectivity::{ComponentId, DocumentId, PinId};
use altium_format::api::{ComponentChild, SchDocSheet, SheetObject};
use altium_format_types::CoordPoint;

#[derive(Clone, Debug)]
pub struct SourceScene {
    pub document: DocumentId,
    pub objects: Vec<SourceObject>,
}

#[derive(Clone, Debug)]
pub enum SourceObject {
    Component {
        id: ComponentId,
        designator: String,
        location: CoordPoint,
    },
    Pin {
        id: PinId,
        designator: String,
        name: String,
        location: CoordPoint,
    },
    Wire {
        id: String,
        vertices: Vec<CoordPoint>,
    },
    NetLabel {
        id: String,
        name: String,
        location: CoordPoint,
    },
    PowerObject {
        id: String,
        name: String,
        location: CoordPoint,
    },
    Port {
        id: String,
        name: String,
        location: CoordPoint,
    },
    SheetSymbol {
        id: String,
        name: String,
        file_name: String,
        location: CoordPoint,
    },
    Junction {
        id: String,
        location: CoordPoint,
    },
    NoConnect {
        id: String,
        location: CoordPoint,
    },
}

impl SourceScene {
    pub fn from_sheet(document: DocumentId, sheet: &SchDocSheet) -> Self {
        let mut objects = Vec::new();
        for object in &sheet.objects {
            match object {
                SheetObject::Component(component) => {
                    let component_id =
                        ComponentId::from_raw(stable_id(document, &component.unique_id));
                    objects.push(SourceObject::Component {
                        id: component_id,
                        designator: component.designator.clone(),
                        location: component.location,
                    });
                    for child in &component.children {
                        if let ComponentChild::Pin(pin) = child {
                            objects.push(SourceObject::Pin {
                                id: PinId::from_raw(stable_id(document, &pin.unique_id)),
                                designator: pin.designator.clone(),
                                name: pin.name.clone(),
                                location: pin.location,
                            });
                        }
                    }
                }
                SheetObject::Wire(wire) => objects.push(SourceObject::Wire {
                    id: wire.unique_id.clone(),
                    vertices: wire.vertices.clone(),
                }),
                SheetObject::NetLabel(label) => objects.push(SourceObject::NetLabel {
                    id: label.unique_id.clone(),
                    name: label.text.clone(),
                    location: label.location,
                }),
                SheetObject::PowerObject(power) => objects.push(SourceObject::PowerObject {
                    id: power.unique_id.clone(),
                    name: power.text.clone(),
                    location: power.location,
                }),
                SheetObject::Port(port) => objects.push(SourceObject::Port {
                    id: port.unique_id.clone(),
                    name: port.name.clone(),
                    location: port.location,
                }),
                SheetObject::SheetSymbol(symbol) => objects.push(SourceObject::SheetSymbol {
                    id: symbol.unique_id.clone(),
                    name: symbol.sheet_name.clone(),
                    file_name: symbol.file_name.clone(),
                    location: symbol.location,
                }),
                SheetObject::Junction(junction) => objects.push(SourceObject::Junction {
                    id: junction.unique_id.clone(),
                    location: junction.location,
                }),
                SheetObject::NoConnect(no_connect) => objects.push(SourceObject::NoConnect {
                    id: no_connect.unique_id.clone(),
                    location: no_connect.location,
                }),
                _ => {}
            }
        }
        Self { document, objects }
    }
}

fn stable_id(document: DocumentId, object: &str) -> u64 {
    let mut hash = 2_166_136_261u64 ^ document.raw();
    for byte in object.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(16_777_619);
    }
    if hash == 0 { 1 } else { hash }
}
