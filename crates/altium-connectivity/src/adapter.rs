use std::path::{Path, PathBuf};

use altium_format::api::{ComponentChild, SchDocSheet, SheetObject};

use crate::ids::{ComponentId, DocumentId, PinId};
use crate::model::Design;
use crate::topology::{
    BuildError, BuildInput, InputBus, InputComponent, InputLabel, InputPin, InputPower, InputWire,
    ProjectInput, build_design,
};

pub fn design_from_sheet(
    document: DocumentId,
    path: &Path,
    sheet: &SchDocSheet,
) -> Result<Design, BuildError> {
    let mut input = BuildInput {
        document,
        name: path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("unnamed.SchDoc")
            .to_owned(),
        path: Some(path.to_path_buf()),
        ..BuildInput::default()
    };

    for object in &sheet.objects {
        match object {
            SheetObject::Component(component) => {
                let component_id = ComponentId::from_raw(stable_id(document, &component.unique_id));
                let pins = component
                    .children
                    .iter()
                    .filter_map(|child| match child {
                        ComponentChild::Pin(pin) => Some(InputPin {
                            id: PinId::from_raw(stable_id(document, &pin.unique_id)),
                            number: pin.designator.clone(),
                            name: pin.name.clone(),
                            location: pin.location,
                        }),
                        _ => None,
                    })
                    .collect();
                input.components.push(InputComponent {
                    id: component_id,
                    designator: component.designator.clone(),
                    lib_reference: component.lib_reference.clone(),
                    location: component.location,
                    pins,
                });
            }
            SheetObject::Wire(wire) => input.wires.push(InputWire {
                id: wire.unique_id.clone(),
                vertices: wire.vertices.clone(),
            }),
            SheetObject::NetLabel(label) => input.labels.push(InputLabel {
                id: label.unique_id.clone(),
                name: label.text.clone(),
                location: label.location,
            }),
            SheetObject::PowerObject(power) => input.power_objects.push(InputPower {
                id: power.unique_id.clone(),
                name: power.text.clone(),
                location: power.location,
            }),
            SheetObject::Bus(bus) => input.buses.push(InputBus {
                id: bus.unique_id.clone(),
                vertices: bus.vertices.clone(),
                members: Vec::new(),
            }),
            SheetObject::NoConnect(no_connect) => input.no_connects.push(no_connect.location),
            _ => {}
        }
    }

    build_design(input)
}

pub fn build_project(input: ProjectInput) -> Result<Design, BuildError> {
    let mut design = Design::new();
    for (document, path, sheet) in input.documents {
        let sheet_design = design_from_sheet(document, &path, &sheet)?;
        design.merge(sheet_design);
    }
    Ok(design)
}

pub(crate) fn stable_id(document: DocumentId, object: &str) -> u64 {
    let mut hash = 2_166_136_261u64 ^ document.raw();
    for byte in object.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(16_777_619);
    }
    if hash == 0 { 1 } else { hash }
}

#[allow(dead_code)]
fn _path_is_owned(path: &PathBuf) -> bool {
    path.is_absolute() || path.parent().is_some()
}
