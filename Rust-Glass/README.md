# Rust Glass Workspace

A Cargo workspace of native macOS GUI applications built with the
[`rust-glass`](https://crates.io/crates/rust-glass) "Liquid Glass" library.

## Applications

### Rust Glass Launcher

Package: `rust-glass-launcher` (workspace root)

![Rust Glass Launcher](preview.png)

Shows a list of applications and starts one when its row is double-clicked.
Applications are declared in Rust in `src/registry.rs`; a row can start Python
code, a shell command, a macOS application, or another Rust Glass binary.

The launcher also lists the two workspace apps below. Their entries launch
`target/release/glass-clock` and `target/release/glass-notes`, so run
`make build` once before using those rows.

### Glass Clock

Package: `glass-clock` — directory `apps/glass-clock`

![Glass Clock](apps/glass-clock/preview.png)

A local-time clock with an analog face and a digital display. It includes
24-hour and show-seconds switches and redraws itself just after each whole
second.

### Glass Notes

Package: `glass-notes` — directory `apps/glass-notes`

![Glass Notes](apps/glass-notes/preview.png)

A small multi-note editor with a note list, New/Delete controls, editable
titles and bodies, and autosave. Changes are written about 0.8 seconds after
you stop typing; Save and Command+S force an immediate save.

On macOS notes are stored at:

```text
~/Library/Application Support/Glass Notes/notes.json
```

On Linux the file is `~/.local/share/glass-notes/notes.json`; on Windows it is
`%APPDATA%\Glass Notes\notes.json`. The file is JSON with one
`{ "title": ..., "body": ... }` object per note.

## Requirements

- Rust 1.90 or newer
- macOS with a Metal-capable GPU (the sample detached-launch code targets Unix)
- Python 3 with Tkinter for the example Clock (Python) row

Cargo downloads `rust-glass`, `chrono`, `serde`, and `serde_json` on the first
build.

## Build and run

From this directory:

```sh
make build       # build the launcher and both workspace apps (release)
make run         # build, then run the launcher
make run-clock   # run Glass Clock
make run-notes   # run Glass Notes
```

Equivalent Cargo commands:

```sh
cargo build --release --workspace
cargo run --release -p rust-glass-launcher
cargo run --release -p glass-clock
cargo run --release -p glass-notes
```

At the workspace root, plain `cargo build --release` builds only the root
`rust-glass-launcher` package. Use `--workspace` (or `make build`) to build
all three applications.

The release binaries are:

```text
target/release/rust-glass-launcher
target/release/glass-clock
target/release/glass-notes
```

## Workspace layout

```text
Rust-Glass/
├── Cargo.toml                  # workspace + launcher package
├── src/                        # Rust Glass Launcher
│   ├── registry.rs             # editable application list
│   ├── launcher.rs             # launcher UI and row interaction
│   ├── process.rs              # detached process launch
│   └── main.rs
├── apps/
│   ├── glass-clock/            # clock package
│   │   ├── Cargo.toml
│   │   └── src/main.rs
│   └── glass-notes/            # notes package
│       ├── Cargo.toml
│       └── src/main.rs
├── scripts/                    # Python and shell sample applications
├── Makefile
└── Cargo.lock
```

## Test

```sh
make test
```

or:

```sh
cargo test --workspace
```

Current tests cover:

- launcher registry completeness, unique keys/names, and workspace app entries
- launcher single click selects and double click launches once
- injected launch results and launch errors
- detached processes not being children of the launcher
- shell quoting with apostrophes
- 12-hour and 24-hour clock formatting
- missing/valid/invalid notes files, JSON round trips, and sidebar labels

`make check` runs `cargo fmt --all --check` and
`cargo clippy --workspace --all-targets -- -D warnings`.

## Add your applications to the launcher

Edit `APPLICATIONS` at the top of `src/registry.rs`:

```rust
AppEntry {
    key: "my-python-tool",
    name: "My Python Tool",
    description: "A Python GUI started by the launcher",
    command: "python3 /absolute/path/to/my_tool.py",
    icon: Icon::Star,
    color: Color::PURPLE,
}
```

Each `command` is run through `/bin/sh -c` in the project root directory, so
these forms all work:

```rust
// A workspace Rust Glass app
command: "./target/release/glass-clock",

// Python
command: "python3 scripts/clock.py",

// Shell command or script
command: "bash scripts/system_info.sh",

// Any installed macOS application
command: "open -a Calculator",

// An executable with arguments
command: "/Applications/MyApp.app/Contents/MacOS/MyApp --some-flag",
```

The Python and shell rows use the scripts in `scripts/`. The Calculator,
TextEdit, and Terminal rows use the macOS `open` command; replace them with
your own entries.

## Add another Rust Glass app

The workspace members are `apps/*`, so a new package directory is picked up
automatically:

```text
apps/glass-weather/
├── Cargo.toml
└── src/main.rs
```

Use a package manifest like the `glass-clock` one:

```toml
[package]
name = "glass-weather"
version = "0.1.0"
edition = "2024"

[dependencies]
rust-glass.workspace = true
```

Then build and run it:

```sh
cargo run --release -p glass-weather
```

Add an `AppEntry` to the launcher if you want it in the list.

## How launch detachment works

`launch_detached` in `src/process.rs` starts a short-lived `/bin/sh` process
from the GUI. That process starts the requested command with `nohup`, detached
from the GUI's standard input/output and in the background, reports its pid,
and exits immediately. The requested command is then orphaned and adopted by
the system (`launchd` on macOS), not kept as a child of the GUI.

A successful call means the detached shell started; it cannot know whether the
program stays running after startup. For example, a Python script with a
missing dependency will still exit after starting. Use `exec` inside a command
if you want the status in the window to show the application's own pid.

## Files

- `Cargo.toml` — workspace and launcher manifest
- `Cargo.lock` — shared resolved dependency versions
- `src/registry.rs` — the editable launcher application list
- `src/launcher.rs` — launcher window, list rows, and double-click handling
- `src/process.rs` — detached process launch implementation
- `apps/glass-clock/src/main.rs` — Glass Clock application
- `apps/glass-notes/src/main.rs` — Glass Notes application and persistence
- `scripts/clock.py` — example Python/Tkinter application
- `scripts/system_info.sh` — example shell application
- `Makefile` — build, run, test, format, and check commands
