# Build, Package, Deploy and Run

This guide covers the two supported build targets from the same source tree:

- **Windows:** Rust-Glass GUI with local Windows SAPI speech.
- **macOS:** Rust-Glass GUI with local `AVSpeechSynthesizer` speech.

The build OS selects the speech backend and its Cargo dependencies at compile time.
There is no single binary that runs on both operating systems. Build a Windows
package on Windows for other Windows PCs, and build a macOS package on macOS for
other Macs. A package built for one OS cannot be copied to the other OS and run.

All commands below start in the repository root, the directory containing
`Cargo.toml`.

## 1. Outputs at a glance

| | Windows | macOS |
|---|---|---|
| Build OS | 64-bit Windows 10/11 | macOS 14 or later |
| Package command | `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-windows.ps1` | `./scripts/make-app.sh` |
| Release binary | `target\release\LearningMandarin.exe` | `target/release/LearningMandarin` |
| Packaged output | `dist\LearningMandarin-windows\LearningMandarin.exe` | `dist/LearningMandarin.app` |
| Deploy to | another 64-bit Windows PC with the same CPU architecture | another Mac with macOS 14+ and the same CPU architecture |
| Runtime files to copy | `LearningMandarin.exe` | the complete `LearningMandarin.app` bundle |
| Launch after deployment | `& 'C:\path\to\LearningMandarin.exe'` | `open '/path/to/LearningMandarin.app'` |

`target/` and `dist/` are generated and ignored by Git. The Rust-Glass UI framework
and the Pinyin/conversion crates are compiled into the binary; they are not separate
programs to install.

## 2. Windows

### 2.1 Build-machine requirements

- 64-bit Windows 10 or 11 with working DirectX 12 or Vulkan graphics drivers.
- Rust stable using the MSVC toolchain, Rust 1.90 or later. Check with
  `rustup show active-toolchain`; the verified toolchain is
  `x86_64-pc-windows-msvc`.
- Visual Studio 2022 Build Tools with the **Desktop development with C++**
  workload and a Windows 11 SDK.
- Windows PowerShell 5.1 or PowerShell 7 for the commands and packaging script.
- At least one installed **SAPI desktop** Mandarin voice (`zh-CN` or `zh-TW`) to
  use speech or run the real-speech tests. Microsoft Huihui Desktop (`zh-CN`) was
  used for verification. Microsoft Tracy Desktop is `zh-HK` and is outside the
  app's current voice filter.
- An internet connection on the first Cargo build so Cargo can fetch the crates
  pinned in `Cargo.lock`. A normal user who only receives the packaged executable
  does not need Rust, Cargo, Visual Studio or the source tree.

Chinese text, Pinyin and punctuation use the fonts already installed by Windows
(for example Microsoft YaHei and SimSun). No font or Rust-Glass package needs to be
downloaded separately.

### 2.2 Windows-only components

`Cargo.toml` selects these only when building on Windows:

- `windows` 0.62.2 with `Win32_Foundation`, `Win32_Media_Speech` and
  `Win32_System_Com`;
- `windows-core` 0.62.2 for the COM `ISpNotifySink` implementation.

The Apple speech crate and Swift bridge are not compiled on Windows. SAPI is part
of Windows, so no separate SAPI SDK download is required.

### 2.3 Build and test commands

From the repository root in PowerShell:

```powershell
rustup show
cargo build --release --locked
cargo test --locked
```

The release build produces:

```text
target\release\LearningMandarin.exe
```

The ordinary tests do not play audio. To run the tests that use the real local
SAPI voice, use an audible normal desktop session and a Mandarin voice:

```powershell
cargo test --locked -- --ignored --test-threads=1 --nocapture
```

These real-speech tests synthesize natural sentences at Slow, Normal and Fast,
check Stop, exercise Sync Cursor column-by-column completion and restoration,
check the stationary cursor for natural playback, and speak an English word.

### 2.4 Package for Windows

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-windows.ps1
```

The script does the following:

1. Runs `cargo build --release --locked`.
2. Checks that `target\release\LearningMandarin.exe` exists.
3. Recreates `dist\LearningMandarin-windows`.
4. Copies the executable to `dist\LearningMandarin-windows\LearningMandarin.exe`.
5. If the workspace or an executable has inherited a **Low** Windows mandatory
   integrity label, gives the `target`, `target\release` and package directories an
   inheritable normal **Medium** integrity label and resets the executables. This
   is necessary because Windows hides SAPI audio outputs from a Low-integrity
   process. After this repair, both `cargo run --release --locked` (which launches
   `target\release\LearningMandarin.exe`) and the packaged copy use Medium
   integrity, and later Cargo relinks inherit Medium from `target\release`.

The package contents are:

```text
dist/
  LearningMandarin-windows/
    LearningMandarin.exe
```

`LearningMandarin.exe` is the only application file to distribute for Windows.
There are no bundled voice, font, icon, configuration or save-data files.

### 2.5 Required components on another Windows PC

The target PC does not need Rust, Cargo, Visual Studio, the source tree or this
repository. It does need:

- 64-bit Windows 10/11 matching the executable architecture (the standard build
  here is x64; an ARM64 run is not verified by this project).
- Working DirectX 12 or Vulkan graphics drivers.
- At least one local SAPI desktop Mandarin voice (`zh-CN` or `zh-TW`). Install it
  through **Settings → Time & language → Language & region** by adding Chinese
  (Simplified/Traditional) with its speech components, then confirm it under
  **Speech → Manage voices**.
- Installed Chinese fonts and the standard Windows speech components, which are
  included with Windows. The app uses SAPI locally and makes no network speech
  request.
- The Microsoft Visual C++ runtime used by Rust MSVC binaries. The executable
  imports `VCRUNTIME140.dll` and the Universal C Runtime; these are normally
  present, but if Windows reports that `VCRUNTIME140.dll` is missing, install the
  Microsoft Visual C++ Redistributable 2015–2022 for x64.

To check the voices visible to SAPI from PowerShell on the target PC:

```powershell
$voice = New-Object -ComObject SAPI.SpVoice
$tokens = $voice.GetVoices()
for ($i = 0; $i -lt $tokens.Count; $i++) {
    $tokens.Item($i).GetDescription()
}
```

Only Chinese Simplified (`zh-CN`) and Chinese Traditional (`zh-TW`) voices appear
in the app's Voice menu; the Windows display language and other voices do not
change that filter.

### 2.6 Deploy to another Windows PC

1. On the Windows build PC, run the packaging command in section 2.4.
2. Copy the complete `dist\LearningMandarin-windows\` folder, or just its
   `LearningMandarin.exe`, to the target PC. For example, copy it to:

   ```text
   C:\Users\<user>\Apps\LearningMandarin\LearningMandarin.exe
   ```

   Copying or zipping the folder does not require any other file from the
   repository. Put the executable in a local folder where the user can run it;
   running from a network share or restricted sandbox is not recommended.
3. Install a Mandarin voice and the Visual C++ runtime on the target PC if they
   are missing (section 2.5).
4. Start the app from File Explorer, or from PowerShell:

   ```powershell
   & 'C:\Users\<user>\Apps\LearningMandarin\LearningMandarin.exe'
   ```

   From the repository root, the packaged copy can be launched with:

   ```powershell
   & '.\dist\LearningMandarin-windows\LearningMandarin.exe'
   ```

The package is not code-signed. When transferred through a browser or email,
Windows SmartScreen or a "downloaded file" prompt may appear; run only a package
you built or trust. For wider distribution, sign the executable with an
Authenticode certificate.

If `Speech failed to start: 0x8004503A` appears, Windows cannot reach a SAPI audio
output. First launch from a normal desktop session, not a Low-integrity sandbox or
automated workspace, and make sure the packaged executable was built with
`scripts/build-windows.ps1`. Running the packaging script once repairs both
`target\release\LearningMandarin.exe` (used by `cargo run --release --locked`) and
the packaged executable; the two files can otherwise differ only because they were
written at different times or inherited different integrity labels. To inspect the
label of the Cargo-run executable:

```powershell
icacls '.\target\release\LearningMandarin.exe' | Select-String 'Mandatory Label'
```

It should be at Medium integrity (or have no Low label). Then check that a Mandarin
voice is installed.

## 3. macOS

### 3.1 Build-machine requirements

- macOS 14 or later. The original build machine was an Apple Silicon (M1) Mac.
- Rust stable, Rust 1.90 or later.
- Xcode Command Line Tools (`xcode-select --install`), providing `swiftc`,
  `codesign` and `iconutil`. The Apple speech crate builds a Swift bridge against
  AVFAudio/AudioToolbox/Foundation at build time.
- Python 3 with Pillow only if `assets/AppIcon.icns` is absent and the packaging
  script has to regenerate it. `assets/AppIcon.icns` is generated and ignored by
  Git; a clean clone therefore normally needs Python 3 + Pillow for packaging.
- At least one installed Mandarin Chinese voice with language `zh-CN` or `zh-TW`.
  Install voices through **System Settings → Accessibility → Spoken Content →
  System Voice → Manage Voices**. Relaunch the app after installing one.
- An internet connection on the first Cargo build for the pinned crates.

The macOS target Mac does not need Rust, Cargo, Xcode Command Line Tools, Python or
the repository. It needs the bundled app, the system speech voices and the
standard macOS fonts and speech frameworks.

### 3.2 macOS-only components

`Cargo.toml` selects these only when building on macOS:

- `avspeechsynthesizer-rs` 0.5.0, which builds the AVSpeechSynthesizer Swift
  bridge and links AVFAudio, AudioToolbox and Foundation.

The Windows/SAPI crates are not compiled on macOS. `rust-glass`, `pinyin_pro` and
`character_converter` are common dependencies compiled into the application.

### 3.3 Build and test commands

From the repository root in Terminal:

```bash
cargo build --release --locked
cargo test --locked
```

The release executable is:

```text
target/release/LearningMandarin
```

To run the development build directly:

```bash
cargo run --release --locked
```

The app opens with a Chinese interface, Dark appearance and Sync Cursor ON. The
tests construct `SpeechEngine`, so at least one installed Mandarin system voice is
required on the machine running `cargo test`. Test actual audio and cursor playback
once on the Mac by running the app; the Windows-only ignored real-speech tests are
not compiled on macOS.

### 3.4 Package for macOS

Make the script executable once if needed, then run:

```bash
chmod +x scripts/make-app.sh
./scripts/make-app.sh
```

The script does the following:

1. Regenerates `assets/AppIcon.icns` with `scripts/make_icon.py` if it is missing
   (requires Python 3 with Pillow and `iconutil`).
2. Runs `cargo build --release`.
3. Recreates `dist/LearningMandarin.app` and copies the executable, `Info.plist`
   and `assets/AppIcon.icns` into its bundle directories.
4. Ad-hoc signs the bundle when `codesign` is available.

The package layout is:

```text
dist/
  LearningMandarin.app/
    Contents/
      Info.plist
      MacOS/
        LearningMandarin
      Resources/
        AppIcon.icns
```

`codesign` also adds `Contents/_CodeSignature/`. Keep the complete `.app` folder
together. For deployment, copy the **whole** `LearningMandarin.app`, not just the
file inside `Contents/MacOS`. `Info.plist` defines the display name
`普通話聲調`, the executable name `LearningMandarin`, the bundle identifier and the
macOS 14 minimum version. No other source-tree files are needed at runtime.

The script produces a single-architecture bundle for the Mac that built it (the
verified machine is Apple Silicon). It does not create a Universal Binary. To
deploy to an Intel Mac, build with an x86_64 Rust toolchain on an Intel Mac or
configure a separate Universal build and test it before distribution.

### 3.5 Required components on another Mac

The target Mac does not need Xcode, Swift, Rust, Cargo, Python or this repository.
It does need:

- macOS 14 or later, with the same CPU architecture as the built bundle (or
  Rosetta 2 on Apple Silicon if running an x86_64 build; that combination is not
  verified here).
- At least one installed `zh-CN` or `zh-TW` system voice for speech, configured in
  System Settings as described in section 3.1. English words use the selected
  Mandarin voice.
- Working Metal graphics support and the Chinese fonts already included with
  macOS. The generated icon is included in the app bundle.
- No separate Swift runtime installation: the Swift runtime and the
  AVSpeechSynthesizer frameworks are part of macOS. The Swift bridge is statically
  linked into the app at build time.

### 3.6 Deploy to another Mac

1. On the Mac build machine, create the bundle with `./scripts/make-app.sh`.
2. Transfer the whole bundle. Using a zip avoids losing bundle permissions and
   structure:

   ```bash
   ditto -c -k --keepParent dist/LearningMandarin.app LearningMandarin-macOS.zip
   ```

   Copy `LearningMandarin-macOS.zip` to the target Mac, then extract it into the
   user's Applications folder (no administrator password required):

   ```bash
   mkdir -p "$HOME/Applications"
   ditto -x -k ~/Downloads/LearningMandarin-macOS.zip "$HOME/Applications"
   ```

   Or drag `LearningMandarin.app` into `/Applications` in Finder if an
   administrator is available.
3. On the target Mac, install a Mandarin voice if none is present (section 3.1).
4. Launch it from Finder or Terminal:

   ```bash
   open "$HOME/Applications/LearningMandarin.app"
   ```

   If copied to the system Applications folder:

   ```bash
   open "/Applications/LearningMandarin.app"
   ```

The current packaging script applies only an **ad-hoc signature**; it does not
sign with a Developer ID or notarize the app. A bundle copied from another Mac may
therefore trigger Gatekeeper's first-launch warning. For your own trusted build,
open it from Finder with Control-click → Open, or approve it in **System Settings
→ Privacy & Security**. For distribution to other users, sign with a Developer ID
Application certificate, notarize the app and staple the ticket before shipping.
Those distribution steps are not automated in this repository.

### 3.7 Run commands and paths

From the repository root after packaging:

```bash
open "dist/LearningMandarin.app"
```

To launch it in the foreground and see terminal diagnostics:

```bash
"dist/LearningMandarin.app/Contents/MacOS/LearningMandarin"
```

After copying it to Applications:

```bash
open "/Applications/LearningMandarin.app"
"/Applications/LearningMandarin.app/Contents/MacOS/LearningMandarin"
```

Or from the user's Applications folder:

```bash
open "$HOME/Applications/LearningMandarin.app"
```

The development binary, without a bundle, is run with `cargo run --release --locked`
or directly as `target/release/LearningMandarin`. A bare binary can start, but the
`.app` bundle is the package to deploy because it carries `Info.plist`, the icon
and the bundle signature.

## 4. Deploying to both operating systems

There is no cross-OS runtime package:

| Destination | Build on | Package to transfer |
|---|---|---|
| Another Windows 10/11 PC | Windows with the MSVC toolchain | `dist\LearningMandarin-windows\LearningMandarin.exe` |
| Another Mac with macOS 14+ | macOS with Xcode Command Line Tools | `dist/LearningMandarin.app` (complete bundle) |

To release both, check out the same commit on a Windows machine and on a Mac,
build each package with its own script, and publish both packages. Do not copy the
Windows `.exe` to a Mac or the `.app` to Windows; neither package contains the
other platform's speech backend.

## 5. Required modules quick reference

| Component | Windows build PC | Windows target PC | macOS build Mac | macOS target Mac |
|---|---|---|---|---|
| Rust/Cargo + `Cargo.lock` | Yes | No | Yes | No |
| C++ compiler + Windows SDK | Yes (VS Build Tools) | No | No | No |
| Xcode Command Line Tools / Swift | No | No | Yes | No |
| Python 3 + Pillow | No | No | Only if the `.icns` is missing | No |
| Rust-Glass / Pinyin crates | Fetched and compiled by Cargo | Compiled into `.exe` | Fetched and compiled by Cargo | Compiled into bundle |
| Speech engine | Windows SAPI | Windows SAPI + `zh-CN`/`zh-TW` desktop voice | AVSpeechSynthesizer (macOS frameworks) | AVSpeechSynthesizer + `zh-CN`/`zh-TW` voice |
| Fonts and graphics | System fonts, DX12/Vulkan driver | System fonts, DX12/Vulkan driver | System fonts, Metal GPU | System fonts, Metal GPU |
| C++ runtime | Build Tools provide it | Typically present; install VC++ 2015–2022 x64 if `VCRUNTIME140.dll` is missing | Part of Xcode/macOS | Part of macOS |
| Package to transfer | — | `LearningMandarin.exe` | — | Complete `LearningMandarin.app` |

At runtime the app uses local system speech only. It makes no network calls and
does not create a save/load database or settings file.
