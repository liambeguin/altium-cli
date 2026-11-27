use altium_format_types::CoordPoint;
use altium_viewer_core::{Command, SourceObject, SourceObjectId, SourceScene};
use rune::tok::theme;
use rune::{El, col, el, text};

use crate::app::RuneApp;
use crate::context_menu::context_menu_for;

pub type RuneCanvas = El;
#[allow(dead_code)]
pub type RunePoint = (f32, f32);

pub fn render_source_scene(scene: &SourceScene, _selection: Option<SourceObjectId>) -> RuneCanvas {
    let colors = theme(true);
    let mut canvas = col()
        .w_full()
        .h_full()
        .padding(12.0)
        .gap(6.0)
        .fill(colors.bg)
        .child(text("Source schematic").color(colors.text));

    for object in &scene.objects {
        let (label, detail) = match object {
            SourceObject::Component {
                designator,
                location,
                ..
            } => (
                "component",
                format!("{designator} @ {}", coordinate(location)),
            ),
            SourceObject::Pin {
                designator,
                name,
                location,
                ..
            } => (
                "pin",
                format!("{designator} {name} @ {}", coordinate(location)),
            ),
            SourceObject::Wire { id, vertices } => {
                ("wire", format!("{id} ({} vertices)", vertices.len()))
            }
            SourceObject::NetLabel { id, name, location } => (
                "net label",
                format!("{id}: {name} @ {}", coordinate(location)),
            ),
            SourceObject::PowerObject { id, name, location } => {
                ("power", format!("{id}: {name} @ {}", coordinate(location)))
            }
            SourceObject::Port { id, name, location } => {
                ("port", format!("{id}: {name} @ {}", coordinate(location)))
            }
            SourceObject::SheetSymbol {
                id,
                name,
                file_name,
                location,
            } => (
                "sheet",
                format!("{id}: {name} ({file_name}) @ {}", coordinate(location)),
            ),
            SourceObject::Junction { id, location } => {
                ("junction", format!("{id} @ {}", coordinate(location)))
            }
            SourceObject::NoConnect { id, location } => {
                ("no-connect", format!("{id} @ {}", coordinate(location)))
            }
            SourceObject::Unsupported { kind, id, location } => (
                "unsupported",
                match location {
                    Some(location) => format!("{kind} {id} @ {}", coordinate(location)),
                    None => format!("{kind} {id}"),
                },
            ),
        };
        let mut row = el()
            .size(520.0, 28.0)
            .fill(colors.card)
            .child(text(format!("{label:<11} {detail}")).color(colors.text_secondary));
        if let SourceObject::Pin { id, .. } = object {
            let seed = altium_cone_engine::Seed::Pin(*id);
            row = row
                .on_press(move |state: &mut RuneApp| {
                    if let Some(core) = state.core.as_mut() {
                        if let Err(error) = core.dispatch(Command::AddNewCone(seed)) {
                            state.status = error.to_string();
                        } else {
                            state.status = "Cone opened from pin".to_owned();
                        }
                    }
                })
                .on_secondary_press(move |_state: &mut RuneApp, press, tx| {
                    let menu =
                        context_menu_for(&[altium_viewer_core::ContextAction::AddToNewCone(seed)]);
                    tx.popup_menu(menu, press, move |state: &mut RuneApp, picked, _| {
                        if picked == Some("add-new-cone") {
                            if let Some(core) = state.core.as_mut() {
                                if let Err(error) = core.dispatch(Command::AddNewCone(seed)) {
                                    state.status = error.to_string();
                                } else {
                                    state.status = "Cone opened from context menu".to_owned();
                                }
                            }
                        }
                    });
                });
        }
        canvas = canvas.child(row);
    }

    canvas
}

#[allow(dead_code)]
pub fn hit_test_source(scene: &SourceScene, point: RunePoint) -> Option<SourceObjectId> {
    let target = (f64::from(point.0), f64::from(point.1));
    for object in &scene.objects {
        if let SourceObject::Pin { id, location, .. } = object {
            if near(location, target, 10.0) {
                return Some(SourceObjectId::Pin(*id));
            }
        }
    }
    None
}

#[allow(dead_code)]
fn near(point: &CoordPoint, target: (f64, f64), radius: f64) -> bool {
    let dx = point.x.to_mils() - target.0;
    let dy = point.y.to_mils() - target.1;
    dx * dx + dy * dy <= radius * radius
}

fn coordinate(point: &CoordPoint) -> String {
    format!("{:.1},{:.1} mil", point.x.to_mils(), point.y.to_mils())
}
