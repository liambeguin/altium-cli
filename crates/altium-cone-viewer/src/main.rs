mod app;
mod cone_view;
mod context_menu;
mod graph_layout;
mod layout;
mod source_view;

use std::process::ExitCode;

fn main() -> ExitCode {
    let spec = rune::AppSpec::<app::RuneApp> {
        ..rune::AppSpec::new(
            "Altium Cone Explorer",
            (1100.0, 700.0),
            app::RuneApp::default,
            app::view,
        )
    };
    match rune::App::new(spec).try_run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Altium Cone Explorer failed to start: {error}");
            ExitCode::FAILURE
        }
    }
}
