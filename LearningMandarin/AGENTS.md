# Agent notes

Read these before changing the app:

1. [`README.md`](README.md) — user-visible behavior and build/run instructions.
2. [`WINDOWS.md`](WINDOWS.md) — the full product requirements, shared speech
   architecture and Windows build/test instructions.
3. [`scripts/make-app.sh`](scripts/make-app.sh), [`Info.plist`](Info.plist) and
   [`assets/AppIcon.icns`](assets/AppIcon.icns) — macOS packaging only.

## Current platform status

- **macOS:** the app builds and runs. Speech uses
  [`avspeechsynthesizer-rs`](https://crates.io/crates/avspeechsynthesizer-rs)
  (AVSpeechSynthesizer and a Swift bridge). The release bundle is built with
  `scripts/make-app.sh`.
- **Windows:** builds and runs using the same Rust-Glass UI and shared
  cursor/playback code. `src/speech/windows.rs` uses local SAPI `ISpVoice`;
  `scripts/build-windows.ps1` is the Windows packaging path. The real-speech
  tests are ignored in the default suite and are run separately on a machine
  with an audible Mandarin SAPI voice. Follow [`WINDOWS.md`](WINDOWS.md).
- **Shared speech layer:** `src/speech/mod.rs` holds the platform-neutral API,
  voice labels, notices, utterance ids and natural-sentence text assembly.
  `src/speech/macos.rs` and `src/speech/windows.rs` are selected by `cfg`;
  both are compiled into only their own platform's binary.

## Behavior that must not regress

The detailed contract is in `WINDOWS.md` and `README.md`. The most important
points:

- Input is one Chinese/English passage, at most **120 Unicode characters**
  including punctuation and spaces. No save/load, no network, no paid/cloud TTS.
- Tables have **12 columns**; a column is one Chinese character or one whole
  English word. Punctuation never takes a column; it is drawn in gaps between
  columns. Chinese spaces are removed. Sentence ends are `.`, `。`, `?`, `!`.
- There is always a highlighted **cursor** when there are columns. New input
  resets it to the first column. A click selects the column and plays it.
- **Sync Cursor** switch, ON by default.
  - ON: **Play sentence** starts at the sentence containing the cursor and plays
    it one column at a time: set cursor → speak that column → wait for it to
    finish → move cursor to the next column → speak it → …; after the final
    finished utterance restore the cursor to where it was before the sentence
    started. The sentence ends at the sentence-ending punctuation.
  - OFF: the sentence is spoken as one natural utterance; the cursor does not
    move during playback. The speed still changes the audio.
- With Sync Cursor ON, every column is a separate TTS utterance. Speed is
  Slow/Normal/Fast (SSML prosody 80%/125%/160% on macOS) and must affect each
  utterance's duration and therefore the cursor pace. There is no timer-based
  cursor guess.
- The table must stay geometrically stable while playing. Do not add automatic
  scrolling; the status line's height is reserved so appearing/disappearing
  status messages do not shift the table.
- Defaults: **Chinese interface, Dark appearance, Sync Cursor ON**. Language,
  appearance and Sync Cursor are runtime switches and are not persisted. There is
  no save/load.
- English words have no Pinyin or tone. The word is the column and is spoken by
  the system voice.

## Working on Windows

- Read `WINDOWS.md` completely before editing.
- Split the speech layer by platform (for example `src/speech/macos.rs` and
  `src/speech/windows.rs`) and gate dependencies in `Cargo.toml` with
  `cfg(target_os = ...)`. Keep the macOS implementation working.
- Run `cargo test` for the platform-neutral/state-machine checks. On Windows,
  `cargo test -- --ignored --test-threads=1 --nocapture` runs the real local
  speech checks and needs an audible desktop and a Mandarin SAPI voice.
- In a Low-integrity automated workspace, executables built directly by Cargo
  inherit that label and cannot reach SAPI audio outputs (`0x8004503A`). Run
  `scripts/build-windows.ps1` before audio testing: it repairs the labels on the
  build/package directories and executables, so later Cargo relinks and packaged
  copies inherit Medium integrity.
- Do not remove the macOS build, `Info.plist` or `make-app.sh`; add a separate
  Windows build/packaging path.
- A Windows machine needs Rust's MSVC toolchain, Visual Studio Build Tools with
  the C++ workload, the Windows SDK, and at least one installed `zh-CN`/`zh-TW`
  voice. The current tests construct `SpeechEngine` and therefore need a
  Mandarin voice; account for this in tests and error handling.
- No Swift, `swiftc`, macOS-only crates, `.app`, `Info.plist`, `codesign` or
  `.icns` may be required on Windows.
- Build outputs, preview screenshots and generated icon files are in `.gitignore`;
  do not commit them. Regenerate them with the commands in `README.md`.
- After the port, `cargo test` and `cargo build --release` must pass on Windows.
  Test voice enumeration, all three speeds, Sync Cursor ON sequence
  step/restore, Sync Cursor OFF natural playback, Stop, English words,
  punctuation gaps, language/appearance, dark default, and the stable table.
