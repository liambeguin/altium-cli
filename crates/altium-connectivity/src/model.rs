use std::collections::HashMap;
use std::path::PathBuf;

use altium_format_types::coord::CoordPoint;

use crate::ids::{ComponentId, DocumentId, EndpointId, NetId, PinId, RelationId};

pub use altium_format_types::coord::CoordPoint as ModelPoint;

/// Location of an object in an input schematic document.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceLocation {
    pub document: DocumentId,
    pub object_id: String,
    pub point: CoordPoint,
}

impl SourceLocation {
    pub fn new(document: DocumentId, object_id: impl Into<String>, point: CoordPoint) -> Self {
        Self {
            document,
            object_id: object_id.into(),
            point,
        }
    }

    pub fn document(&self) -> DocumentId {
        self.document
    }

    pub fn point(&self) -> CoordPoint {
        self.point
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Document {
    id: DocumentId,
    name: String,
    path: Option<PathBuf>,
    component_ids: Vec<ComponentId>,
}

impl Document {
    pub fn new(id: DocumentId, name: String, component_ids: Vec<ComponentId>) -> Self {
        Self {
            id,
            name,
            path: None,
            component_ids,
        }
    }

    pub fn with_path(mut self, path: PathBuf) -> Self {
        self.path = Some(path);
        self
    }

    pub fn id(&self) -> DocumentId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn path(&self) -> Option<&PathBuf> {
        self.path.as_ref()
    }

    pub fn components(&self) -> &[ComponentId] {
        &self.component_ids
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Component {
    id: ComponentId,
    designator: String,
    lib_reference: String,
    pin_ids: Vec<PinId>,
    source_location: SourceLocation,
}

impl Component {
    pub fn new(
        id: ComponentId,
        designator: String,
        lib_reference: String,
        pin_ids: Vec<PinId>,
        source_location: SourceLocation,
    ) -> Self {
        Self {
            id,
            designator,
            lib_reference,
            pin_ids,
            source_location,
        }
    }

    pub fn id(&self) -> ComponentId {
        self.id
    }

    pub fn designator(&self) -> &str {
        &self.designator
    }

    pub fn lib_reference(&self) -> &str {
        &self.lib_reference
    }

    pub fn pins(&self) -> &[PinId] {
        &self.pin_ids
    }

    pub fn source_location(&self) -> &SourceLocation {
        &self.source_location
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pin {
    id: PinId,
    component: ComponentId,
    number: String,
    name: String,
    source_location: SourceLocation,
}

impl Pin {
    pub fn new(
        id: PinId,
        component: ComponentId,
        number: impl Into<String>,
        name: impl Into<String>,
        source_location: SourceLocation,
    ) -> Self {
        Self {
            id,
            component,
            number: number.into(),
            name: name.into(),
            source_location,
        }
    }

    pub fn id(&self) -> PinId {
        self.id
    }

    pub fn component(&self) -> ComponentId {
        self.component
    }

    pub fn number(&self) -> &str {
        &self.number
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn source_location(&self) -> &SourceLocation {
        &self.source_location
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EndpointKind {
    Pin(PinId),
    Port { name: String },
    SheetEntry { name: String },
    Label { name: String },
    Power { name: String },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Endpoint {
    id: EndpointId,
    kind: EndpointKind,
    source_location: SourceLocation,
}

impl Endpoint {
    pub fn pin(id: EndpointId, pin: PinId, source_location: SourceLocation) -> Self {
        Self {
            id,
            kind: EndpointKind::Pin(pin),
            source_location,
        }
    }

    pub fn named(id: EndpointId, kind: EndpointKind, source_location: SourceLocation) -> Self {
        Self {
            id,
            kind,
            source_location,
        }
    }

    pub fn id(&self) -> EndpointId {
        self.id
    }

    pub fn kind(&self) -> &EndpointKind {
        &self.kind
    }

    pub fn location(&self) -> CoordPoint {
        self.source_location.point()
    }

    pub fn source_location(&self) -> &SourceLocation {
        &self.source_location
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Net {
    id: NetId,
    name: Option<String>,
    endpoint_ids: Vec<EndpointId>,
}

impl Net {
    pub fn new(id: NetId, name: Option<String>, endpoint_ids: Vec<EndpointId>) -> Self {
        Self {
            id,
            name,
            endpoint_ids,
        }
    }

    pub fn id(&self) -> NetId {
        self.id
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn endpoints(&self) -> &[EndpointId] {
        &self.endpoint_ids
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RelationKind {
    Wire,
    Label,
    Power,
    Hierarchy,
    Bus,
    Component,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Relation {
    pub id: RelationId,
    pub kind: RelationKind,
    pub from: EndpointId,
    pub to: EndpointId,
}

#[derive(Clone, Debug, Default)]
pub struct Design {
    documents: HashMap<DocumentId, Document>,
    components: HashMap<ComponentId, Component>,
    pins: HashMap<PinId, Pin>,
    endpoints: HashMap<EndpointId, Endpoint>,
    nets: HashMap<NetId, Net>,
    relations: Vec<Relation>,
    diagnostics: Vec<crate::Diagnostic>,
}

impl Design {
    pub fn new() -> Self {
        Self::default()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn from_parts(
        documents: Vec<Document>,
        components: Vec<Component>,
        pins: Vec<Pin>,
        endpoints: Vec<Endpoint>,
        nets: Vec<Net>,
    ) -> Self {
        Self {
            documents: documents.into_iter().map(|v| (v.id(), v)).collect(),
            components: components.into_iter().map(|v| (v.id(), v)).collect(),
            pins: pins.into_iter().map(|v| (v.id(), v)).collect(),
            endpoints: endpoints.into_iter().map(|v| (v.id(), v)).collect(),
            nets: nets.into_iter().map(|v| (v.id(), v)).collect(),
            relations: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_parts_with_metadata(
        documents: Vec<Document>,
        components: Vec<Component>,
        pins: Vec<Pin>,
        endpoints: Vec<Endpoint>,
        nets: Vec<Net>,
        relations: Vec<Relation>,
        diagnostics: Vec<crate::Diagnostic>,
    ) -> Self {
        Self {
            documents: documents.into_iter().map(|v| (v.id(), v)).collect(),
            components: components.into_iter().map(|v| (v.id(), v)).collect(),
            pins: pins.into_iter().map(|v| (v.id(), v)).collect(),
            endpoints: endpoints.into_iter().map(|v| (v.id(), v)).collect(),
            nets: nets.into_iter().map(|v| (v.id(), v)).collect(),
            relations,
            diagnostics,
        }
    }

    pub fn document(&self, id: DocumentId) -> Option<&Document> {
        self.documents.get(&id)
    }

    pub fn component(&self, id: ComponentId) -> Option<&Component> {
        self.components.get(&id)
    }

    pub fn pin(&self, id: PinId) -> Option<&Pin> {
        self.pins.get(&id)
    }

    pub fn endpoint(&self, id: EndpointId) -> Option<&Endpoint> {
        self.endpoints.get(&id)
    }

    pub fn net(&self, id: NetId) -> Option<&Net> {
        self.nets.get(&id)
    }

    pub fn relations(&self) -> &[Relation] {
        &self.relations
    }

    pub fn documents(&self) -> impl Iterator<Item = &Document> {
        self.documents.values()
    }

    pub fn nets(&self) -> impl Iterator<Item = &Net> {
        self.nets.values()
    }

    pub fn endpoints(&self) -> impl Iterator<Item = &Endpoint> {
        self.endpoints.values()
    }

    pub fn pins(&self) -> impl Iterator<Item = &Pin> {
        self.pins.values()
    }

    pub fn net_for_endpoint(&self, endpoint: EndpointId) -> Option<&Net> {
        self.nets
            .values()
            .find(|net| net.endpoints().contains(&endpoint))
    }

    pub fn diagnostics(&self) -> &[crate::Diagnostic] {
        &self.diagnostics
    }

    pub(crate) fn add_relation(&mut self, relation: Relation) {
        self.relations.push(relation);
    }

    pub(crate) fn add_diagnostic(&mut self, diagnostic: crate::Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    pub(crate) fn try_merge(&mut self, other: Self) -> Result<(), crate::BuildError> {
        let document = other.documents.keys().next().copied().unwrap_or_default();
        if other
            .documents
            .keys()
            .any(|id| self.documents.contains_key(id))
            || other
                .components
                .keys()
                .any(|id| self.components.contains_key(id))
            || other.pins.keys().any(|id| self.pins.contains_key(id))
            || other
                .endpoints
                .keys()
                .any(|id| self.endpoints.contains_key(id))
            || other.nets.keys().any(|id| self.nets.contains_key(id))
        {
            return Err(crate::BuildError {
                document,
                object: "design merge".to_owned(),
                reason: "normalized identifier collides with an existing document".to_owned(),
            });
        }
        self.documents.extend(other.documents);
        self.components.extend(other.components);
        self.pins.extend(other.pins);
        self.endpoints.extend(other.endpoints);
        self.nets.extend(other.nets);
        self.relations.extend(other.relations);
        self.diagnostics.extend(other.diagnostics);
        Ok(())
    }
}
