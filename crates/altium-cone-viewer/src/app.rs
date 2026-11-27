use std::path::Path;
use std::sync::Arc;

use rune::{Cx, El};

use altium_viewer_core::{AppState, load_project};

use crate::layout::build_layout;

pub struct RuneApp {
    pub core: Option<AppState>,
    pub status: String,
    pub zoom: f32,
}

impl Default for RuneApp {
    fn default() -> Self {
        let path = std::env::args().skip(1).find(|argument| {
            Path::new(argument)
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| {
                    extension.eq_ignore_ascii_case("prjpcb")
                        || extension.eq_ignore_ascii_case("schdoc")
                })
        });
        let Some(path) = path else {
            return Self {
                core: None,
                status: "Ready; pass a .PrjPcb or .SchDoc path as the first argument".to_owned(),
                zoom: 1.0,
            };
        };
        match load_project(Path::new(&path)) {
            Ok(project) => Self {
                core: Some(AppState::new(Arc::new(project))),
                status: format!("Loaded {path}"),
                zoom: 1.0,
            },
            Err(error) => Self {
                core: None,
                status: error.to_string(),
                zoom: 1.0,
            },
        }
    }
}

pub fn view(state: &RuneApp, _: &mut Cx<RuneApp>) -> El {
    build_layout(state)
}
