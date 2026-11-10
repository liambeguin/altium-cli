use altium_connectivity::{Diagnostic, EndpointId, NetId, RelationKind, SourceLocation};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConeNode {
    Endpoint(EndpointId),
    Net(NetId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConeTarget {
    Endpoint(EndpointId),
    Net(NetId),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConeEdge {
    pub from: ConeNode,
    pub to: ConeNode,
    pub relation: RelationKind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConeLocation {
    pub node: ConeNode,
    pub source: SourceLocation,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConeView {
    pub nodes: Vec<ConeNode>,
    pub edges: Vec<ConeEdge>,
    pub locations: Vec<ConeLocation>,
    pub frontier: Vec<ConeTarget>,
    pub diagnostics: Vec<Diagnostic>,
}
