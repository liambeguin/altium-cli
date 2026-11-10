use altium_viewer_core::ContextAction;
use rune::{PopupItem, PopupMenu};

pub fn context_menu_for(action_set: &[ContextAction]) -> PopupMenu {
    let mut menu = PopupMenu::new();
    for action in action_set {
        let (id, title) = match action {
            ContextAction::AddToNewCone(_) => ("add-new-cone", "Add to new cone view"),
        };
        menu = menu.item(PopupItem::new(id, title));
    }
    menu
}
