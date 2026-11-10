use std::path::Path;
use std::sync::Arc;

use rune::{Cx, El};

use altium_viewer_core::{AppState, load_project};

use crate::layout::build_layout;

pub struct RuneApp {
    pub core: Option<AppState>,
    pub status: String,
}

impl Default for RuneApp {
    fn default() -> Self {
        let Some(path) = std::env::args().nth(1) else {
            return Self {
                core: None,
                status: "Ready; pass a .PrjPcb or .SchDoc path as the first argument".to_owned(),
            };
        };
        match load_project(Path::new(&path)) {
            Ok(project) => Self {
                core: Some(AppState::new(Arc::new(project))),
                status: format!("Loaded {path}"),
            },
            Err(error) => Self {
                core: None,
                status: error.to_string(),
            },
        }
    }
}

pub fn view(state: &RuneApp, _: &mut Cx<RuneApp>) -> El {
    build_layout(state)
}
