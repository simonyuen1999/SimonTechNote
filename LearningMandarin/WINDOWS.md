# Windows port and build guide

> **Current status:** macOS and Windows are implemented from one Rust-Glass
> application. Windows speech uses the local Windows Speech API (SAPI) through
> `ISpVoice`; macOS keeps `AVSpeechSynthesizer`.
>
> On Windows the default tests, release build, packaging script, real-SAPI speech
> tests and headless Rust-Glass render pass. A person should still run through the
> interactive desktop checklist in section 5 for release QA and after future UI
> changes. Do not assume a change is safe merely because unit tests pass.

## 1. Product requirements

These are the behaviours both platform implementations preserve.

### Input and parsing

- The input is one Chinese/English passage, limited to **120 Unicode characters**,
  counting punctuation and spaces. Input over the limit is truncated and a status
  message is shown.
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
- `.`, `。`, `?`, `!` and the full-width `？`/`！` end a sentence. Other punctuation
  does not.
- English punctuation and spaces separate words; for example, `Hello, world!` has
  columns `Hello` and `world`, with `,` and `!` in gaps.
- English words have **no Pinyin and no tone**. The whole word is the column.

### Table layout

- There are **12 columns per table**, with unused columns left blank.
- With at most 120 columns this gives at most **10 tables**. Tables do not start
  a new row at sentence boundaries; they fill continuously.
- Each Chinese column shows, top to bottom:
  1. Pinyin with tone mark (for example `jīn`)
  2. the Chinese character (`今`)
  3. a tone contour: flat, rising, dipping, falling, or a dot for neutral tone
- Pinyin, character and contour use the tone colour: first red, second orange,
  third green, fourth blue, neutral gray. English words use the normal foreground.
- Tables have an increased inter-column gap. Punctuation never takes a column.
- The table stays geometrically stable while audio plays. There is no automatic
  scrolling. The status line always keeps its height.

### Cursor and sentence playback

- There is always a highlighted cursor when there is at least one column. New
  input or Clear resets it to the first column; Clear removes it.
- Clicking a column selects it immediately and plays that column. After that sound
  finishes, the cursor remains on the column.
- **Sync Cursor ON** (the default):
  1. Remember the pre-sentence cursor.
  2. Move to the sentence's first column.
  3. Set the cursor before speaking the column.
  4. Wait for that column's utterance to finish, then move to the next column.
  5. Repeat through the sentence-ending punctuation, or the end of input.
  6. Restore the remembered cursor.
- **Sync Cursor OFF:** speak the whole sentence as **one natural utterance**; the
  cursor does not move. Slow/Normal/Fast still changes the audio speed.
- **Play sentence** plays the sentence containing the cursor. Double-click selects
  a column and plays its sentence. With Sync Cursor ON the cursor returns to the
  clicked column afterward; with it OFF it stays there.
- **Stop** cancels a pending click and active speech. Stopping a synced sentence
  restores its pre-sentence cursor; stopping a single word leaves the cursor on
  that word.
- The table and scroll position do not change during playback, and no timer is
  used to guess cursor progress. Cursor advances only after a real finished event.

### Speed, voices, language and appearance

- Slow, Normal and Fast must measurably change utterance duration. With Sync
  Cursor ON, the cursor follows that same pace. macOS uses SSML prosody rates
  80% / 125% / 160%; Windows maps the three choices to SAPI voice rates.
- The Voice menu lists available Mandarin voices (`zh-CN` and `zh-TW`), with
  locale and gender labels where the platform provides them. Default preference
  is a Mainland Chinese standard voice. Male/female availability depends on the
  voices installed on the machine.
- All speech is local system speech. No network, paid/cloud TTS, or external
  service is used.
- The interface switches at runtime between Traditional Chinese and English.
  Appearance switches at runtime between Light and Dark. Sync Cursor switches at
  runtime and starts ON.
- The app starts in **Chinese interface + Dark appearance**, with Sync Cursor ON.
  Settings are per session and are not persisted. There is no save/load.

### Future microphone work

Microphone recording is not implemented. Future Windows work must use the Windows
microphone privacy model and capabilities; it must not depend on the macOS
`NSMicrophoneUsageDescription` key or `Info.plist`.

## 2. Implemented architecture

### One application, one shared speech API

The Rust-Glass GUI, table layout, tokenizer, Pinyin, translations, cursor state
machine, `Playback` and `ColumnSequence` are shared code. The application calls
the same speech API on both platforms:

- `SpeechEngine::speak_column(...)` for one character or English word;
- `SpeechEngine::speak_sentence(...)` for Sync Cursor OFF natural playback;
- `SpeechSpeed::{Slow, Normal, Fast}` rather than platform SSML;
- `VoiceChoice` plain metadata and a backend handle;
- `UtteranceId` and `SpeechNotice::Finished { utterance }`;
- `stop`, `drain_notices`, voice enumeration and default selection.

`src/speech/mod.rs` owns this shared API, voice labels, the notice queue and
natural-sentence text assembly. There is one copy of the application logic.
Only the speech adapter is platform-specific:

```text
src/
  lib.rs                 shared Rust-Glass GUI, table and cursor/playback logic
  pinyin.rs              shared tokenizer, Pinyin, punctuation and sentences
  i18n.rs                shared interface text
  speech/
    mod.rs               shared speech API, labels, notices, natural text
    macos.rs             AVSpeechSynthesizer adapter and macOS SSML
    windows.rs           SAPI adapter
```

`#[cfg(target_os = "macos")]` and `#[cfg(target_os = "windows")]` select exactly
one backend at compile time. The GUI does not depend on either platform's speech
types.

### macOS backend

`src/speech/macos.rs` keeps the previous Apple implementation: voice enumeration
and macOS ordering, SSML prosody rates `80%`/`125%`/`160%`, `SpeechSynthesizer`
events, the tiny pitch multiplier as an utterance id, and Stop via
`AVSpeechBoundary::Immediate`. The macOS backend wraps the shared natural-sentence
text into SSML.

### Windows SAPI backend

`src/speech/windows.rs` uses COM and `ISpVoice`:

- COM is initialised as a single-threaded apartment for the lifetime of the voice.
- `SpObjectTokenCategory` with `SPCAT_VOICES` enumerates desktop SAPI voices.
  Attributes are read from each token's `Attributes` key. Only `zh-CN`/`zh-TW`
  tokens are kept; `zh-HK` is not part of the current contract. The desktop
  voice list is separate from the WinRT/OneCore list.
- The first Mainland Chinese voice is the default after deterministic sorting;
  if none exists, the first available Mandarin voice is used.
- `ISpVoice::SetVoice` selects the voice. `SetRate(-3)`, `SetRate(0)`,
  `SetRate(3)` implement Slow, Normal and Fast.
- `ISpVoice::Speak` is called with `SPF_ASYNC | SPF_IS_NOT_XML |
  SPF_PURGEBEFORESPEAK`. Each column is a separate call. Sync Cursor OFF sends
  the complete natural sentence in one call.
- `SetInterest` subscribes to `SPEI_END_INPUT_STREAM`. A small COM
  `ISpNotifySink` wakes the Rust-Glass window through its `Waker`.
  `drain_notices` reads SAPI's queued events on the UI thread and emits a
  finished notice only when the event's stream number matches the active
  utterance. Old stream numbers are ignored.
- Stop sets the active utterance inactive and calls `Speak` with a null string
  and `SPF_ASYNC | SPF_PURGEBEFORESPEAK`. A late EndStream for the cancelled
  stream cannot produce a finished notice.
- Errors use the same interface-language error prefixes as the macOS backend.

SAPI playback and a real audio output device are required. SAPI voices may be
absent or may differ from the OneCore voices shown in another settings page.
The backend's enumeration is the source of truth.

### Cargo target selection

The common dependencies are `character_converter`, `pinyin_pro` and
`rust-glass`. The target-specific speech dependencies are:

```toml
[target.'cfg(target_os = "macos")'.dependencies]
avspeechsynthesizer-rs = "0.5.0"

[target.'cfg(target_os = "windows")'.dependencies]
windows = { version = "0.62.2", features = [
    "Win32_Foundation",
    "Win32_Media_Speech",
    "Win32_System_Com",
] }
windows-core = "0.62.2"
```

`windows-core` is a direct Windows-only dependency because the COM
`#[implement(ISpNotifySink)]` expansion refers to `windows_core`. Cargo chooses
the target section automatically; there is one manifest and one set of Cargo
commands.

### Packaging

`cargo build --release` produces `target\release\LearningMandarin.exe`.
`scripts/build-windows.ps1` runs that same Cargo build and copies the executable to
`dist\LearningMandarin-windows\LearningMandarin.exe`. It also repairs inherited Low
mandatory-integrity labels on `target`, `target\release`, the package directory and
the executables when the project was created in a Low-integrity automated workspace.
The repaired directories let later Cargo relinks inherit Medium integrity, so both
`cargo run --release --locked` and the packaged executable can use SAPI audio.
`scripts/make-app.sh`,
`Info.plist`, codesigning and `.icns` remain macOS-only and are never required on
Windows. A Windows `.ico`, manifest or installer is optional future packaging work.

## 3. Files for the port

- `Cargo.toml`, `Cargo.lock` — target-gated speech dependencies.
- `src/speech/mod.rs` — shared speech API and labels.
- `src/speech/macos.rs` — existing Apple speech code behind the shared API.
- `src/speech/windows.rs` — SAPI backend, voice metadata and finish events.
- `src/lib.rs` — shared playback calls updated to the speech API; UI/table code kept.
- `examples/tts_loop.rs` — platform-neutral speech-finished event diagnostic.
- `scripts/build-windows.ps1` — Windows release build and local package folder.
- `README.md`, `WINDOWS.md`, `AGENTS.md` — current platform status and instructions.

Do not remove the macOS backend, `make-app.sh` or `Info.plist`.

## 4. Windows build instructions

### Prerequisites

- 64-bit Windows 10 or 11 with working Vulkan or DirectX 12 graphics drivers.
- Rust stable with the MSVC toolchain (`rustup`; Rust 1.90 or later).
- Visual Studio Build Tools with **Desktop development with C++** and the
  Windows 10/11 SDK.
- At least one installed Mandarin SAPI desktop voice (`zh-CN` or `zh-TW`) that is
  usable in the signed-in user's normal desktop session.

Install a voice through **Settings → Time & language → Language & region**:
add Chinese (Simplified/Traditional), install its language and speech components,
then confirm the voice under **Speech → Manage voices**. Reload the app after
installing voices. A quick SAPI diagnostic in PowerShell is:

```powershell
Add-Type -AssemblyName System.Speech
$synth = New-Object System.Speech.Synthesis.SpeechSynthesizer
$synth.GetInstalledVoices() | ForEach-Object {
    $v = $_.VoiceInfo
    "{0} - {1} - {2}" -f $v.Name, $v.Culture, $v.Gender
}
```

If `System.Speech` fails on a machine, SAPI COM can still be checked with
`New-Object -ComObject SAPI.SpVoice` and `GetVoices()`. The app's own SAPI
enumeration is authoritative for its Voice menu.

### Build, run and package

From the repository root in PowerShell on Windows:

```powershell
rustup show
cargo run --release
cargo test
cargo build --release
powershell -ExecutionPolicy Bypass -File .\scripts\build-windows.ps1
```

Outputs:

```text
target\release\LearningMandarin.exe
dist\LearningMandarin-windows\LearningMandarin.exe
```

`scripts/build-windows.ps1` is the Windows packaging path. It does not replace
Cargo or create a second project.

### Automated and real-speech tests

The ordinary suite runs on Windows without playing audio:

```powershell
cargo test --locked
```

The tests that actually play through SAPI are marked ignored so CI or a machine
without speakers is not blocked. They require an audible desktop, a Mandarin voice,
and normal-integrity audio access:

```powershell
cargo test --locked -- --ignored --test-threads=1 --nocapture
```

They are serialized with a test-only speaker lock and cover:

- real natural-sentence synthesis at Slow, Normal and Fast, asserting the measured
  durations are distinct;
- Stop leaving no finished notice for the cancelled utterance;
- real-time Sync Cursor ON advancing after each column's actual finish event and
  restoring the previous cursor;
- Sync Cursor OFF playing one natural utterance while the cursor stays put;
- stopping a synced sentence restoring its pre-sentence cursor;
- an English word spoken as a column.

On the Windows test machine with Microsoft Huihui Desktop, the natural-sentence
test measured approximately 7.0 s Slow, 4.9 s Normal and 3.6 s Fast. Exact times
depend on the installed voice and machine.

Useful diagnostics:

```powershell
cargo run --locked --example tts_loop
cargo run --locked --example preview -- "今天，我跟朋友出去玩。Hello, world!" target\preview.ppm 1180 860 zh dark
```

`tts_loop` opens a small visible probe window, speaks one column and closes when
the finished event reaches the rust-glass event loop. `preview` renders the table
headlessly without needing a visible desktop.

### Integrity-level note for automated environments

Some automation sandboxes launch executables copied from the workspace at **Low**
mandatory integrity. Such processes can enumerate SAPI voices but Windows hides
audio outputs from them, so `Speak` fails with `SPERR_NOT_FOUND`
(`0x8004503A`). This is not a missing-voice error. Run the app from a normal
desktop session or use a normal-integrity copy when doing real audio checks.
`scripts/build-windows.ps1` detects a Low-labelled release or packaged executable,
grants the signed-in user control of that artifact, and resets its label to Medium.
It also gives the `target`, `target\release` and package directories an inheritable
Medium label. A freshly linked `target\release\LearningMandarin.exe` from
`cargo run --release --locked` can therefore run at Medium as well; the label, not
the executable contents, is the difference.
`cargo test` does not play audio; the real-speech tests need that same normal
integrity. If `target` is deleted or recreated in a Low-labelled workspace, rerun
`scripts/build-windows.ps1` once to restore the inheritable Medium label.

## 5. Testing on Windows

Run these checks for release QA and after UI/audio changes:

- `cargo test --locked` passes.
- `cargo test --locked -- --ignored --test-threads=1 --nocapture` passes in an
  audible desktop session with a Mandarin voice.
- `cargo build --release` and `scripts/build-windows.ps1` produce the executable.
- The app launches without Swift or Apple frameworks and starts in Chinese/Dark
  with Sync Cursor ON.
- Paste Chinese, mixed Chinese/English, and punctuation-only/mixed punctuation.
- Punctuation appears in gaps, including leading/trailing punctuation; Chinese
  spaces disappear; English words remain whole columns without Pinyin/tone.
- New input resets the cursor to the first column. A single click selects and
  speaks the column, then leaves the cursor there.
- Play sentence with Sync Cursor ON starts at the cursor's sentence, moves cursor
  only after each column finishes, stops at the sentence end, and restores the
  previous cursor. No timer advances the cursor.
- Play sentence with Sync Cursor OFF speaks one natural utterance; the cursor
  stays put and all three speeds still change the audio.
- Stop cancels current speech, restores the synced pre-sentence cursor, and leaves
  a single word's cursor where it is.
- Double-click plays the clicked column's sentence; with Sync Cursor ON it returns
  to the clicked column, and with OFF it stays there.
- Voice enumeration lists only available `zh-CN`/`zh-TW` voices with sensible
  labels; every listed voice and Slow/Normal/Fast can be tried.
- Language, appearance and Sync Cursor switches work at runtime, the window title
  and theme follow, and settings reset on relaunch.
- The table never scrolls or shifts during playback, and status changes do not
  shift the table. The last table keeps its unused twelve-column grid.
- No network, save/load files or Apple `Info.plist` are used.

Automated coverage during the port included the shared unit suite, the three real
SAPI speech tests, the window-loop waker probe and a headless Rust-Glass render
showing the Chinese fonts, Pinyin, English word columns, punctuation gaps, voice
label, Dark default and Sync Cursor ON.
