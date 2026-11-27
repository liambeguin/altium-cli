use altium_connectivity::{
    CoordPoint, DocumentId, EndpointKind, ProjectInput, RelationKind, build_project,
};
use altium_format::api::{
    Port, SchDocSheet, SheetEntry, SheetObject, SheetSymbol, SheetSymbolChild, Template,
};
use altium_format_types::coord::Coord;
use altium_format_types::color::Color;
use altium_format_types::sch::{
    HorizontalAlign, LeftRightSide, PenWidth, PortArrowStyle, PortIoType, SheetStyle,
    SheetSymbolType,
};

fn origin() -> CoordPoint {
    CoordPoint::new(Coord::ZERO, Coord::ZERO)
}

fn blank_sheet(objects: Vec<SheetObject>) -> SchDocSheet {
    SchDocSheet {
        fonts: Vec::new(),
        snap_grid_size: Coord::default(),
        visible_grid_size: Coord::default(),
        hot_spot_grid_size: Coord::default(),
        snap_grid_on: false,
        visible_grid_on: false,
        hot_spot_grid_on: false,
        sheet_style: SheetStyle::default(),
        use_custom_sheet: false,
        custom_width: Coord::default(),
        custom_height: Coord::default(),
        area_color: Color::default(),
        border_on: false,
        title_block_on: false,
        show_template_graphics: false,
        template_file_name: String::new(),
        display_unit: 0,
        workspace_orientation: 0,
        show_hidden_pins: false,
        template: Template {
            file_name: String::new(),
            children: Vec::new(),
        },
        objects,
    }
}

fn port(id: &str, name: &str) -> Port {
    Port {
        unique_id: id.to_owned(),
        name: name.to_owned(),
        location: origin(),
        io_type: PortIoType::default(),
        style: PortArrowStyle::default(),
        width: Coord::default(),
        height: Coord::default(),
        color: Color::default(),
        area_color: Color::default(),
        text_color: Color::default(),
        font_id: 0,
        alignment: HorizontalAlign::default(),
        harness_type: String::new(),
        border_width: PenWidth::default(),
        auto_size: false,
        port_name_is_hidden: false,
    }
}

fn sheet_entry(id: &str, name: &str) -> SheetEntry {
    SheetEntry {
        unique_id: id.to_owned(),
        name: name.to_owned(),
        io_type: PortIoType::default(),
        side: LeftRightSide::default(),
        distance_from_top: Coord::default(),
        style: PortArrowStyle::default(),
        color: Color::default(),
        area_color: Color::default(),
        text_color: Color::default(),
        text_font_id: 0,
    }
}

fn sheet_symbol(id: &str, file_name: &str, entries: Vec<SheetEntry>) -> SheetSymbol {
    SheetSymbol {
        unique_id: id.to_owned(),
        location: origin(),
        x_size: Coord::default(),
        y_size: Coord::default(),
        color: Color::default(),
        area_color: Color::default(),
        line_width: PenWidth::default(),
        is_solid: false,
        symbol_type: SheetSymbolType::default(),
        sheet_name: String::new(),
        file_name: file_name.to_owned(),
        children: entries.into_iter().map(SheetSymbolChild::Entry).collect(),
    }
}

#[test]
fn hierarchical_sheet_entry_binds_to_unambiguous_child_port() {
    let parent = blank_sheet(vec![SheetObject::SheetSymbol(sheet_symbol(
        "SYM1",
        "child.SchDoc",
        vec![sheet_entry("E1", "SIG")],
    ))]);
    let child = blank_sheet(vec![SheetObject::Port(port("P1", "SIG"))]);

    let design = build_project(ProjectInput {
        documents: vec![
            (DocumentId::from_raw(1), "parent.SchDoc".into(), parent),
            (DocumentId::from_raw(2), "child.SchDoc".into(), child),
        ],
    })
    .expect("valid project topology");

    let hierarchy_relations: Vec<_> = design
        .relations()
        .iter()
        .filter(|relation| relation.kind == RelationKind::Hierarchy)
        .collect();
    assert_eq!(hierarchy_relations.len(), 1);

    let target = design
        .endpoint(hierarchy_relations[0].to)
        .expect("bound port endpoint");
    assert!(matches!(target.kind(), EndpointKind::Port { name } if name == "SIG"));
}

#[test]
fn ambiguous_hierarchical_sheet_entry_reports_diagnostic_instead_of_guessing() {
    let parent = blank_sheet(vec![SheetObject::SheetSymbol(sheet_symbol(
        "SYM1",
        "child.SchDoc",
        vec![sheet_entry("E1", "SIG")],
    ))]);
    let child = blank_sheet(vec![
        SheetObject::Port(port("P1", "SIG")),
        SheetObject::Port(port("P2", "SIG")),
    ]);

    let design = build_project(ProjectInput {
        documents: vec![
            (DocumentId::from_raw(1), "parent.SchDoc".into(), parent),
            (DocumentId::from_raw(2), "child.SchDoc".into(), child),
        ],
    })
    .expect("valid project topology");

    assert!(
        design
            .relations()
            .iter()
            .all(|relation| relation.kind != RelationKind::Hierarchy),
        "ambiguous sheet entry must not guess a binding"
    );
    assert!(
        design
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.message().contains("resolves to 2 child ports")),
        "ambiguous sheet entry must report a diagnostic"
    );
}

#[test]
fn missing_hierarchical_sheet_entry_target_reports_diagnostic() {
    let parent = blank_sheet(vec![SheetObject::SheetSymbol(sheet_symbol(
        "SYM1",
        "child.SchDoc",
        vec![sheet_entry("E1", "MISSING")],
    ))]);
    let child = blank_sheet(vec![SheetObject::Port(port("P1", "SIG"))]);

    let design = build_project(ProjectInput {
        documents: vec![
            (DocumentId::from_raw(1), "parent.SchDoc".into(), parent),
            (DocumentId::from_raw(2), "child.SchDoc".into(), child),
        ],
    })
    .expect("valid project topology");

    assert!(
        design
            .relations()
            .iter()
            .all(|relation| relation.kind != RelationKind::Hierarchy)
    );
    assert!(
        design
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.message().contains("resolves to 0 child ports"))
    );
}
