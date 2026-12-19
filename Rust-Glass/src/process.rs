//! Detached process launching.
//!
//! The launcher process starts a short-lived shell. That shell in turn starts
//! the requested command with `nohup`, redirects its standard streams, and
//! exits without waiting for it. The requested process is therefore orphaned
//! and adopted by the system (launchd on macOS), not kept as a child of the
//! GUI. The returned process id is the detached shell's pid; using `exec` in a
//! command makes that pid the application's own pid.

use std::fmt;
use std::path::{Path, PathBuf};

/// Errors from [`launch_detached`].
#[derive(Debug)]
pub enum LaunchError {
    /// The helper shell could not be started.
    Spawn(std::io::Error),
    /// The helper shell exited unsuccessfully.
    ShellFailed(std::process::ExitStatus),
    /// The helper shell did not print a valid process id.
    InvalidPid(String),
    /// This platform has no detached launcher in this sample.
    Unsupported,
}

impl fmt::Display for LaunchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spawn(error) => write!(f, "could not start the helper shell: {error}"),
            Self::ShellFailed(status) => write!(f, "the helper shell exited with {status}"),
            Self::InvalidPid(output) => {
                write!(
                    f,
                    "the helper shell returned an invalid process id: {output:?}"
                )
            }
            Self::Unsupported => {
                write!(
                    f,
                    "detached launching is only implemented for Unix systems in this sample"
                )
            }
        }
    }
}

impl std::error::Error for LaunchError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Spawn(error) => Some(error),
            _ => None,
        }
    }
}

/// The directory whose relative paths are used by the sample commands.
///
/// The path is recorded when the program is compiled. This is reliable for
/// running the sample from this directory with Cargo or the Makefile. If the
/// binary is installed somewhere else, use absolute paths in app commands.
pub fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Starts `command` through `/bin/sh -c` and detaches it from this process.
///
/// The command runs with `working_dir` as its working directory. Its stdin,
/// stdout and stderr go to `/dev/null`. The GUI only waits for the short-lived
/// helper shell, not for the command.
///
/// On successful return, the command has been started, but this does not
/// guarantee that it stays running: for example, a Python script can still
/// fail after startup. Those errors are not visible to the GUI.
pub fn launch_detached(command: &str, working_dir: &Path) -> Result<u32, LaunchError> {
    #[cfg(unix)]
    {
        use std::process::{Command, Stdio};

        // The outer subshell runs the command with nohup as a background job,
        // prints its pid, and exits immediately. The background process is
        // orphaned, so the GUI is not its parent.
        let script = format!(
            "( nohup /bin/sh -c {} </dev/null >/dev/null 2>&1 & echo $! )",
            shell_quote(command)
        );

        let output = Command::new("/bin/sh")
            .arg("-c")
            .arg(script)
            .current_dir(working_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .map_err(LaunchError::Spawn)?;

        if !output.status.success() {
            return Err(LaunchError::ShellFailed(output.status));
        }

        let output = String::from_utf8_lossy(&output.stdout);
        let pid = output
            .trim()
            .parse::<u32>()
            .map_err(|_| LaunchError::InvalidPid(output.to_string()))?;

        if pid == 0 {
            return Err(LaunchError::InvalidPid(output.to_string()));
        }

        Ok(pid)
    }

    #[cfg(not(unix))]
    {
        let _ = (command, working_dir);
        Err(LaunchError::Unsupported)
    }
}

/// Quotes one argument for a POSIX shell.
///
/// A single-quoted shell string cannot contain a single quote, so each one is
/// represented by ending the quote, adding a quoted quote, and starting again.
fn shell_quote(value: &str) -> String {
    let mut quoted = String::with_capacity(value.len() + 2);
    quoted.push('\'');
    for character in value.chars() {
        if character == '\'' {
            quoted.push_str("'\"'\"'");
        } else {
            quoted.push(character);
        }
    }
    quoted.push('\'');
    quoted
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    fn wait_for_marker(path: &Path) -> Option<String> {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if let Ok(contents) = std::fs::read_to_string(path) {
                // Wait for both the pid line and the quoted-text line, so a
                // partial write cannot make the assertion below flaky.
                if contents.lines().count() == 2 {
                    return Some(contents);
                }
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        None
    }

    fn parent_pid(pid: u32) -> Option<u32> {
        let output = std::process::Command::new("ps")
            .args(["-o", "ppid=", "-p", &pid.to_string()])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        String::from_utf8_lossy(&output.stdout).trim().parse().ok()
    }

    #[test]
    fn shell_quote_handles_apostrophes() {
        assert_eq!(shell_quote("plain"), "'plain'");
        assert_eq!(shell_quote("it's ok"), "'it'\"'\"'s ok'");
    }

    #[test]
    fn detached_process_is_not_a_child_of_the_launcher() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("the test clock should be after the epoch")
            .as_nanos();
        let marker = std::env::temp_dir().join(format!(
            "rust-glass-detached-{}-{stamp}.txt",
            std::process::id()
        ));

        // Sleeping briefly before writing gives the helper shell time to exit
        // and the command time to be adopted by the system. `exec` makes the
        // sleeping process the same pid that the command reported.
        let command = format!(
            "sleep 0.3; printf '%s\\n%s' \"$$\" \"it's detached\" > '{}'; exec sleep 30",
            marker.display()
        );

        let pid = launch_detached(&command, &std::env::temp_dir())
            .expect("the detached launch should succeed");

        let contents =
            wait_for_marker(&marker).expect("the detached command should write its marker");
        let lines: Vec<&str> = contents.lines().collect();
        assert_eq!(lines.len(), 2, "unexpected marker content: {contents:?}");
        assert_eq!(
            lines[0],
            pid.to_string(),
            "the reported pid should match the shell"
        );
        assert_eq!(
            lines[1], "it's detached",
            "apostrophes should survive shell quoting"
        );

        let parent = parent_pid(pid).expect("the detached process should still be visible");
        assert_ne!(
            parent,
            std::process::id(),
            "the launched process must not have the GUI as its parent"
        );
        assert_ne!(parent, 0, "the launched process should have a real parent");

        // Clean up the intentionally long-running sleeper.
        let _ = std::process::Command::new("kill")
            .arg("-TERM")
            .arg(pid.to_string())
            .status();
        let _ = std::fs::remove_file(&marker);
    }
}
