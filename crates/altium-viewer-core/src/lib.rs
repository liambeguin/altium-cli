//! UI-independent application state and loading for the schematic cone viewer.

mod loader;
mod source_scene;

pub use loader::{
    ConnectivitySummary, LoadError, LoadedDocument, LoadedProject, connectivity_summary,
    load_project,
};
pub use source_scene::{SourceObject, SourceScene};
