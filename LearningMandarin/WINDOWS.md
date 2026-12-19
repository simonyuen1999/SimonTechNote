# Windows port and build guide

> **Current status:** this repository builds and runs on macOS. It is **not yet
> buildable on Windows**. This file is the product contract and the porting
> plan. If you are an agent working on Windows, read [`AGENTS.md`](AGENTS.md)
> and [`README.md`](README.md) first, then follow this document.
>
> Do not report Windows support as working until the Windows speech backend
> exists and `cargo test`, `cargo build --release`, and the manual checks in
> [Testing on Windows](#testing-on-windows) have passed on a real Windows
> machine.

## 1. Product requirements

These are the behaviors the macOS version implements and the Windows port must
preserve.

### Input and parsing

- The input is one Chinese/English passage, limited to **120 Unicode
  characters**, counting punctuation and spaces. Input over the limit is
  truncated and a status message is shown.
- Simplified and Traditional Chinese are accepted. Traditional characters are
  converted only for dictionary lookup; the original character is displayed.
- A **column** is either:
  - one Chinese character, or
  - one whole English word: a contiguous run of ASCII letters/digits.
- Spaces are ignored. A space therefore disappears between Chinese characters,
  while a space or punctuation separates English words.
- A column is never punctuation. All punctuation (Chinese and English) is drawn
  in the gaps between columns, including the card's leading and trailing
  padding. Consecutive punctuation forms one gap group. Long punctuation groups
  are scaled to fit the gap.
- `.`, `。`, `?` and `!` (plus the full-width `？` and `！`) end a sentence.
  Other punctuation does not.
- English punctuation and spaces separate words; for example,
  `Hello, world!` has columns `Hello` and `world`, with `,` and `!` in gaps.
- English words have **no Pinyin and no tone**. The whole word is the column.

### Table layout

- There are **12 columns per table**, with unused columns left blank.
- With at most 120 columns this gives at most **10 tables**. Tables do not start
  a new row at sentence boundaries; they fill continuously.
- Each Chinese column shows, top to bottom:
  1. Pinyin with tone mark (e.g. `jīn`)
  2. the Chinese character (e.g. `今`)
  3. a tone contour: flat `—`, rising `/`, dipping `∨`, falling `\`, or a dot
     for the neutral tone
- Pinyin/character/contour are coloured by tone: first red, second orange,
  third green, fourth blue, neutral gray. English words use the normal
  foreground colour.
- Tables have an increased inter-column gap. Punctuation must never increase the
  column count.
- The table is **geometrically stable** while audio plays. There is no automatic
  scrolling. A status line is always reserved so appearing/disappearing status
  text does not shift the table.
- The last table still has twelve columns; unused trailing columns are blank.

### Cursor

- There is always a highlighted **cursor** column when there is at least one
  column.
- New input (or Clear) resets the cursor to the first column. Clear removes it.
- Clicking a column selects it immediately and plays that character/word. After
  that single sound finishes, the cursor remains on that column.
- With **Sync Cursor ON** (the default), the cursor moves through the columns in
  reading order during sentence playback. When the sentence finishes or is
  stopped, the cursor returns to the position it had before the sentence playback
  started.
- With **Sync Cursor OFF**, sentence playback uses one natural utterance and the
  cursor does not move during playback.
- Double-clicking a column selects that column and plays its sentence. With Sync
  Cursor ON the cursor returns to the clicked column when the sentence finishes;
  with it OFF the cursor stays on the clicked column while the natural sentence
  plays.
- A cursor is never on punctuation, because punctuation has no column.

### Sentence playback and Sync Cursor

The **Play sentence** button plays the sentence containing the cursor. The
sentence boundaries are the `.`, `。`, `?` and `!` punctuation above. There is a
**Sync Cursor** switch, **ON by default**.

**Sync Cursor ON** — required algorithm:

1. Remember the previous cursor.
2. Move the cursor to the first column of the sentence.
3. Set the cursor to the current column.
4. Speak that column as one TTS utterance.
5. Wait for that utterance to finish.
6. Move the cursor to the next column and speak it.
7. Repeat until the sentence-ending punctuation (or end of input if there is no
   ending punctuation).
8. Restore the cursor to the remembered previous position.

**Sync Cursor OFF** — required behavior:

- Speak the whole sentence as **one natural utterance** (not one utterance per
  column).
- The cursor stays on its current column throughout playback; it does not move
  and does not need to be restored.
- The speed setting still changes the natural sentence audio, but there is no
  cursor/audio synchronization requirement because the cursor is stationary.

Consequences:

- With Sync Cursor ON, each column is a **separate utterance**. The cursor must
  be set **before** the utterance starts, and must not advance until that
  utterance has finished.
- Speed controls must change the duration of each column's utterance, so the
  cursor pace changes with Slow/Normal/Fast.
- There must be no timer that guesses cursor progress. Use the actual finished
  event of each utterance.
- The sentence stops at its ending punctuation; it does not continue into the
  next sentence.
- A single-click word playback has the same single-utterance behavior and leaves
  the cursor on that word.
- Stopping a sentence with Stop restores the pre-sentence cursor when Sync
  Cursor is ON. With Sync Cursor OFF the cursor stays put. Stopping a single word
  leaves the cursor on that word.

### Speed, voices, language, appearance

- The Voice menu lists available Mandarin voices (`zh-CN` and `zh-TW`), with
  gender and voice quality labels. Male/female support depends on the voices
  installed on the machine.
- Slow / Normal / Fast must affect the audio. With Sync Cursor ON the cursor
  also follows that pace. The macOS version uses SSML prosody rates of 80% / 125%
  / 160% per column (or per natural sentence when Sync Cursor is OFF).
- All speech is local system speech. No network, no paid/cloud TTS, and no
  external service.
- The interface can be switched at runtime between Traditional Chinese and
  English.
- Appearance can be switched at runtime between Light and Dark.
- Sync Cursor can be switched at runtime; it defaults to ON.
- The app starts in **Chinese interface + Dark appearance**, with Sync Cursor ON.
- Settings are per session; nothing is persisted. There is **no save/load**.
- The window title switches with the interface language.

### Future microphone work

Microphone recording is not implemented. The macOS bundle contains
`NSMicrophoneUsageDescription` for future work. A Windows port should use the
Windows microphone privacy model when that feature is added; it must not import
macOS-specific permission files.

## 2. Current implementation and current blockers

### Already portable

- The UI is [rust-glass](https://github.com/MasterKPG/rust-glass), which its
  README lists as tested on Windows with Vulkan and DirectX 12. Its accessibility
  support is tested with Windows UI Automation.
- `pinyin_pro` (Pinyin/context), `character_converter`
  (Traditional→Simplified), the tokenizer, table layout, cursor state machine,
  and all UI controls are Rust and platform-neutral.
- Win32 window theme switching via `winit` is cross-platform.

### macOS-specific today

- `src/speech.rs` uses `avspeechsynthesizer-rs` (AVSpeechSynthesizer plus the
  crate's Swift bridge). It configures `AVSpeechUtterance`, SSML prosody,
  voices, and delegate callbacks.
- `Cargo.toml` declares `avspeechsynthesizer-rs` for every target.
- `scripts/make-app.sh` builds a `.app` bundle with `Info.plist`,
  `assets/AppIcon.icns`, and an ad-hoc `codesign`.
- The app bundle path and macOS `Info.plist` keys;
  `NSMicrophoneUsageDescription`; `.icns` icon.

A Windows build currently fails because the macOS speech crate and Swift bridge
are compiled unconditionally and because no Windows speech backend exists. The
UI/parsing code does not need to be rewritten.

## 3. Recommended porting architecture

### 3.1 Make the speech API platform-neutral

The application logic drives either one column at a time (Sync Cursor ON) or one
natural sentence (Sync Cursor OFF). Move all platform-specific types behind
`SpeechEngine`.

Current relevant types in `src/speech.rs`:

- `VoiceChoice` currently contains a macOS `SpeechSynthesisVoice`.
- `SpeechEngine::{new, voices, default_voice_index, install_handler,
  drain_notices, stop, speak_ssml}`.
- `SpeechNotice::Finished { pitch }`; the app uses the same value as the current
  utterance ID.
- `single_ssml(text, prosody_rate)`; the app currently constructs SSML.
- `sentence_ssml(tokens, punctuation, prosody_rate)`; the natural whole-sentence
  SSML used when Sync Cursor is OFF.
- `utterance_pitch(generation)`; the app uses it to distinguish playback events.

Recommended public shape (you can rename it, but keep the behavior):

- `SpeechEngine` should expose:
  - voice enumeration/default selection;
  - `speak_column(text, speed, voice_id, utterance_id, language)` or equivalent;
  - stop;
  - one finish notification per utterance.
- `VoiceChoice` should contain plain metadata (`id`, display labels, language,
  name, gender, quality, etc.) and an opaque backend handle or ID. The UI must
  not depend on `SpeechSynthesisVoice`.
- Move SSML/prosody construction into the macOS backend. The Windows backend can
  use SAPI/WinRT rate or SSML, but the app should pass a shared
  `SpeechSpeed::{Slow, Normal, Fast}` rather than a raw SSML string.
- Keep the app's `Playback`/`ColumnSequence`/`take_next_column` state machine.
  It implements "set cursor → speak column → wait for finish → advance" for Sync
  Cursor ON. The Sync Cursor OFF path uses one utterance with no cursor movement.
- Keep `SpeechNotice::Finished` (or rename to `UtteranceFinished`) as the only
  signal the app needs. The current cursor does not use word/bookmark markers,
  so the Windows backend does not need to reproduce them.

### 3.2 Split speech by platform

Suggested layout:

```text
src/speech/
  mod.rs        # platform-neutral API, notices, labels, re-exports
  macos.rs      # current AVSpeechSynthesizer implementation
  windows.rs    # new Windows implementation
```

Use `#[cfg(target_os = "macos")]` and `#[cfg(target_os = "windows")]` for the
platform modules and for target-specific dependencies. Keep the macOS code
building on macOS.

### 3.3 Windows speech backend

Use a local Windows TTS API. Two reasonable choices:

- **SAPI (`ISpVoice`)** — desktop speech, voice tokens, rate, SSML, completion
  events, and COM. This is a natural match for the existing per-column finish
  event.
- **WinRT `Windows.Media.SpeechSynthesis.SpeechSynthesizer`** — modern Windows
  speech, voice enumeration, `SpeakTextAsync`/`SpeakSsmlAsync`, and audio
  playback. Requires Windows 10/11 and async handling.

Whichever is chosen, it must provide:

- Enumerated voices filtered by culture `zh-CN` / `zh-TW`.
- A default selection equivalent to the macOS default (prefer a Mainland
  Chinese standard voice).
- The Sync Cursor switch behavior: ON = per-column sequence; OFF = natural
  whole-sentence utterance with a stationary cursor.
- Voice labels with name, locale, gender/quality when available; unknown gender
  can be `Unspecified`.
- One-utterance-per-column speech with the selected voice (Sync Cursor ON).
- One natural whole-sentence utterance with the selected voice (Sync Cursor OFF).
- A reliable finish notification after each utterance.
- Stop/cancel that produces no stale finish events for a previous playback.
- Speed mapping for Slow / Normal / Fast. SAPI `ISpVoice::SetRate` (−10..10) or
  SSML prosody are both acceptable, but the effective duration must change.
- Local-only synthesis, no network.
- Chinese error messages matching the app's language handling.

Avoid the macOS `SpeechSynthesisVoice` type and avoid hard-coding voice names:
installed voice names vary by Windows version and installed language packs.

### 3.4 Cargo dependencies

Gate the speech dependencies by target, for example:

```toml
[target.'cfg(target_os = "macos")'.dependencies]
avspeechsynthesizer-rs = "0.5.0"

[target.'cfg(target_os = "windows")'.dependencies]
# choose SAPI or WinRT features for the Windows speech backend
windows = { version = "...", features = ["..."] }
```

The exact `windows` features depend on the chosen API (COM/SAPI or WinRT speech
and audio). Pin a version, let Cargo update `Cargo.lock`, and verify it compiles
on Windows. Keep `character_converter`, `pinyin_pro`, and `rust-glass` as common
dependencies.

### 3.5 Packaging

- Do not use `.app`, `Info.plist`, `codesign`, `.icns`, or `make-app.sh` on
  Windows.
- `cargo build --release` produces `target\release\LearningMandarin.exe`.
- Add a Windows build script (for example `scripts/build-windows.ps1` or `.bat`)
  if you want a one-command build.
- A distributable build can be a standalone `.exe` plus optional installer
  (Inno Setup, WiX Toolset, or MSIX). Keep the installer optional for
  development.
- Use a Windows `.ico` icon and a Windows application manifest (DPI awareness,
  supported OS) if desired; embed or include them through a Windows build step.
- The future microphone feature should use Windows privacy/capability settings,
  not macOS `Info.plist` keys.

## 4. Windows build instructions

### Current status

**These commands are for after the port is implemented.** On the current source,
`cargo check` on Windows will fail at the macOS speech dependency. Do not try to
“fix” that by deleting speech; implement the backend first.

### Prerequisites

- Windows 10 or 11, 64-bit, with working Vulkan or DirectX 12 graphics drivers.
- Rust stable with the MSVC toolchain (install through `rustup`).
- Visual Studio Build Tools with **Desktop development with C++** and the
  Windows 10/11 SDK.
- At least one installed Mandarin speech voice (`zh-CN` or `zh-TW`).
- Optional, for installers: Inno Setup, WiX Toolset, or MSIX tooling.

### Install Chinese speech voices

Voice names vary. A typical Windows 10/11 setup is:

1. **Settings → Time & Language → Language & region**.
2. Add **Chinese (Simplified)** and/or **Chinese (Traditional)**.
3. Install the language pack and its speech component.
4. **Settings → Time & Language → Speech → Manage voices** and confirm a Chinese
   voice is installed.
5. Reload the app; the Windows backend should enumerate the available voices.

The backend should filter by language and show whatever is installed rather than
assuming a particular voice name.

A quick SAPI diagnostic from PowerShell is:

```powershell
Add-Type -AssemblyName System.Speech
$synth = New-Object System.Speech.Synthesis.SpeechSynthesizer
$synth.GetInstalledVoices() | ForEach-Object {
    $v = $_.VoiceInfo
    "{0} - {1} - {2}" -f $v.Name, $v.Culture, $v.Gender
}
```

WinRT voices are not always identical to the legacy SAPI desktop voice list, so
the backend's own voice-enumeration test is the source of truth.

### Build and run

From the repository root on Windows:

```powershell
rustup show
cargo test
cargo run --release
cargo build --release
```

The executable is:

```text
target\release\LearningMandarin.exe
```

If anyone added a Windows build script, use that instead of raw Cargo commands.
The current macOS-only `scripts/make-app.sh` is not a Windows build script.

### Cross-compiling from macOS

Native Windows builds are recommended. Cross-compilation is possible with a
Windows target and the MSVC linker/support libraries, or with a tool such as
`cargo-xwin`, but it is not a substitute for testing on Windows. In particular,
the Windows speech backend, installed voices, and audio playback must be tested
on Windows (or a suitable Windows environment). Do not claim it works from a
cross-compiled binary alone.

### Tests and voice availability

The current test suite constructs `ToneTableApp` / `SpeechEngine` in several
tests. `SpeechEngine::new` requires at least one available Mandarin voice. On a
fresh Windows machine with no Chinese voice installed, those tests can fail even
though the code compiles. Either:

- install a Chinese voice before running the tests, or
- make `SpeechEngine::new` / the tests gracefully skip or report a clear
  "no Mandarin voice installed" result.

The macOS suite should continue to pass after refactoring.

## 5. Testing on Windows

At minimum, verify:

- `cargo test` passes.
- `cargo build --release` succeeds and produces `LearningMandarin.exe`.
- The app launches without a macOS/Swift dependency and starts with the Chinese
  interface in Dark mode.
- Paste Chinese, mixed Chinese/English, and punctuation-only/mixed punctuation.
- Punctuation appears in gaps and never consumes columns; leading/trailing
  punctuation is visible.
- Chinese spaces disappear; English spaces and punctuation separate words.
- Pinyin and tone contours appear for Chinese; English words have no Pinyin/tone.
- New input resets the cursor to the first column.
- Clicking a column speaks it and leaves the cursor there.
- Play sentence with **Sync Cursor ON** starts at the cursor's sentence, moves the
  cursor **only after** each column finishes, stops at the sentence end, and
  restores the previous cursor.
- Play sentence with **Sync Cursor OFF** speaks one natural utterance, leaves the
  cursor stationary, and still honors Slow / Normal / Fast.
- Sync Cursor defaults to ON and can be switched at runtime.
- Slow / Normal / Fast measurably change the duration; with Sync Cursor ON the
  cursor pace changes too.
- Stop cancels current speech; with Sync Cursor ON it restores the pre-sentence
  cursor, and with it OFF the cursor stays put.
- Double-click selects a column and plays its sentence; the cursor returns to the
  clicked column with Sync Cursor ON and stays there with it OFF.
- Voice enumeration works for `zh-CN`/`zh-TW`; labels and gender are reasonable.
- Language, appearance, and Sync Cursor switches work; settings are not persisted.
- The table does not scroll or shift during playback; status changes do not move
  the table.
- No network calls, no save/load files, no macOS `Info.plist` dependency.

## 6. Files to touch for the port

- `Cargo.toml` — target-specific speech dependencies.
- `src/speech.rs` → likely `src/speech/mod.rs` + `macos.rs` + `windows.rs`.
- `src/lib.rs` — update speech imports/calls; keep the cursor and playback state
  machine unchanged.
- New Windows build script under `scripts/` (suggested, not present).
- Windows icon/manifest/installer assets (optional).
- `WINDOWS.md` and `AGENTS.md` — update the status once Windows is tested.

Do **not** delete the macOS implementation. Both platforms must keep building.

## 7. Agent checklist

1. Read `AGENTS.md`, `README.md`, and this file.
2. Check the current speech API and the app's `Playback`/`ColumnSequence` flow.
3. Refactor speech to platform-neutral types; support per-column sequence and
   natural whole-sentence utterance, keeping finished events.
4. Implement the Windows backend; do not use Swift/macOS APIs.
5. Gate `avspeechsynthesizer-rs` to macOS and add the Windows dependencies.
6. Add a Windows build path; do not use `make-app.sh` on Windows.
7. Run the Windows tests and manual checklist.
8. Keep the macOS build working.
9. Update `README.md`, `WINDOWS.md`, and `AGENTS.md` to reflect actual supported
   platforms; do not claim support earlier than the tested result.
