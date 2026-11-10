use altium_connectivity::{Endpoint, EndpointKind, RelationKind};

pub(crate) fn relation_kind(endpoint: Option<&Endpoint>) -> RelationKind {
    match endpoint.map(Endpoint::kind) {
        Some(EndpointKind::Label { .. }) => RelationKind::Label,
        Some(EndpointKind::Power { .. }) => RelationKind::Power,
        Some(EndpointKind::Port { .. }) | Some(EndpointKind::SheetEntry { .. }) => {
            RelationKind::Hierarchy
        }
        _ => RelationKind::Wire,
    }
}
