use std::fs;

use altium_format::AltiumProject;
use altium_viewer_core::{connectivity_summary, load_project};
use tempfile::tempdir;

#[test]
fn blank_project_loads_without_documents() {
    let dir = tempdir().expect("temporary directory");
    let project_path = dir.path().join("blank.PrjPcb");
    AltiumProject::new_blank_ad26()
        .save(&project_path)
        .expect("save blank project");

    let loaded = load_project(&project_path).expect("blank project loads");
    assert_eq!(loaded.project_path, project_path);
    assert!(loaded.documents.is_empty());
    assert_eq!(connectivity_summary(&loaded).document_count, 0);
}

#[test]
fn missing_project_path_reports_path_context() {
    let dir = tempdir().expect("temporary directory");
    let missing = dir.path().join("missing.PrjPcb");

    let error = load_project(&missing).expect_err("missing project must fail");
    assert!(error.to_string().contains("missing.PrjPcb"));
}

#[test]
fn direct_schdoc_load_rejects_invalid_input() {
    let dir = tempdir().expect("temporary directory");
    let schematic = dir.path().join("bad.SchDoc");
    fs::write(&schematic, b"not an Altium schematic").expect("write invalid schematic");

    let error = load_project(&schematic).expect_err("invalid schematic must fail");
    assert!(error.to_string().contains("bad.SchDoc"));
}
