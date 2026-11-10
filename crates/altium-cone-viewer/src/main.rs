mod app;
mod layout;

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
