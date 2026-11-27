use std::path::Path;

use altium_format::api::{ComponentChild, SchDocSheet, SheetObject};

use crate::diagnostics::Diagnostic;
use crate::ids::{ComponentId, DocumentId, EndpointId, PinId};
use crate::model::{Design, EndpointKind, Relation, RelationKind};
use crate::topology::{
    BuildError, BuildInput, InputBus, InputComponent, InputLabel, InputPin, InputPort, InputPower,
    InputSheetSymbol, InputUnsupported, InputWire, ProjectInput, build_design, stable_id,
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
                        ComponentChild::Pin(pin)
                            if pin.owner_part_id == 0
                                || pin.owner_part_id == component.current_part_id =>
                        {
                            Some(InputPin {
                                id: PinId::from_raw(stable_id(document, &pin.unique_id)),
                                number: pin.designator.clone(),
                                name: pin.name.clone(),
                                hidden_net_name: pin.hidden_net_name.clone(),
                                location: pin.location,
                            })
                        }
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
            SheetObject::Port(port) => input.ports.push(InputPort {
                id: port.unique_id.clone(),
                name: port.name.clone(),
                location: port.location,
            }),
            SheetObject::SheetSymbol(symbol) => input.sheet_symbols.push(InputSheetSymbol {
                id: symbol.unique_id.clone(),
                file_name: symbol.file_name.clone(),
                location: symbol.location,
                entry_names: symbol
                    .entries()
                    .iter()
                    .map(|entry| entry.name.clone())
                    .collect(),
            }),
            SheetObject::Bus(bus) => input.buses.push(InputBus {
                id: bus.unique_id.clone(),
                vertices: bus.vertices.clone(),
                members: Vec::new(),
            }),
            SheetObject::Junction(junction) => input.junctions.push(junction.location),
            SheetObject::NoConnect(no_connect) => input.no_connects.push(no_connect.location),
            SheetObject::BusEntry(entry) => input.unsupported.push(InputUnsupported {
                kind: "BusEntry".to_owned(),
                id: entry.unique_id.clone(),
                location: Some(entry.location),
            }),
            SheetObject::ParameterSet(set) => input.unsupported.push(InputUnsupported {
                kind: "ParameterSet".to_owned(),
                id: set.unique_id.clone(),
                location: Some(set.location),
            }),
            SheetObject::Note(note) => input.unsupported.push(InputUnsupported {
                kind: "Note".to_owned(),
                id: note.unique_id.clone(),
                location: Some(note.location),
            }),
            SheetObject::Probe(probe) => input.unsupported.push(InputUnsupported {
                kind: "Probe".to_owned(),
                id: probe.unique_id.clone(),
                location: Some(probe.location),
            }),
            SheetObject::CompileMask(mask) => input.unsupported.push(InputUnsupported {
                kind: "CompileMask".to_owned(),
                id: mask.unique_id.clone(),
                location: Some(mask.location),
            }),
            SheetObject::Blanket(blanket) => input.unsupported.push(InputUnsupported {
                kind: "Blanket".to_owned(),
                id: blanket.unique_id.clone(),
                location: Some(blanket.location),
            }),
            SheetObject::Graphic(graphic) => input.unsupported.push(InputUnsupported {
                kind: "Graphic".to_owned(),
                id: graphic.unique_id().unwrap_or("<graphic>").to_owned(),
                location: None,
            }),
            SheetObject::Parameter(parameter) => input.unsupported.push(InputUnsupported {
                kind: "Parameter".to_owned(),
                id: parameter.unique_id.clone(),
                location: Some(parameter.location),
            }),
            SheetObject::HarnessConnector(connector) => input.unsupported.push(InputUnsupported {
                kind: "HarnessConnector".to_owned(),
                id: connector.unique_id.clone(),
                location: Some(connector.location),
            }),
            SheetObject::SignalHarness(harness) => input.unsupported.push(InputUnsupported {
                kind: "SignalHarness".to_owned(),
                id: harness.unique_id.clone(),
                location: harness.vertices.first().copied(),
            }),
        }
    }

    build_design(input)
}

pub fn build_project(input: ProjectInput) -> Result<Design, BuildError> {
    let documents = input.documents;
    let mut design = Design::new();
    for (document, path, sheet) in &documents {
        let sheet_design = design_from_sheet(*document, path, sheet)?;
        design.try_merge(sheet_design)?;
    }

    let mut power_endpoints: std::collections::HashMap<String, Vec<EndpointId>> =
        std::collections::HashMap::new();
    for endpoint in design.endpoints() {
        if let EndpointKind::Power { name } = endpoint.kind() {
            power_endpoints
                .entry(name.clone())
                .or_default()
                .push(endpoint.id());
        }
    }
    for (name, endpoints) in power_endpoints {
        for pair in endpoints.windows(2) {
            design.add_relation(Relation {
                id: crate::RelationId::from_raw(stable_id(
                    DocumentId::from_raw(0),
                    &format!("global-power:{name}:{}:{}", pair[0].raw(), pair[1].raw()),
                )),
                kind: RelationKind::Power,
                from: pair[0],
                to: pair[1],
            });
        }
    }

    for (parent_document, _parent_path, sheet) in &documents {
        for object in &sheet.objects {
            let SheetObject::SheetSymbol(symbol) = object else {
                continue;
            };
            let child_path = symbol.file_name.replace('\\', "/");
            let Some((child_document, _, _)) = documents.iter().find(|(_, path, _)| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.eq_ignore_ascii_case(&child_path))
                    || path.to_string_lossy().ends_with(&child_path)
            }) else {
                design.add_diagnostic(Diagnostic::warning(
                    format!(
                        "hierarchical sheet '{}' has no referenced document",
                        symbol.file_name
                    ),
                    None,
                ));
                continue;
            };
            for entry in symbol.entries() {
                let parent_endpoint = EndpointId::from_raw(stable_id(
                    *parent_document,
                    &format!("entry:{}:{}", symbol.unique_id, entry.name),
                ));
                let candidates: Vec<_> = design
                    .endpoints()
                    .filter(|endpoint| {
                        endpoint.source_location().document() == *child_document
                            && matches!(
                                endpoint.kind(),
                                EndpointKind::Port { name } if name == &entry.name
                            )
                    })
                    .map(|endpoint| endpoint.id())
                    .collect();
                if candidates.len() != 1 {
                    design.add_diagnostic(Diagnostic::warning(
                        format!(
                            "hierarchical sheet entry '{}' resolves to {} child ports",
                            entry.name,
                            candidates.len()
                        ),
                        None,
                    ));
                    continue;
                }
                if design.endpoint(parent_endpoint).is_none() {
                    design.add_diagnostic(Diagnostic::warning(
                        format!(
                            "hierarchical sheet entry '{}' is not represented",
                            entry.name
                        ),
                        None,
                    ));
                    continue;
                }
                design.add_relation(Relation {
                    id: crate::RelationId::from_raw(stable_id(
                        *parent_document,
                        &format!("hierarchy:{}:{}", symbol.unique_id, entry.name),
                    )),
                    kind: RelationKind::Hierarchy,
                    from: parent_endpoint,
                    to: candidates[0],
                });
            }
        }
    }
    Ok(design)
}
