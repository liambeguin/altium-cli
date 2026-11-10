use rune::{Cx, El};

use altium_viewer_core::AppState;

use crate::layout::build_layout;

pub struct RuneApp {
    pub core: Option<AppState>,
    pub status: String,
}

impl Default for RuneApp {
    fn default() -> Self {
        Self {
            core: None,
            status: "Ready".to_owned(),
        }
    }
}

pub fn view(state: &RuneApp, _: &mut Cx<RuneApp>) -> El {
    build_layout(state)
}
