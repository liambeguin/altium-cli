//! Stable, parser-independent connectivity types for Altium schematics.
//!
//! This crate intentionally exposes normalized application data rather than
//! `altium-format`'s internal record representation. Parsing and topology
//! construction are added in later modules; consumers can already use the
//! stable model types without depending on Rune or the CLI binary.

mod diagnostics;
mod ids;
mod model;

pub use altium_format_types::coord::CoordPoint;
pub use diagnostics::{Diagnostic, DiagnosticSeverity};
pub use ids::{ComponentId, DocumentId, EndpointId, NetId, PinId, RelationId};
pub use model::{
    Component, Design, Document, Endpoint, EndpointKind, ModelPoint, Net, Pin, Relation,
    RelationKind, SourceLocation,
};
