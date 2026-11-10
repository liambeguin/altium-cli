use altium_connectivity::{Diagnostic, EndpointId, NetId};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConeNode {
    Endpoint(EndpointId),
    Net(NetId),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConeEdge {
    pub from: ConeNode,
    pub to: ConeNode,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConeView {
    pub nodes: Vec<ConeNode>,
    pub edges: Vec<ConeEdge>,
    pub frontier: Vec<EndpointId>,
    pub diagnostics: Vec<Diagnostic>,
}
