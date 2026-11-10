//! UI-independent application state and loading for the schematic cone viewer.

mod loader;
mod source_scene;
mod state;

pub use loader::{
    ConnectivitySummary, LoadError, LoadedDocument, LoadedProject, connectivity_summary,
    load_project,
};
pub use source_scene::{SourceObject, SourceScene};
pub use state::{
    AppError, AppState, Command, ConeId, ContextAction, Effect, SourceObjectId, Tab, TabId,
};
