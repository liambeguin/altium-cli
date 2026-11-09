use std::path::PathBuf;

use altium_format_types::coord::CoordPoint;

use crate::diagnostics::Diagnostic;
use crate::ids::{ComponentId, DocumentId, EndpointId, PinId};
use crate::model::{
    Component, Design, Document, Endpoint, EndpointKind, Net, Pin, Relation, RelationKind,
    SourceLocation,
};

#[derive(Debug, thiserror::Error)]
#[error("topology error in document {document} object {object}: {reason}")]
pub struct BuildError {
    pub document: DocumentId,
    pub object: String,
    pub reason: String,
}

#[derive(Clone, Debug, Default)]
pub struct BuildInput {
    pub document: DocumentId,
    pub name: String,
    pub path: Option<PathBuf>,
    pub components: Vec<InputComponent>,
    pub wires: Vec<InputWire>,
    pub labels: Vec<InputLabel>,
    pub power_objects: Vec<InputPower>,
    pub buses: Vec<InputBus>,
    pub no_connects: Vec<CoordPoint>,
}

#[derive(Clone, Debug)]
pub struct InputComponent {
    pub id: ComponentId,
    pub designator: String,
    pub lib_reference: String,
    pub location: CoordPoint,
    pub pins: Vec<InputPin>,
}

#[derive(Clone, Debug)]
pub struct InputPin {
    pub id: PinId,
    pub number: String,
    pub name: String,
    pub location: CoordPoint,
}

#[derive(Clone, Debug)]
pub struct InputWire {
    pub id: String,
    pub vertices: Vec<CoordPoint>,
}

#[derive(Clone, Debug)]
pub struct InputLabel {
    pub id: String,
    pub name: String,
    pub location: CoordPoint,
}

#[derive(Clone, Debug)]
pub struct InputPower {
    pub id: String,
    pub name: String,
    pub location: CoordPoint,
}

#[derive(Clone, Debug)]
pub struct InputBus {
    pub id: String,
    pub vertices: Vec<CoordPoint>,
    pub members: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ProjectInput {
    pub documents: Vec<(DocumentId, PathBuf, altium_format::api::SchDocSheet)>,
}

#[derive(Clone, Debug)]
struct PointGroup {
    points: Vec<CoordPoint>,
    endpoint_ids: Vec<EndpointId>,
    label_names: Vec<String>,
}

impl PointGroup {
    fn contains(&self, point: CoordPoint) -> bool {
        self.points.contains(&point)
    }
}

pub fn build_design(input: BuildInput) -> Result<Design, BuildError> {
    let mut documents = Vec::new();
    let mut components = Vec::new();
    let mut pins = Vec::new();
    let mut endpoints = Vec::new();
    let mut groups = Vec::new();
    let mut diagnostics = Vec::new();
    let mut relations = Vec::new();
    let mut endpoint_counter = 1u64;

    for component in &input.components {
        let mut pin_ids = Vec::new();
        for pin in &component.pins {
            let source = SourceLocation::new(input.document, pin.id.to_string(), pin.location);
            let normalized = Pin::new(
                pin.id,
                component.id,
                pin.number.clone(),
                pin.name.clone(),
                source.clone(),
            );
            let endpoint_id = EndpointId::from_raw(endpoint_counter);
            endpoint_counter += 1;
            let endpoint = Endpoint::pin(endpoint_id, pin.id, source);
            pin_ids.push(pin.id);
            pins.push(normalized);
            endpoints.push(endpoint);
        }

        let source = SourceLocation::new(
            input.document,
            component.designator.clone(),
            component.location,
        );
        components.push(Component::new(
            component.id,
            component.designator.clone(),
            component.lib_reference.clone(),
            pin_ids,
            source,
        ));
    }

    for wire in &input.wires {
        if wire.vertices.len() < 2 {
            return Err(BuildError {
                document: input.document,
                object: wire.id.clone(),
                reason: "wire must contain at least two vertices".to_owned(),
            });
        }
        for window in wire.vertices.windows(2) {
            let first = group_for_point(&mut groups, window[0]);
            let second = group_for_point(&mut groups, window[1]);
            merge_groups(&mut groups, first, second);
        }
    }

    for (index, endpoint) in endpoints.iter().enumerate() {
        let Some(pin) = pins.get(index) else {
            continue;
        };
        if input.no_connects.contains(&endpoint.location()) {
            continue;
        }
        if let Some(group) = groups
            .iter_mut()
            .find(|group| group.contains(endpoint.location()))
        {
            group.endpoint_ids.push(endpoint.id());
        }
        let _ = pin;
    }

    let mut label_groups = Vec::<(String, usize)>::new();
    for label in &input.labels {
        let endpoint_id = EndpointId::from_raw(endpoint_counter);
        endpoint_counter += 1;
        let source = SourceLocation::new(input.document, label.id.clone(), label.location);
        let endpoint = Endpoint::named(
            endpoint_id,
            EndpointKind::Label {
                name: label.name.clone(),
            },
            source,
        );
        endpoints.push(endpoint);
        if let Some(group_index) = groups
            .iter()
            .position(|group| group.contains(label.location))
        {
            if let Some((_, previous_index)) =
                label_groups.iter().find(|(name, _)| name == &label.name)
            {
                merge_groups(&mut groups, group_index, *previous_index);
            } else {
                label_groups.push((label.name.clone(), group_index));
            }
            let group_index = canonical_group(&groups, group_index);
            groups[group_index].endpoint_ids.push(endpoint_id);
            groups[group_index].label_names.push(label.name.clone());
        }
    }

    for power in &input.power_objects {
        let endpoint_id = EndpointId::from_raw(endpoint_counter);
        endpoint_counter += 1;
        let source = SourceLocation::new(input.document, power.id.clone(), power.location);
        endpoints.push(Endpoint::named(
            endpoint_id,
            EndpointKind::Power {
                name: power.name.clone(),
            },
            source,
        ));
        if let Some(group_index) = groups
            .iter()
            .position(|group| group.contains(power.location))
        {
            groups[group_index].endpoint_ids.push(endpoint_id);
            groups[group_index].label_names.push(power.name.clone());
        }
    }

    for bus in &input.buses {
        diagnostics.push(Diagnostic::warning(
            format!(
                "bus '{}' retained as a grouped relation; scalar members are deferred",
                bus.id
            ),
            Some(SourceLocation::new(
                input.document,
                bus.id.clone(),
                bus.vertices[0],
            )),
        ));
    }

    let mut nets = Vec::new();
    let mut net_counter = 1u64;
    for group in groups {
        if group.endpoint_ids.is_empty() {
            continue;
        }
        let name = group.label_names.first().cloned();
        let net_id = crate::NetId::from_raw(net_counter);
        net_counter += 1;
        nets.push(Net::new(net_id, name, group.endpoint_ids.clone()));
        for pair in group.endpoint_ids.windows(2) {
            relations.push(Relation {
                id: crate::RelationId::from_raw(net_counter),
                kind: RelationKind::Wire,
                from: pair[0],
                to: pair[1],
            });
            net_counter += 1;
        }
    }

    let document = Document::new(
        input.document,
        input.name,
        components.iter().map(Component::id).collect(),
    );
    documents.push(match input.path {
        Some(path) => document.with_path(path),
        None => document,
    });

    Ok(Design::from_parts_with_metadata(
        documents,
        components,
        pins,
        endpoints,
        nets,
        relations,
        diagnostics,
    ))
}

fn group_for_point(groups: &mut Vec<PointGroup>, point: CoordPoint) -> usize {
    if let Some(index) = groups.iter().position(|group| group.contains(point)) {
        return index;
    }
    groups.push(PointGroup {
        points: vec![point],
        endpoint_ids: Vec::new(),
        label_names: Vec::new(),
    });
    groups.len() - 1
}

fn canonical_group(groups: &[PointGroup], mut index: usize) -> usize {
    while index >= groups.len() {
        index = groups.len() - 1;
    }
    index
}

fn merge_groups(groups: &mut Vec<PointGroup>, first: usize, second: usize) {
    if first == second {
        return;
    }
    let (keep, remove) = if first < second {
        (first, second)
    } else {
        (second, first)
    };
    let removed = groups.remove(remove);
    groups[keep].points.extend(removed.points);
    groups[keep].endpoint_ids.extend(removed.endpoint_ids);
    groups[keep].label_names.extend(removed.label_names);
}
