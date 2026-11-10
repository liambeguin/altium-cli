mod app;
mod cone_view;
mod context_menu;
mod layout;
mod source_view;

fn main() {
    rune::run(rune::AppSpec::<app::RuneApp> {
        ..rune::AppSpec::new(
            "Altium Cone Explorer",
            (1100.0, 700.0),
            app::RuneApp::default,
            app::view,
        )
    });
}
