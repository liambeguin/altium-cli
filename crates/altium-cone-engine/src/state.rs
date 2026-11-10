use std::sync::Arc;

use altium_connectivity::{Design, EndpointId, EndpointKind, NetId, PinId};

use crate::view::{ConeEdge, ConeNode, ConeView};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Seed {
    Pin(PinId),
    Net(NetId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Expansion {
    Endpoint(EndpointId),
    Net(NetId),
}

#[derive(Debug, thiserror::Error)]
pub enum ConeError {
    #[error("seed pin {0} does not exist in the design")]
    MissingPin(PinId),
    #[error("seed net {0} does not exist in the design")]
    MissingNet(NetId),
    #[error("endpoint {0} does not exist in the design")]
    MissingEndpoint(EndpointId),
    #[error("net {0} does not exist in the design")]
    MissingExpansionNet(NetId),
    #[error("cone expansion history is empty")]
    EmptyHistory,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpansionResult {
    pub changed: bool,
    pub view: ConeView,
}

pub struct ConeState {
    design: Arc<Design>,
    seed: Seed,
    history: Vec<Expansion>,
}

impl ConeState {
    pub fn new(design: Arc<Design>, seed: Seed) -> Result<Self, ConeError> {
        match seed {
            Seed::Pin(pin) if design.pin(pin).is_none() => return Err(ConeError::MissingPin(pin)),
            Seed::Net(net) if design.net(net).is_none() => return Err(ConeError::MissingNet(net)),
            _ => {}
        }
        Ok(Self {
            design,
            seed,
            history: Vec::new(),
        })
    }

    pub fn expand(&mut self, endpoint: EndpointId) -> Result<ExpansionResult, ConeError> {
        let endpoint_data = self
            .design
            .endpoint(endpoint)
            .ok_or(ConeError::MissingEndpoint(endpoint))?;
        let already_expanded = self.history.contains(&Expansion::Endpoint(endpoint));
        if !already_expanded {
            self.history.push(Expansion::Endpoint(endpoint));
        }
        let _ = endpoint_data;
        Ok(ExpansionResult {
            changed: !already_expanded,
            view: self.view(),
        })
    }

    pub fn expand_net(&mut self, net: NetId) -> Result<ExpansionResult, ConeError> {
        if self.design.net(net).is_none() {
            return Err(ConeError::MissingExpansionNet(net));
        }
        let already_expanded = self.history.contains(&Expansion::Net(net));
        if !already_expanded {
            self.history.push(Expansion::Net(net));
        }
        Ok(ExpansionResult {
            changed: !already_expanded,
            view: self.view(),
        })
    }

    pub fn undo(&mut self) -> Result<(), ConeError> {
        self.history.pop().ok_or(ConeError::EmptyHistory)?;
        Ok(())
    }

    pub fn view(&self) -> ConeView {
        let mut view = ConeView {
            diagnostics: self.design.diagnostics().to_vec(),
            ..ConeView::default()
        };
        match self.seed {
            Seed::Pin(pin) => {
                if let Some(endpoint) = self.endpoint_for_pin(pin) {
                    push_node(&mut view.nodes, ConeNode::Endpoint(endpoint));
                }
            }
            Seed::Net(net) => push_node(&mut view.nodes, ConeNode::Net(net)),
        }

        for expansion in &self.history {
            match *expansion {
                Expansion::Endpoint(endpoint) => {
                    let Some(net) = self.design.net_for_endpoint(endpoint) else {
                        continue;
                    };
                    let net_node = ConeNode::Net(net.id());
                    push_node(&mut view.nodes, net_node.clone());
                    view.edges.push(ConeEdge {
                        from: ConeNode::Endpoint(endpoint),
                        to: net_node,
                    });
                }
                Expansion::Net(net) => {
                    let Some(net_data) = self.design.net(net) else {
                        continue;
                    };
                    let net_node = ConeNode::Net(net);
                    for &endpoint in net_data.endpoints() {
                        let endpoint_node = ConeNode::Endpoint(endpoint);
                        push_node(&mut view.nodes, endpoint_node.clone());
                        view.edges.push(ConeEdge {
                            from: net_node.clone(),
                            to: endpoint_node,
                        });
                    }
                }
            }
        }

        view.edges.sort_by_key(edge_key);
        view.edges.dedup();
        view.frontier = self.frontier(&view);
        view
    }

    fn endpoint_for_pin(&self, pin: PinId) -> Option<EndpointId> {
        self.design
            .endpoints()
            .find_map(|endpoint| match endpoint.kind() {
                EndpointKind::Pin(candidate) if *candidate == pin => Some(endpoint.id()),
                _ => None,
            })
    }

    fn frontier(&self, view: &ConeView) -> Vec<EndpointId> {
        view.nodes
            .iter()
            .filter_map(|node| match node {
                ConeNode::Endpoint(endpoint) => Some(*endpoint),
                ConeNode::Net(_) => None,
            })
            .filter(|endpoint| !self.history.contains(&Expansion::Endpoint(*endpoint)))
            .collect()
    }
}

fn push_node(nodes: &mut Vec<ConeNode>, node: ConeNode) {
    if !nodes.contains(&node) {
        nodes.push(node);
    }
}

fn edge_key(edge: &ConeEdge) -> (u8, u64, u8, u64) {
    let key = |node: &ConeNode| match node {
        ConeNode::Endpoint(id) => (0, id.raw()),
        ConeNode::Net(id) => (1, id.raw()),
    };
    let (from_kind, from_id) = key(&edge.from);
    let (to_kind, to_id) = key(&edge.to);
    (from_kind, from_id, to_kind, to_id)
}
