//! The applications shown in the launcher.
//!
//! Add or edit entries in [`APPLICATIONS`]. Each `command` is passed to
//! `/bin/sh -c` with the project root as the working directory, so it can be:
//!
//! - Python: `"python3 scripts/clock.py"`
//! - a shell command: `"bash scripts/system_info.sh"`
//! - an installed application: `"open -a Calculator"`
//! - any other executable or command line.
//!
//! Commands run detached. Redirection, `&`, quoting and environment variables
//! follow normal shell rules.

use rust_glass::{Color, Icon};

/// One application that the launcher can start.
#[derive(Clone, Copy, Debug)]
pub struct AppEntry {
    /// Stable identifier, used for the widget id and for tests.
    pub key: &'static str,
    /// Name shown in the list.
    pub name: &'static str,
    /// One-line description shown beneath the name.
    pub description: &'static str,
    /// Shell command used to start the application.
    pub command: &'static str,
    /// Icon shown on the row.
    pub icon: Icon,
    /// Color of the icon badge.
    pub color: Color,
}

/// Applications displayed by the sample launcher.
///
/// The first two use the example scripts in this repository. The last three
/// use macOS applications through the `open` command; replace them with your
/// own entries. See the module documentation for the supported command forms.
pub const APPLICATIONS: &[AppEntry] = &[
    // Applications built from this workspace. Run `make build` first.
    AppEntry {
        key: "glass-clock",
        name: "Glass Clock",
        description: "A Rust Glass clock with analog and digital time",
        command: "./target/release/glass-clock",
        icon: Icon::Sun,
        color: Color::YELLOW,
    },
    AppEntry {
        key: "glass-notes",
        name: "Glass Notes",
        description: "A Rust Glass notepad with automatic saving",
        command: "./target/release/glass-notes",
        icon: Icon::Pencil,
        color: Color::PINK,
    },
    AppEntry {
        key: "python-clock",
        name: "Clock (Python)",
        description: "A Tkinter window started by a Python script",
        command: "python3 scripts/clock.py",
        icon: Icon::Calendar,
        color: Color::TEAL,
    },
    AppEntry {
        key: "shell-report",
        name: "System Report (Shell)",
        description: "A bash script that writes a report and opens it",
        command: "bash scripts/system_info.sh",
        icon: Icon::Info,
        color: Color::BLUE,
    },
    AppEntry {
        key: "calculator",
        name: "Calculator",
        description: "The macOS Calculator app",
        command: "open -a Calculator",
        icon: Icon::Grid,
        color: Color::GREEN,
    },
    AppEntry {
        key: "textedit",
        name: "TextEdit",
        description: "The macOS TextEdit app",
        command: "open -a TextEdit",
        icon: Icon::Pencil,
        color: Color::ORANGE,
    },
    AppEntry {
        key: "terminal",
        name: "Terminal",
        description: "The macOS Terminal app",
        command: "open -a Terminal",
        icon: Icon::Window,
        color: Color::PURPLE,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn registry_entries_are_complete_and_unique() {
        assert!(
            !APPLICATIONS.is_empty(),
            "the sample list should not be empty"
        );

        let mut keys = HashSet::new();
        let mut names = HashSet::new();

        for app in APPLICATIONS {
            assert!(!app.key.trim().is_empty(), "an app has an empty key");
            assert!(!app.name.trim().is_empty(), "{} has an empty name", app.key);
            assert!(
                !app.description.trim().is_empty(),
                "{} has an empty description",
                app.key
            );
            assert!(
                !app.command.trim().is_empty(),
                "{} has an empty command",
                app.key
            );
            assert!(keys.insert(app.key), "duplicate app key: {}", app.key);
            assert!(names.insert(app.name), "duplicate app name: {}", app.name);
        }
    }

    #[test]
    fn workspace_apps_are_registered() {
        for key in ["glass-clock", "glass-notes"] {
            assert!(
                APPLICATIONS.iter().any(|app| app.key == key),
                "the workspace app {key} should be in the launcher"
            );
        }
    }
}
