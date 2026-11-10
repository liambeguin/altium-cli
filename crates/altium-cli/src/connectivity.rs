use std::path::Path;

use altium_connectivity::{Design, ProjectInput, build_project, design_from_sheet};
use altium_format::{AltiumProject, SchDoc};
use anyhow::{Context, Result, bail};
use clap::ValueEnum;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ConnectivitySummary {
    pub document_count: usize,
    pub component_count: usize,
    pub pin_count: usize,
    pub endpoint_count: usize,
    pub net_count: usize,
    pub diagnostic_count: usize,
}

pub fn summarize(path: &Path) -> Result<ConnectivitySummary> {
    let design = load_design(path)?;
    Ok(ConnectivitySummary {
        document_count: design.documents().count(),
        component_count: design
            .documents()
            .flat_map(|document| document.components())
            .count(),
        pin_count: design.pins().count(),
        endpoint_count: design.endpoints().count(),
        net_count: design.nets().count(),
        diagnostic_count: design.diagnostics().len(),
    })
}

pub fn render_connectivity_summary(
    summary: &ConnectivitySummary,
    format: OutputFormat,
) -> Result<String> {
    match format {
        OutputFormat::Text => Ok(format!(
            "documents: {}\ncomponents: {}\npins: {}\nendpoints: {}\nnets: {}\ndiagnostics: {}\n",
            summary.document_count,
            summary.component_count,
            summary.pin_count,
            summary.endpoint_count,
            summary.net_count,
            summary.diagnostic_count,
        )),
        OutputFormat::Json => serde_json::to_string_pretty(summary)
            .context("serializing connectivity summary")
            .map(|json| format!("{json}\n")),
    }
}

fn load_design(path: &Path) -> Result<Design> {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase);
    match extension.as_deref() {
        Some("schdoc") => {
            let document = SchDoc::open(path)
                .with_context(|| format!("opening schematic '{}':", path.display()))?;
            let sheet = document
                .sheet()
                .with_context(|| format!("reading schematic sheet '{}':", path.display()))?;
            design_from_sheet(
                altium_connectivity::DocumentId::from_raw(document_id(path)),
                path,
                &sheet,
            )
            .map_err(anyhow::Error::msg)
        }
        Some("prjpcb") => {
            let project = AltiumProject::open(path)
                .with_context(|| format!("opening project '{}':", path.display()))?;
            let mut documents = Vec::new();
            for document_path in project.document_paths() {
                let document_path = path
                    .parent()
                    .unwrap_or_else(|| Path::new("."))
                    .join(document_path.replace('\\', "/"));
                let is_schematic = document_path
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("schdoc"));
                if !is_schematic {
                    continue;
                }
                if !document_path.is_file() {
                    bail!(
                        "project '{}' references missing schematic '{}'",
                        path.display(),
                        document_path.display()
                    );
                }
                let document = SchDoc::open(&document_path)
                    .with_context(|| format!("opening schematic '{}':", document_path.display()))?;
                let sheet = document.sheet().with_context(|| {
                    format!("reading schematic sheet '{}':", document_path.display())
                })?;
                documents.push((
                    altium_connectivity::DocumentId::from_raw(document_id(&document_path)),
                    document_path,
                    sheet,
                ));
            }
            build_project(ProjectInput { documents }).map_err(anyhow::Error::msg)
        }
        _ => bail!(
            "unsupported design path '{}'; expected .PrjPcb or .SchDoc",
            path.display()
        ),
    }
}

fn document_id(path: &Path) -> u64 {
    let mut hash = 2_166_136_261u64;
    for byte in path.to_string_lossy().as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(16_777_619);
    }
    hash.max(1)
}

#[cfg(test)]
mod tests {
    use super::{ConnectivitySummary, OutputFormat, render_connectivity_summary};

    #[test]
    fn renders_stable_text_summary() {
        let summary = ConnectivitySummary {
            document_count: 1,
            component_count: 2,
            pin_count: 4,
            endpoint_count: 4,
            net_count: 1,
            diagnostic_count: 0,
        };
        let text = render_connectivity_summary(&summary, OutputFormat::Text).expect("text summary");
        assert_eq!(
            text,
            "documents: 1\ncomponents: 2\npins: 4\nendpoints: 4\nnets: 1\ndiagnostics: 0\n"
        );
    }

    #[test]
    fn renders_json_summary() {
        let summary = ConnectivitySummary {
            document_count: 1,
            component_count: 0,
            pin_count: 0,
            endpoint_count: 0,
            net_count: 0,
            diagnostic_count: 1,
        };
        let json = render_connectivity_summary(&summary, OutputFormat::Json).expect("json summary");
        assert!(json.contains("\"document_count\": 1"));
        assert!(json.contains("\"diagnostic_count\": 1"));
    }
}
