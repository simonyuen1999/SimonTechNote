//! A sample application launcher built with the `rust-glass` GUI library.
//!
//! Applications are declared in [`registry::APPLICATIONS`]. The launcher draws
//! them in a glass window, and a double click starts the selected command in
//! a detached process with [`process::launch_detached`].

pub mod launcher;
pub mod process;
pub mod registry;

pub use launcher::LauncherApp;
pub use process::{LaunchError, launch_detached};
pub use registry::{APPLICATIONS, AppEntry};
