use std::collections::HashMap;
use std::sync::Arc;

use altium_cone_engine::{ConeError, ConeState, Seed};
use altium_connectivity::{DocumentId, EndpointId, NetId, PinId, SourceLocation};

use crate::loader::LoadedProject;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct TabId(u64);

impl TabId {
    pub const fn raw(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ConeId(u64);

impl ConeId {
    pub const fn raw(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tab {
    Source(DocumentId),
    Cone(ConeId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceObjectId {
    Pin(PinId),
    Net(NetId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContextAction {
    AddToNewCone(Seed),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Command {
    AddNewCone(Seed),
    Expand(EndpointId),
    ExpandNet(NetId),
    UndoExpansion,
    FocusSource(SourceLocation),
    ActivateTab(TabId),
    CloseTab(TabId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Effect {
    Noop,
    OpenedCone(ConeId),
    UpdatedCone(ConeId),
    FocusedSource,
    ClosedTab(TabId),
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Cone(#[from] ConeError),
    #[error("no active cone tab")]
    NoActiveCone,
    #[error("tab {0:?} does not exist")]
    MissingTab(TabId),
}

pub struct AppState {
    project: Arc<LoadedProject>,
    tabs: Vec<(TabId, Tab)>,
    cones: HashMap<ConeId, ConeState>,
    active_tab: Option<TabId>,
    selected_source: Option<SourceLocation>,
    next_tab: u64,
    next_cone: u64,
}

impl AppState {
    pub fn new(project: Arc<LoadedProject>) -> Self {
        let mut state = Self {
            project,
            tabs: Vec::new(),
            cones: HashMap::new(),
            active_tab: None,
            selected_source: None,
            next_tab: 1,
            next_cone: 1,
        };
        let source_documents: Vec<_> = state
            .project
            .documents
            .iter()
            .map(|document| document.id)
            .collect();
        for document in source_documents {
            state.open_tab(Tab::Source(document));
        }
        state
    }

    pub fn project(&self) -> &LoadedProject {
        &self.project
    }

    pub fn tabs(&self) -> impl Iterator<Item = (TabId, Tab)> + '_ {
        self.tabs.iter().copied()
    }

    pub fn active_tab(&self) -> Option<(TabId, Tab)> {
        self.active_tab
            .and_then(|id| self.tabs.iter().find(|(tab_id, _)| *tab_id == id).copied())
    }

    pub fn active_cone_id(&self) -> Option<ConeId> {
        match self.active_tab() {
            Some((_, Tab::Cone(id))) => Some(id),
            _ => None,
        }
    }

    pub fn cone(&self, id: ConeId) -> Option<&ConeState> {
        self.cones.get(&id)
    }

    pub fn selected_source(&self) -> Option<&SourceLocation> {
        self.selected_source.as_ref()
    }

    pub fn context_actions(&self, object: SourceObjectId) -> Vec<ContextAction> {
        match object {
            SourceObjectId::Pin(pin) if self.project.design.pin(pin).is_some() => {
                vec![ContextAction::AddToNewCone(Seed::Pin(pin))]
            }
            SourceObjectId::Net(net) if self.project.design.net(net).is_some() => {
                vec![ContextAction::AddToNewCone(Seed::Net(net))]
            }
            _ => Vec::new(),
        }
    }

    pub fn dispatch(&mut self, command: Command) -> Result<Effect, AppError> {
        match command {
            Command::AddNewCone(seed) => {
                let cone_id = ConeId(self.next_cone);
                self.next_cone += 1;
                let cone = ConeState::new(Arc::clone(&self.project.design), seed)?;
                self.cones.insert(cone_id, cone);
                self.open_tab(Tab::Cone(cone_id));
                Ok(Effect::OpenedCone(cone_id))
            }
            Command::Expand(endpoint) => {
                let cone_id = self.active_cone_id().ok_or(AppError::NoActiveCone)?;
                self.cones
                    .get_mut(&cone_id)
                    .ok_or(AppError::MissingTab(self.active_tab.unwrap()))?
                    .expand(endpoint)?;
                Ok(Effect::UpdatedCone(cone_id))
            }
            Command::ExpandNet(net) => {
                let cone_id = self.active_cone_id().ok_or(AppError::NoActiveCone)?;
                self.cones
                    .get_mut(&cone_id)
                    .ok_or(AppError::MissingTab(self.active_tab.unwrap()))?
                    .expand_net(net)?;
                Ok(Effect::UpdatedCone(cone_id))
            }
            Command::UndoExpansion => {
                let cone_id = self.active_cone_id().ok_or(AppError::NoActiveCone)?;
                self.cones
                    .get_mut(&cone_id)
                    .ok_or(AppError::MissingTab(self.active_tab.unwrap()))?
                    .undo()?;
                Ok(Effect::UpdatedCone(cone_id))
            }
            Command::FocusSource(location) => {
                self.selected_source = Some(location.clone());
                if let Some((tab_id, _)) = self
                    .tabs
                    .iter()
                    .find(|(_, tab)| matches!(tab, Tab::Source(document) if *document == location.document()))
                {
                    self.active_tab = Some(*tab_id);
                }
                Ok(Effect::FocusedSource)
            }
            Command::ActivateTab(tab_id) => {
                if self.tabs.iter().any(|(id, _)| *id == tab_id) {
                    self.active_tab = Some(tab_id);
                    Ok(Effect::Noop)
                } else {
                    Err(AppError::MissingTab(tab_id))
                }
            }
            Command::CloseTab(tab_id) => {
                let index = self
                    .tabs
                    .iter()
                    .position(|(id, _)| *id == tab_id)
                    .ok_or(AppError::MissingTab(tab_id))?;
                let (_, tab) = self.tabs.remove(index);
                if let Tab::Cone(cone_id) = tab {
                    self.cones.remove(&cone_id);
                }
                self.active_tab = self.tabs.last().map(|(id, _)| *id);
                Ok(Effect::ClosedTab(tab_id))
            }
        }
    }

    fn open_tab(&mut self, tab: Tab) -> TabId {
        let id = TabId(self.next_tab);
        self.next_tab += 1;
        self.tabs.push((id, tab));
        self.active_tab = Some(id);
        id
    }
}
