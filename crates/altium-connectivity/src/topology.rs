use std::collections::HashMap;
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
    pub ports: Vec<InputPort>,
    pub sheet_symbols: Vec<InputSheetSymbol>,
    pub buses: Vec<InputBus>,
    pub junctions: Vec<CoordPoint>,
    pub no_connects: Vec<CoordPoint>,
    pub unsupported: Vec<InputUnsupported>,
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
    pub hidden_net_name: String,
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
pub struct InputPort {
    pub id: String,
    pub name: String,
    pub location: CoordPoint,
}

#[derive(Clone, Debug)]
pub struct InputSheetSymbol {
    pub id: String,
    pub file_name: String,
    pub location: CoordPoint,
    pub entry_names: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct InputBus {
    pub id: String,
    pub vertices: Vec<CoordPoint>,
    pub members: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct InputUnsupported {
    pub kind: String,
    pub id: String,
    pub location: Option<CoordPoint>,
}

#[derive(Clone, Debug, Default)]
pub struct ProjectInput {
    pub documents: Vec<(DocumentId, PathBuf, altium_format::api::SchDocSheet)>,
}

#[derive(Clone, Debug, Default)]
struct WireGroup {
    segments: Vec<(CoordPoint, CoordPoint)>,
    points: Vec<CoordPoint>,
    endpoint_ids: Vec<EndpointId>,
    names: Vec<String>,
}

#[derive(Clone, Debug)]
struct UnionFind {
    parent: Vec<usize>,
}

impl UnionFind {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
        }
    }

    fn find(&mut self, value: usize) -> usize {
        if self.parent[value] != value {
            let root = self.find(self.parent[value]);
            self.parent[value] = root;
        }
        self.parent[value]
    }

    fn union(&mut self, first: usize, second: usize) {
        let first = self.find(first);
        let second = self.find(second);
        if first != second {
            self.parent[second] = first;
        }
    }

    fn add(&mut self) -> usize {
        let index = self.parent.len();
        self.parent.push(index);
        index
    }
}

pub fn build_design(input: BuildInput) -> Result<Design, BuildError> {
    let mut component_ids = std::collections::HashSet::new();
    let mut pin_ids = std::collections::HashSet::new();
    for component in &input.components {
        if !component_ids.insert(component.id) {
            return Err(BuildError {
                document: input.document,
                object: component.designator.clone(),
                reason: "duplicate component identifier".to_owned(),
            });
        }
        for pin in &component.pins {
            if !pin_ids.insert(pin.id) {
                return Err(BuildError {
                    document: input.document,
                    object: pin.number.clone(),
                    reason: "duplicate pin identifier".to_owned(),
                });
            }
        }
    }
    let mut documents = Vec::new();
    let mut components = Vec::new();
    let mut pins = Vec::new();
    let mut endpoints = Vec::new();
    let mut diagnostics = Vec::new();
    let mut relations = Vec::new();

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
            let endpoint_id = EndpointId::from_raw(stable_id(
                input.document,
                &format!("endpoint:{}", pin.id.raw()),
            ));
            pin_ids.push(pin.id);
            pins.push(normalized);
            endpoints.push(Endpoint::pin(endpoint_id, pin.id, source));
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

    let mut groups: Vec<WireGroup> = input
        .wires
        .iter()
        .map(|wire| {
            if wire.vertices.len() < 2 {
                return Err(BuildError {
                    document: input.document,
                    object: wire.id.clone(),
                    reason: "wire must contain at least two vertices".to_owned(),
                });
            }
            Ok(WireGroup {
                segments: wire.vertices.windows(2).map(|w| (w[0], w[1])).collect(),
                points: wire.vertices.clone(),
                ..WireGroup::default()
            })
        })
        .collect::<Result<_, _>>()?;

    let mut union = UnionFind::new(groups.len());
    for first in 0..groups.len() {
        for second in (first + 1)..groups.len() {
            let connects = groups[first]
                .segments
                .iter()
                .any(|&(a, b)| endpoint_on_segments(a, b, &groups[second].segments))
                || groups[second]
                    .segments
                    .iter()
                    .any(|&(a, b)| endpoint_on_segments(a, b, &groups[first].segments));
            if connects {
                union.union(first, second);
            }
        }
    }

    for junction in &input.junctions {
        let containing: Vec<_> = groups
            .iter()
            .enumerate()
            .filter(|(_, group)| point_on_group(*junction, group))
            .map(|(index, _)| index)
            .collect();
        for pair in containing.windows(2) {
            union.union(pair[0], pair[1]);
        }
    }

    let mut hidden_groups = HashMap::<String, usize>::new();
    for component in &input.components {
        for pin in &component.pins {
            if pin.hidden_net_name.is_empty() {
                continue;
            }
            let group = if let Some(group) = group_for_point(&mut union, &groups, pin.location) {
                group
            } else {
                groups.push(WireGroup {
                    points: vec![pin.location],
                    ..WireGroup::default()
                });
                union.add()
            };
            if let Some(previous) = hidden_groups.get(&pin.hidden_net_name).copied() {
                union.union(previous, group);
            } else {
                hidden_groups.insert(pin.hidden_net_name.clone(), group);
            }
            let root = union.find(group);
            groups[root].names.push(pin.hidden_net_name.clone());
        }
    }

    for (index, endpoint) in endpoints.iter().enumerate() {
        let pin = &pins[index];
        if input.no_connects.contains(&endpoint.location()) {
            continue;
        }
        if let Some(group) = group_for_point(&mut union, &groups, endpoint.location()) {
            groups[group].endpoint_ids.push(endpoint.id());
        } else {
            diagnostics.push(Diagnostic::warning(
                format!("pin '{}' is not connected to a wire", pin.number()),
                Some(pin.source_location().clone()),
            ));
        }
    }

    let mut named_groups = HashMap::<String, usize>::new();
    for label in &input.labels {
        let endpoint_id =
            EndpointId::from_raw(stable_id(input.document, &format!("label:{}", label.id)));
        let source = SourceLocation::new(input.document, label.id.clone(), label.location);
        endpoints.push(Endpoint::named(
            endpoint_id,
            EndpointKind::Label {
                name: label.name.clone(),
            },
            source.clone(),
        ));
        attach_named_endpoint(
            &mut union,
            &mut groups,
            &mut named_groups,
            endpoint_id,
            &label.name,
            label.location,
            &mut diagnostics,
            source,
            input.document,
        );
    }

    for power in &input.power_objects {
        let endpoint_id =
            EndpointId::from_raw(stable_id(input.document, &format!("power:{}", power.id)));
        let source = SourceLocation::new(input.document, power.id.clone(), power.location);
        endpoints.push(Endpoint::named(
            endpoint_id,
            EndpointKind::Power {
                name: power.name.clone(),
            },
            source.clone(),
        ));
        attach_named_endpoint(
            &mut union,
            &mut groups,
            &mut named_groups,
            endpoint_id,
            &power.name,
            power.location,
            &mut diagnostics,
            source,
            input.document,
        );
    }

    for port in &input.ports {
        let endpoint_id =
            EndpointId::from_raw(stable_id(input.document, &format!("port:{}", port.id)));
        let source = SourceLocation::new(input.document, port.id.clone(), port.location);
        endpoints.push(Endpoint::named(
            endpoint_id,
            EndpointKind::Port {
                name: port.name.clone(),
            },
            source.clone(),
        ));
        attach_named_endpoint(
            &mut union,
            &mut groups,
            &mut named_groups,
            endpoint_id,
            &port.name,
            port.location,
            &mut diagnostics,
            source,
            input.document,
        );
    }

    for symbol in &input.sheet_symbols {
        for entry_name in &symbol.entry_names {
            let endpoint_id = EndpointId::from_raw(stable_id(
                input.document,
                &format!("entry:{}:{}", symbol.id, entry_name),
            ));
            let source = SourceLocation::new(
                input.document,
                format!("{}:{entry_name}", symbol.id),
                symbol.location,
            );
            endpoints.push(Endpoint::named(
                endpoint_id,
                EndpointKind::SheetEntry {
                    name: entry_name.clone(),
                },
                source.clone(),
            ));
            attach_named_endpoint(
                &mut union,
                &mut groups,
                &mut named_groups,
                endpoint_id,
                entry_name,
                symbol.location,
                &mut diagnostics,
                source,
                input.document,
            );
        }
    }

    for unsupported in &input.unsupported {
        diagnostics.push(Diagnostic::warning(
            format!(
                "connectivity record '{}' is not yet supported",
                unsupported.kind
            ),
            unsupported
                .location
                .map(|point| SourceLocation::new(input.document, unsupported.id.clone(), point)),
        ));
    }

    for bus in &input.buses {
        let Some(point) = bus.vertices.first().copied() else {
            return Err(BuildError {
                document: input.document,
                object: bus.id.clone(),
                reason: "bus must contain at least one vertex".to_owned(),
            });
        };
        diagnostics.push(Diagnostic::warning(
            format!(
                "bus '{}' retained as a grouped relation; scalar members are deferred",
                bus.id
            ),
            Some(SourceLocation::new(input.document, bus.id.clone(), point)),
        ));
    }

    let mut aggregate = HashMap::<usize, WireGroup>::new();
    for (index, group) in groups.into_iter().enumerate() {
        let root = union.find(index);
        let destination = aggregate.entry(root).or_default();
        destination.endpoint_ids.extend(group.endpoint_ids);
        destination.names.extend(group.names);
    }

    let mut nets = Vec::new();
    for (group_index, (_, group)) in aggregate.into_iter().enumerate() {
        if group.endpoint_ids.is_empty() {
            continue;
        }
        let net_id =
            crate::NetId::from_raw(stable_id(input.document, &format!("net:{group_index}")));
        let name = group.names.first().cloned();
        nets.push(Net::new(net_id, name, group.endpoint_ids.clone()));
        for pair in group.endpoint_ids.windows(2) {
            relations.push(Relation {
                id: crate::RelationId::from_raw(stable_id(
                    input.document,
                    &format!("relation:{}:{}", pair[0].raw(), pair[1].raw()),
                )),
                kind: RelationKind::Wire,
                from: pair[0],
                to: pair[1],
            });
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

fn attach_named_endpoint(
    union: &mut UnionFind,
    groups: &mut [WireGroup],
    named_groups: &mut HashMap<String, usize>,
    endpoint: EndpointId,
    name: &str,
    point: CoordPoint,
    diagnostics: &mut Vec<Diagnostic>,
    source: SourceLocation,
    document: DocumentId,
) {
    let Some(group) = group_for_point(union, groups, point) else {
        diagnostics.push(Diagnostic::warning(
            format!("named endpoint '{name}' is not connected to a wire"),
            Some(source),
        ));
        return;
    };
    if let Some(previous) = named_groups.get(name).copied() {
        union.union(previous, group);
    } else {
        named_groups.insert(name.to_owned(), group);
    }
    let root = union.find(group);
    groups[root].endpoint_ids.push(endpoint);
    groups[root].names.push(name.to_owned());
    let _ = document;
}

fn group_for_point(
    union: &mut UnionFind,
    groups: &[WireGroup],
    point: CoordPoint,
) -> Option<usize> {
    groups
        .iter()
        .enumerate()
        .find(|(_, group)| point_on_group(point, group))
        .map(|(index, _)| union.find(index))
}

fn point_on_group(point: CoordPoint, group: &WireGroup) -> bool {
    group.points.contains(&point)
        || group
            .segments
            .iter()
            .any(|&(first, second)| point_on_segment(point, first, second))
}

fn endpoint_on_segments(
    first: CoordPoint,
    second: CoordPoint,
    segments: &[(CoordPoint, CoordPoint)],
) -> bool {
    segments
        .iter()
        .any(|&(a, b)| point_on_segment(first, a, b) || point_on_segment(second, a, b))
}

fn point_on_segment(point: CoordPoint, first: CoordPoint, second: CoordPoint) -> bool {
    let px = i64::from(point.x.raw());
    let py = i64::from(point.y.raw());
    let ax = i64::from(first.x.raw());
    let ay = i64::from(first.y.raw());
    let bx = i64::from(second.x.raw());
    let by = i64::from(second.y.raw());
    let cross = (px - ax) * (by - ay) - (py - ay) * (bx - ax);
    if cross != 0 {
        return false;
    }
    ax.min(bx) <= px && px <= ax.max(bx) && ay.min(by) <= py && py <= ay.max(by)
}

/// FNV-1a offset basis, shared by every stable-ID derivation in this workspace
/// so document/endpoint/net identifiers and path-derived document IDs cannot
/// drift from independently copy-pasted constants.
pub const FNV_OFFSET_BASIS: u64 = 2_166_136_261;

/// One step of the FNV-1a hash, exposed so callers that need a stable ID from
/// bytes not already covered by [`stable_id`] (for example a document path)
/// use the same algorithm instead of reimplementing it.
pub fn fnv1a_hash(seed: u64, bytes: &[u8]) -> u64 {
    let mut hash = seed;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(16_777_619);
    }
    hash
}

pub fn stable_id(document: DocumentId, object: &str) -> u64 {
    fnv1a_hash(FNV_OFFSET_BASIS ^ document.raw(), object.as_bytes()).max(1)
}
