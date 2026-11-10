use altium_viewer_core::{Command, ContextAction};
use rune::tok::theme;
use rune::{El, col, el, text};

use crate::app::RuneApp;

pub type RuneContextMenu = El;

pub fn context_menu_for(action_set: &[ContextAction]) -> RuneContextMenu {
    let colors = theme(true);
    let mut menu = col()
        .size(260.0, 40.0 + action_set.len() as f32 * 34.0)
        .padding(8.0)
        .gap(4.0)
        .fill(colors.card)
        .child(text("Connection actions").color(colors.text));
    for action in action_set {
        let label = match action {
            ContextAction::AddToNewCone(_) => "Add to new cone view",
        };
        let command = match action {
            ContextAction::AddToNewCone(seed) => Command::AddNewCone(*seed),
        };
        menu = menu.child(
            el().w_full()
                .h(28.0)
                .fill(colors.control_track)
                .child(text(label).color(colors.text))
                .on_press(move |state: &mut RuneApp| {
                    if let Some(core) = state.core.as_mut() {
                        if let Err(error) = core.dispatch(command.clone()) {
                            state.status = error.to_string();
                        } else {
                            state.status = "Cone opened".to_owned();
                        }
                    }
                }),
        );
    }
    menu
}
