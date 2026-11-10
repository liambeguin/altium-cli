use std::sync::Arc;

use altium_cone_engine::{ConeNode, Seed};
use altium_connectivity::{
    Component, ComponentId, Design, Document, DocumentId, Endpoint, EndpointId, Net, NetId, Pin,
    PinId, SourceLocation,
};
use altium_format_types::{Coord, CoordPoint};
use altium_viewer_core::{
    AppError, AppState, Command, ContextAction, LoadedProject, SourceObjectId,
};

fn point() -> CoordPoint {
    CoordPoint::new(
        Coord::from_mils(0).expect("coordinate fits"),
        Coord::from_mils(0).expect("coordinate fits"),
    )
}

fn project() -> Arc<LoadedProject> {
    let location = SourceLocation::new(DocumentId::from_raw(1), "U1.1", point());
    let pin = Pin::new(
        PinId::from_raw(1),
        ComponentId::from_raw(1),
        "1",
        "SIG",
        location.clone(),
    );
    let endpoint = Endpoint::pin(EndpointId::from_raw(1), pin.id(), location.clone());
    let component = Component::new(
        ComponentId::from_raw(1),
        "U1".to_owned(),
        "TEST".to_owned(),
        vec![pin.id()],
        location,
    );
    let document = Document::new(
        DocumentId::from_raw(1),
        "sheet.SchDoc".to_owned(),
        vec![component.id()],
    );
    let net = Net::new(
        NetId::from_raw(1),
        Some("SIG".to_owned()),
        vec![endpoint.id()],
    );
    Arc::new(LoadedProject {
        project_path: "project.PrjPcb".into(),
        design: Arc::new(Design::from_parts(
            vec![document],
            vec![component],
            vec![pin],
            vec![endpoint],
            vec![net],
        )),
        diagnostics: Vec::new(),
        documents: Vec::new(),
    })
}

#[test]
fn context_actions_offer_new_cone_for_pin() {
    let state = AppState::new(project());
    let actions = state.context_actions(SourceObjectId::Pin(PinId::from_raw(1)));
    assert!(actions.contains(&ContextAction::AddToNewCone(Seed::Pin(PinId::from_raw(1)))));
}

#[test]
fn cones_are_independent_and_focus_source_preserves_location() -> Result<(), AppError> {
    let source = SourceLocation::new(DocumentId::from_raw(1), "U1.1", point());
    let mut state = AppState::new(project());
    state.dispatch(Command::AddNewCone(Seed::Pin(PinId::from_raw(1))))?;
    let first = state.active_cone_id().expect("first cone");
    state.dispatch(Command::AddNewCone(Seed::Pin(PinId::from_raw(1))))?;
    let second = state.active_cone_id().expect("second cone");
    assert_ne!(first, second);

    state.dispatch(Command::Expand(EndpointId::from_raw(1)))?;
    assert!(
        state
            .cone(second)
            .expect("second state")
            .view()
            .nodes
            .contains(&ConeNode::Net(NetId::from_raw(1)))
    );
    assert!(
        !state
            .cone(first)
            .expect("first state")
            .view()
            .nodes
            .contains(&ConeNode::Net(NetId::from_raw(1)))
    );

    state.dispatch(Command::FocusSource(source.clone()))?;
    assert_eq!(state.selected_source(), Some(&source));
    Ok(())
}
