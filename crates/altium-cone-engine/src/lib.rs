//! Deterministic, UI-independent one-boundary cone exploration.

mod relation;
mod state;
mod view;

pub use state::{ConeError, ConeState, ExpansionResult, Seed};
pub use view::{ConeEdge, ConeNode, ConeTarget, ConeView};
