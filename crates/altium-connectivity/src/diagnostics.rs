use crate::model::SourceLocation;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiagnosticSeverity {
    Warning,
    Error,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    severity: DiagnosticSeverity,
    message: String,
    source: Option<SourceLocation>,
}

impl Diagnostic {
    pub fn warning(message: impl Into<String>, source: Option<SourceLocation>) -> Self {
        Self {
            severity: DiagnosticSeverity::Warning,
            message: message.into(),
            source,
        }
    }

    pub fn error(message: impl Into<String>, source: Option<SourceLocation>) -> Self {
        Self {
            severity: DiagnosticSeverity::Error,
            message: message.into(),
            source,
        }
    }

    pub fn severity(&self) -> DiagnosticSeverity {
        self.severity
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn source(&self) -> Option<&SourceLocation> {
        self.source.as_ref()
    }
}
