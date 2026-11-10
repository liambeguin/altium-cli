use std::path::{Path, PathBuf};
use std::sync::Arc;

use altium_connectivity::{
    BuildError, Design, Diagnostic, DocumentId, ProjectInput, build_project, design_from_sheet,
};
use altium_format::{AltiumFormatError, AltiumProject, SchDoc};

use crate::source_scene::SourceScene;

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("unsupported design path '{}'; expected .PrjPcb or .SchDoc", path.display())]
    UnsupportedPath { path: PathBuf },
    #[error("failed to read project '{}': {source}", path.display())]
    Project {
        path: PathBuf,
        #[source]
        source: AltiumFormatError,
    },
    #[error("failed to read schematic '{}': {source}", path.display())]
    Schematic {
        path: PathBuf,
        #[source]
        source: AltiumFormatError,
    },
    #[error("project '{project}' references missing schematic '{path}'")]
    MissingDocument { project: PathBuf, path: PathBuf },
    #[error("failed to build connectivity: {0}")]
    Connectivity(#[from] BuildError),
}

#[derive(Clone, Debug)]
pub struct LoadedProject {
    pub project_path: PathBuf,
    pub design: Arc<Design>,
    pub diagnostics: Vec<Diagnostic>,
    pub documents: Vec<LoadedDocument>,
}

#[derive(Clone, Debug)]
pub struct LoadedDocument {
    pub path: PathBuf,
    pub id: DocumentId,
    pub scene: SourceScene,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConnectivitySummary {
    pub document_count: usize,
    pub component_count: usize,
    pub pin_count: usize,
    pub endpoint_count: usize,
    pub net_count: usize,
    pub diagnostic_count: usize,
}

pub fn load_project(path: &Path) -> Result<LoadedProject, LoadError> {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase);
    match extension.as_deref() {
        Some("schdoc") => load_schematic_project(path),
        Some("prjpcb") => load_prjpcb_project(path),
        _ => Err(LoadError::UnsupportedPath {
            path: path.to_path_buf(),
        }),
    }
}

fn load_schematic_project(path: &Path) -> Result<LoadedProject, LoadError> {
    let (id, sheet, scene) = parse_schematic(path)?;
    let design = design_from_sheet(id, path, &sheet)?;
    let diagnostics = design.diagnostics().to_vec();
    Ok(LoadedProject {
        project_path: path.to_path_buf(),
        design: Arc::new(design),
        diagnostics,
        documents: vec![LoadedDocument {
            path: path.to_path_buf(),
            id,
            scene,
        }],
    })
}

fn load_prjpcb_project(path: &Path) -> Result<LoadedProject, LoadError> {
    let project = AltiumProject::open(path).map_err(|source| LoadError::Project {
        path: path.to_path_buf(),
        source,
    })?;
    let mut inputs = Vec::new();
    let mut documents = Vec::new();
    let mut diagnostics = Vec::new();
    for document_path in project.document_paths() {
        let document_path = normalize_document_path(path, document_path);
        let is_schematic = document_path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("schdoc"));
        if !is_schematic {
            diagnostics.push(Diagnostic::warning(
                format!(
                    "skipping non-schematic project document '{}'",
                    document_path.display()
                ),
                None,
            ));
            continue;
        }
        if !document_path.is_file() {
            return Err(LoadError::MissingDocument {
                project: path.to_path_buf(),
                path: document_path,
            });
        }
        let (id, sheet, scene) = parse_schematic(&document_path)?;
        inputs.push((id, document_path.clone(), sheet));
        documents.push(LoadedDocument {
            path: document_path,
            id,
            scene,
        });
    }
    let design = build_project(ProjectInput { documents: inputs })?;
    diagnostics.extend_from_slice(design.diagnostics());
    Ok(LoadedProject {
        project_path: path.to_path_buf(),
        design: Arc::new(design),
        diagnostics,
        documents,
    })
}

fn parse_schematic(
    path: &Path,
) -> Result<(DocumentId, altium_format::api::SchDocSheet, SourceScene), LoadError> {
    let document = document_id(path);
    let schematic = SchDoc::open(path).map_err(|source| LoadError::Schematic {
        path: path.to_path_buf(),
        source,
    })?;
    let sheet = schematic.sheet().map_err(|source| LoadError::Schematic {
        path: path.to_path_buf(),
        source,
    })?;
    let scene = SourceScene::from_sheet(document, &sheet);
    Ok((document, sheet, scene))
}

fn normalize_document_path(project: &Path, document: &str) -> PathBuf {
    let normalized = document.trim_matches('"').replace('\\', "/");
    project
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(normalized)
}

fn document_id(path: &Path) -> DocumentId {
    let mut hash = 2_166_136_261u64;
    for byte in path.to_string_lossy().as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(16_777_619);
    }
    DocumentId::from_raw(hash.max(1))
}

pub fn connectivity_summary(project: &LoadedProject) -> ConnectivitySummary {
    ConnectivitySummary {
        document_count: project.documents.len(),
        component_count: project
            .design
            .documents()
            .flat_map(|document| document.components())
            .count(),
        pin_count: project
            .design
            .documents()
            .flat_map(|document| document.components())
            .filter_map(|id| project.design.component(*id))
            .flat_map(|component| component.pins())
            .count(),
        endpoint_count: project
            .design
            .nets()
            .flat_map(|net| net.endpoints())
            .count(),
        net_count: project.design.nets().count(),
        diagnostic_count: project.diagnostics.len(),
    }
}
