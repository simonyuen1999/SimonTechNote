use rust_glass::{Options, run};
use rust_glass_launcher::{APPLICATIONS, LauncherApp};

fn main() -> Result<(), String> {
    let options = Options {
        title: "Rust Glass Launcher".into(),
        size: (980.0, 700.0),
        min_size: (720.0, 540.0),
        ..Default::default()
    };

    run(options, LauncherApp::new(APPLICATIONS))
}
