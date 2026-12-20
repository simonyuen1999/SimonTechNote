# 普通話聲調 / Mandarin Tone

[English](#english) · [中文](#中文)

> **Platform status / 平台狀態:** macOS and Windows are implemented. macOS uses
> `AVSpeechSynthesizer`; Windows uses the local SAPI voice installed on the PC. /
> macOS 和 Windows 均已實作；macOS 使用 `AVSpeechSynthesizer`，Windows 使用電腦本機的 SAPI 語音。
> See [`WINDOWS.md`](WINDOWS.md) for the shared speech architecture, source layout and
> platform build instructions. / 共用語音架構、原始碼結構和各平台建置步驟見 [`WINDOWS.md`](WINDOWS.md)。
> Coding agents should start with [`AGENTS.md`](AGENTS.md). /
> 建議 AI agent 先閱讀 [`AGENTS.md`](AGENTS.md)。
>
> Preview screenshots are generated locally and are not checked into Git. / 預覽截圖是
> 在本機產生，不會納入 Git。

## English

A small Rust GUI app built with
[rust-glass](https://github.com/MasterKPG/rust-glass). The interface can be switched
between **Traditional Chinese (繁體中文)** and **English**, and between **Light** and
**Dark** appearance. Paste a Chinese/English sentence and it lays the sentence out as
twelve-column tables: Pinyin with its tone mark on top (for Chinese), the Chinese
character or whole English word in the middle, and the tone contour underneath (for
Chinese). Punctuation sits in the gaps between columns and never takes a column of
its own. It builds and runs on macOS and Windows.

### What it does

- Accepts **Simplified and Traditional Chinese**, optionally mixed with **English
  words**.
- Lays the input out as **12 columns per table**, with up to **10 tables** for a
  maximum of **120 input characters including punctuation and spaces**.
- A column is either:
  - one Chinese character, with Pinyin, tone contour and the character, or
  - one whole English word, with the word in the middle row and no Pinyin or tone.
- **Punctuation never takes a column.** Commas, periods, question marks, quotes and
  other punctuation are drawn in the narrow gaps between columns, including the
  card's leading/trailing padding. Punctuation stays in reading order.
- Chinese spaces are ignored and removed. For English, spaces and punctuation
  separate words; a run of ASCII letters/digits is one English-word column.
- A **cursor** highlights one column at all times. New input resets it to the first
  column. Clicking a character or English word selects that column and plays its
  sound; the cursor stays there.
- **Sync Cursor** switch, **ON by default**. With it ON, **Play sentence** moves the
  cursor back to the sentence's first column, walks it column by column while the
  sentence speaks, and stops at the sentence-ending punctuation; afterwards the
  cursor returns to where it was before playback. With it OFF, the sentence is spoken
  naturally as one utterance and the cursor does not move during playback.
- `.`, `。`, `?` and `!` are recognised as **sentence endings**. Double-clicking a
  column selects it and plays its sentence; with Sync Cursor ON the cursor returns to
  the clicked column afterwards.
- Each Chinese column shows:
  1. Pinyin with tone mark (e.g. `jīn`)
  2. The Chinese character (e.g. `今`)
  3. A tone contour symbol: flat `—`, rising `/`, dipping `∨`, falling `\`, or a
     dot for the neutral tone
- Colours the Chinese Pinyin, character and contour by tone: first red, second
  orange, third green, fourth blue, neutral gray. English words use the normal
  foreground colour.
- **Click a character or word** to hear it; **double-click a column** to hear its
  sentence. The **Play sentence** button plays the sentence containing the cursor.
- While a sentence plays with Sync Cursor ON, the cursor is the moving highlight;
  with it OFF the cursor stays on its current column. The table and its scroll
  position stay still either way; there is no automatic scrolling during playback.
  The status line keeps its height even when empty, so the table does not jump when
  playback starts or stops.
- Choose any available Mandarin system voice, and choose **慢 / 正常 / 快**.
- **Language / 語言:** switch the whole interface, including voice labels, status
  messages, errors and the window title, between Traditional Chinese and English.
- **Appearance / 外觀:** switch between **Light / 淺色** and **Dark / 深色**,
  including the table colours and window theme. The app starts in **Dark**.
- **No save/load** and no network access in this version. Speech is produced by the
  current system's built-in voices, so there is no paid service or subscription.

### Running it on macOS

Requirements:

- macOS 14 or later
- Rust 1.90 or later
- the Xcode Command Line Tools (`swiftc` for the speech bridge and `iconutil` for the
  app icon)
- Python 3 with Pillow **only when the app icon must be regenerated** (normally only
  when building the `.app` bundle from a clean clone without `assets/AppIcon.icns`)

The machine used to build this is an M1 Mac.

From this directory:

```bash
cargo run --release
```

The first build compiles rust-glass, pinyin data and the speech bridge, so it takes
a few minutes. Later builds are quick.

To build a double-clickable app bundle:

```bash
./scripts/make-app.sh
open "dist/LearningMandarin.app"
```

The bundle is named `LearningMandarin.app`; its display name is
`普通話聲調`. The **window title** switches with the in-app language setting.

If `assets/AppIcon.icns` is missing, `make-app.sh` runs `scripts/make_icon.py` to
regenerate the icon automatically. That path requires Python 3 with Pillow and uses
`iconutil`.

The bundle's `Info.plist` already contains an
`NSMicrophoneUsageDescription` string, ready for the microphone work described below.
It does not request microphone access in this version.

### Running it on Windows

Requirements:

- 64-bit Windows 10 or 11 with working Vulkan or DirectX 12 graphics drivers
- Rust stable with the MSVC toolchain (Rust 1.90 or later)
- Visual Studio Build Tools with the **Desktop development with C++** workload and the
  Windows 11 SDK
- at least one installed local Mandarin SAPI voice (`zh-CN` or `zh-TW`), for example
  Microsoft Huihui Desktop

From this directory in PowerShell:

```powershell
cargo run --release
cargo test
cargo build --release
```

To build and copy the release executable into a local package folder:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-windows.ps1
```

The executable is `target\release\LearningMandarin.exe`; the packaging script copies it
to `dist\LearningMandarin-windows\LearningMandarin.exe`. No `.app` bundle, `Info.plist`,
Swift compiler or `make-app.sh` is used on Windows. See [`WINDOWS.md`](WINDOWS.md) for
the speech architecture, the real-speech tests and the full Windows checklist.

If the project directory was created inside a Low-integrity Windows sandbox, its
executables inherit that label and SAPI cannot reach the speakers (error
`0x8004503A`). The packaging script detects that label and resets the build and
package directories and executables to normal (Medium) integrity. After running it
once, both `cargo run --release --locked` and the packaged executable use a
normal-integrity process, and later Cargo relinks inherit Medium from `target\release`.

The real-speech tests are ignored by the ordinary test run because they need an audible
desktop and a Mandarin voice. They cover all three speeds, natural sentences,
per-column Sync Cursor playback, Stop and English words:

```powershell
cargo test -- --ignored --test-threads=1 --nocapture
```

### Language and appearance

The top panel has these runtime controls:

- `語言 / Language` — `中文` or `English`
- `外觀 / Appearance` — `淺色` / `深色` or `Light` / `Dark`
- `同步游標 / Sync Cursor` — ON by default; turn it OFF for natural whole-sentence
  audio without cursor movement

The app opens in **Chinese / Dark**, with Sync Cursor **ON**. All settings are per
session; they are not persisted (consistent with this version's no-save/load scope).
The window title switches with the language and the window theme follows the
appearance setting. The macOS application-menu name comes from the app bundle and
stays `普通話聲調`.

### Interaction notes

- A single click waits roughly 0.35 s before playing a character or English word.
  This is the same window rust-glass uses to recognise a double click, and it
  prevents the first click of a double click from playing a stray sound. The cursor
  moves to the clicked column immediately.
- The cursor is the highlighted column. It starts at the first column when the input
  changes. A click selects its column; a single-word playback leaves it there.
- `停止` cancels both a queued single click and active speech. If a sentence is
  playing with Sync Cursor ON, stopping it returns the cursor to its pre-sentence
  position; stopping a single word leaves the cursor on that word. With Sync Cursor
  OFF, the cursor stays where it is.
- Changing voice or speed while speech is playing stops the current speech; press
  `播放整句` again to hear the new setting. With Sync Cursor ON, the cursor is
  restored to its pre-sentence position first.
- `播放整句` / **Play sentence** plays the sentence containing the cursor. It starts
  at that sentence's first column and stops at its sentence-ending punctuation (or at
  the end of the input if there is none).
  - **Sync Cursor ON:** each column is its own utterance; the cursor is set to a
    column, that column is spoken, then the cursor moves to the next column and its
    tone starts. The cursor returns to its pre-sentence position afterwards.
  - **Sync Cursor OFF:** the sentence is spoken as one natural utterance; the cursor
    stays where it was.
- Double-clicking a column selects that column and plays its sentence. With Sync
  Cursor ON the cursor returns to the clicked column afterwards; with it OFF the
  cursor stays on the clicked column while the natural sentence plays.
- Pinyin uses **citation (dictionary) tones**, so `一起` displays `yī qǐ` and `不是`
  displays `bù shì`. With Sync Cursor ON, TTS audio is generated one column at a
  time and each column is spoken in isolation. With it OFF, one natural sentence
  utterance is used.
- The **Slow / Normal / Fast** controls are applied as SSML prosody rates
  (80% / 125% / 160%). With Sync Cursor ON, each column lasts longer or shorter and
  the cursor follows that same pace. With it OFF, only the audio speed changes.
- The last table always keeps twelve columns. Unused columns at the end are blank.
- Punctuation is fitted into the gap. A long run of punctuation (for example `……`
  or `?!`) is scaled down so it stays in that gap.
- Tables fill continuously across sentence boundaries; sentence boundaries affect
  sentence playback, not table wrapping.

### Voices on macOS

The Voice menu (`語音` / `Voice`) lists the system voices whose language is `zh-CN` or
`zh-TW`. The labels switch with the interface language (`女聲` / `男聲`, `表情豐富`,
etc. in Chinese; `Female` / `Male`, `Expressive`, etc. in English). This Mac currently
has:

- **Female standard voices:** Tingting (Mainland) and Meijia (Taiwan), plus Flo,
  Sandy, Shelley and Grandma (Apple's expressive voices).
- **Male voices:** Eddy, Reed, Rocko and Grandpa (expressive voices).

With Sync Cursor ON, every voice is played one column at a time: the app sets the
cursor to a column before speaking it, waits for that utterance to finish, then
advances to the next column. With Sync Cursor OFF, the selected voice speaks the
sentence naturally as one utterance and the cursor stays put. There is no
estimated-timing fallback. For a more natural male Mandarin voice, install an
additional voice in
**System Settings → Accessibility → Spoken Content → System Voice → Manage Voices**,
then relaunch the app. Newly installed voices appear in the 語音 menu automatically.

English words are spoken by the currently selected system voice. A Mandarin voice
will read embedded English with its own accent; a separate English-voice selector is
not included in this version.

There is no paid TonePerfect subscription or cloud TTS here. Only local macOS speech
synthesis is used.

### Voices on Windows

The Windows backend enumerates the local SAPI desktop voices and lists only `zh-CN` and
`zh-TW` voices. The default preference is a Mainland Chinese (`zh-CN`) voice. On the
Windows test machine the list contains **Microsoft Huihui Desktop** (`zh-CN`, female).
Microsoft Tracy Desktop is `zh-HK`, so it is not included by the current voice-language
contract. Voice names vary by Windows version and installed language components; the
app lists what SAPI provides instead of hard-coding a voice name.

Windows uses the local SAPI engine, with Slow / Normal / Fast mapped to its rate
settings. Speech stays on the PC. English words use the selected Mandarin voice, as on
macOS.

### Microphone and the next version

**Can the app access the microphone?** Yes — with the usual macOS permission flow.
This version does not record anything, but the app bundle's `Info.plist` already
includes `NSMicrophoneUsageDescription` so the next version can request it. For a
reliable permission prompt, use the `.app` bundle rather than a bare `cargo run`
binary; macOS may attribute microphone access of a bare command-line process to the
terminal instead of to the app.

A sensible next version would:

1. Record the user's voice with `AVAudioEngine` / `AVAudioRecorder` (for example via
   the `objc2-avf-audio` bindings) or `cpal` on the CoreAudio backend.
2. Use the same sentence audio and per-column timing that the app already knows,
   align the recording, and compare pitch contours/timing per syllable.
3. Show per-column tone feedback and a simple score.

Audio would stay local. Nothing in the current app sends data anywhere.

### Known limitations

- **English words have no Pinyin or tone:** English is not Mandarin and has no
  Mandarin reading, so the Pinyin and tone rows stay blank. The word itself is the
  column, and the system voice reads it.
- **Polyphonic characters in audio:** the table's Pinyin is chosen from the
  sentence context (for example `银行` gives `háng`), but single clicks always
  synthesize one column in isolation, and Sync Cursor ON sentence playback does too.
  The system voice may choose a different default reading. Sync Cursor OFF uses one
  natural sentence utterance.
- **Column-by-column playback:** with Sync Cursor ON each column is an isolated
  utterance. This keeps the cursor exact at every speed, but the sentence is slower
  and less continuous than Sync Cursor OFF's natural sentence audio.
- The tone row and Pinyin are generated from the dictionary. Some rare characters may
  not have a Mandarin reading; they still get a column.
- Tables do not start a new row at sentence endings. The boundaries are used for
  sentence playback (the Play sentence button and double-click).

### Development and generated files

```bash
cargo test                      # token, tone, punctuation, SSML and cursor tests
cargo run --example preview -- "今天，我跟朋友出去玩。" /tmp/preview.ppm   # dark is the default
cargo run --example preview -- "Hello, world! I love 你。" /tmp/preview-en.ppm en dark
cargo run --example tts_loop    # verifies speech-finished events reach the window loop
```

No preview screenshots are checked into Git. Use the commands above (or your own
output paths) to recreate them.

These local build/generated outputs are listed in `.gitignore`:

- `target/`, `dist/`, `*.app/`, `*.dmg`, `*.zip` — build outputs
- `preview.png`, `preview-dark-en.png`, `*.ppm` — generated preview screenshots
- `assets/AppIcon.icns`, `assets/AppIcon-preview.png`, `assets/AppIcon.iconset/` —
  generated icon files

- `src/pinyin.rs` — Simplified/Traditional handling, contextual Pinyin, tones,
  Chinese/English tokenisation, punctuation gaps and sentence boundaries.
- `src/speech/mod.rs` — shared speech API, voice labels, utterance ids, notice queue and
  natural-sentence text assembly.
- `src/speech/macos.rs` — Apple speech backend, voice enumeration, SSML prosody and
  per-column or natural-sentence playback.
- `src/speech/windows.rs` — local SAPI backend, voice enumeration, rate mapping, finish
  events, Stop and per-column or natural-sentence playback.
- `src/lib.rs` — the rust-glass UI, table drawing, gap punctuation, highlighting and
  controls.
- `src/main.rs` — thin entry point.
- `scripts/make_icon.py` — regenerates the iconset, `assets/AppIcon.icns` and the
  preview image; requires Python 3 with Pillow and `iconutil`.
- `scripts/make-app.sh` — builds the release binary and macOS app bundle; regenerates
  the icon first if it is missing.
- `scripts/build-windows.ps1` — builds the release executable and copies it into
  `dist\LearningMandarin-windows\`.

## 中文

這個小型 Rust 圖形介面應用程式以 Rust 和
[rust-glass](https://github.com/MasterKPG/rust-glass) 製作。介面可在**繁體中文**與
**English** 之間切換，外觀可在**淺色**與**深色**之間切換。貼上中英文句子後，程式會以每表
十二欄排版：中文欄由上至下顯示拼音與聲調符號、中文字、聲調輪廓；英文詞整詞佔一欄。
程式可在 macOS 和 Windows 建置及執行。
標點放在欄與欄之間的間隙，不會佔用欄位。

### 功能

- 接受**簡體和繁體中文**，也可混入**英文詞語**。
- 每表 **12 欄**、最多 **10 個表**，輸入上限為 **120 個字元（標點和空格也計算在內）**。
- 欄位可以是：
  - 一個中文字，顯示拼音、聲調輪廓和文字；或
  - 一個完整英文詞，文字置於中間一行，沒有拼音或聲調。
- **標點不佔欄位。** 逗號、句號、問號、引號等標點會畫在欄與欄之間的窄間隙，包括表格
  左右邊距；標點保持閱讀順序。
- 中文句中的空格會被忽略並移除。英文方面，空格和標點用作詞的分隔；連續的 ASCII
  字母或數字組成一個英文欄。
- 畫面永遠有一個反白的**游標欄**。輸入新內容時，游標回到第一欄。按一下中文字或英文詞，
  游標會選取該欄並播放其發音；播放後游標停在該欄。
- **同步游標**開關預設為**開啟**。開啟時，**播放整句**會先把游標移回句子第一欄，再隨
  語音逐欄移動，於句末標點停止；播放完畢後游標回到播放前的位置。關閉時，整句以一口
  自然語音播放，播放期間游標不移動。
- `.`、`。`、`?`、`!` 視為**句子結尾**。按兩下某一欄會選取該欄並播放它所屬的句子；
  同步游標開啟時，播放後游標回到被按下的那一欄。
- 每個中文欄由上而下顯示：
  1. 拼音和聲調符號（例如 `jīn`）
  2. 中文字（例如 `今`）
  3. 聲調輪廓：平聲 `—`、上揚 `/`、先降後升 `∨`、下降 `\`，或輕聲的一個點
- 拼音、文字和聲調輪廓按聲調著色：第一聲紅、第二聲橙、第三聲綠、第四聲藍、輕聲灰。
  英文詞使用一般前景色。
- **按一下中文字或詞**聽發音；**按兩下欄位**聽該句。**播放整句**按鈕會播放游標所在的句子。
- 同步游標開啟時，播放期間游標就是移動中的反白欄；關閉時游標停在目前欄位。無論開啟
  或關閉，表格和捲動位置都保持不動；播放期間不會自動捲動。狀態列永遠保留高度，因此
  狀態文字出現或消失時，表格不會跳動。
- 可選用系統提供的普通話語音，並選擇**慢 / 正常 / 快**。
- **語言 / Language：** 在繁體中文和 English 之間切換整個介面，包括語音標籤、狀態訊息、
  錯誤訊息和視窗標題。
- **外觀 / Appearance：** 在**淺色 / Light**與**深色 / Dark**之間切換，包括表格配色和
  視窗主題。程式預設以深色啟動。
- 這個版本**沒有儲存/載入**，也沒有網絡存取。語音由 Mac 內建系統語音產生，沒有付費服務
  或訂閱。

### 在 macOS 執行

需求：

- macOS 14 或更新版本
- Rust 1.90 或更新版本
- Xcode Command Line Tools（語音橋接需要 `swiftc`，圖示產生需要 `iconutil`）
- Python 3 和 Pillow，**只在需要重新產生應用程式圖示時**才需要（通常只有從乾淨 clone
  建置 `.app` 套件而缺少 `assets/AppIcon.icns` 時）

本專案使用的建置機器是 M1 Mac。

在本目錄執行：

```bash
cargo run --release
```

首次建置會編譯 rust-glass、拼音資料和語音橋接，約需數分鐘；之後建置很快。

要建置可雙擊開啟的應用程式套件：

```bash
./scripts/make-app.sh
open "dist/LearningMandarin.app"
```

套件名稱是 `LearningMandarin.app`，顯示名稱是 `普通話聲調`。視窗標題會跟隨介面語言設定
切換。

如果 `assets/AppIcon.icns` 不存在，`make-app.sh` 會執行 `scripts/make_icon.py` 自動重新
產生圖示；這需要 Python 3 與 Pillow，並使用 `iconutil`。

套件的 `Info.plist` 已包含 `NSMicrophoneUsageDescription`，為未來版本的麥克風功能預先
準備；這個版本不會要求麥克風權限。

### 在 Windows 執行

需求：

- 64 位元 Windows 10 或 11，並有可用的 Vulkan 或 DirectX 12 圖形驅動程式
- Rust stable 與 MSVC 工具鏈（Rust 1.90 或更新版本）
- 已安裝 **Desktop development with C++** 工作負載及 Windows 11 SDK 的 Visual Studio
  Build Tools
- 至少一個本機普通話 SAPI 語音（`zh-CN` 或 `zh-TW`），例如 Microsoft Huihui Desktop

在本目錄的 PowerShell 執行：

```powershell
cargo run --release
cargo test
cargo build --release
```

建置並把 release 執行檔複製到本機封裝資料夾：

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-windows.ps1
```

執行檔是 `target\release\LearningMandarin.exe`；封裝指令碼會把它複製到
`dist\LearningMandarin-windows\LearningMandarin.exe`。Windows 不需要 `.app`、`Info.plist`、
Swift 編譯器或 `make-app.sh`。完整語音架構、真實語音測試及 Windows 檢查清單見
[`WINDOWS.md`](WINDOWS.md)。（原文以英文撰寫。）

如果專案目錄是在低完整性（Low integrity）的 Windows 沙箱中建立，建置產物會繼承該
標籤，導致 SAPI 無法存取音訊輸出（錯誤 `0x8004503A`）。封裝指令碼會把建置及封裝
目錄與執行檔修正為一般（Medium）完整性；執行一次後，`cargo run --release --locked`
及封裝執行檔都會以一般完整性啟動，日後 Cargo 重新連結的執行檔也會繼承 Medium。

真實語音測試需要可播放聲音的桌面及普通話語音，因此一般測試不會執行：

```powershell
cargo test -- --ignored --test-threads=1 --nocapture
```

### 語言與外觀

頂部面板有以下執行時控制項：

- `語言 / Language` — `中文` 或 `English`
- `外觀 / Appearance` — `淺色` / `深色` 或 `Light` / `Dark`
- `同步游標 / Sync Cursor` — 預設開啟；關閉後使用自然整句語音，游標不移動

程式以**中文 / 深色**啟動，同步游標預設為**開啟**。所有設定只保留於本次工作階段，不會
持久保存（與這個版本沒有儲存/載入的範圍一致）。視窗標題跟隨語言切換，視窗主題跟隨外觀
設定。macOS 應用程式選單名稱來自應用程式套件，維持為 `普通話聲調`。

### 操作說明

- 按一下中文字或英文詞後，會等待約 0.35 秒才播放。這與 rust-glass 辨識按兩下的時間窗
  相同，避免按兩下的第一下意外播放單一發音。游標會立即移到被按下的欄。
- 游標是反白的欄。輸入內容改變時，游標回到第一欄。按一下會選取該欄；播放單一詞後游標
  停在該欄。
- `停止` 會取消已排隊的單一按一下和正在播放的語音。若同步游標開啟且正在播放整句，停止
  後游標回到播放前的位置；停止單一詞則游標留在該詞。同步游標關閉時，游標留在原位。
- 播放語音時更改語音或速度會停止目前的播放；請再按 `播放整句` 聽新設定。同步游標開啟
  時，游標會先回到播放前的位置。
- `播放整句` 播放游標所在的句子。它會由該句第一欄開始，於句末標點停止（若沒有句末標點，
  則到輸入結束）。
  - **同步游標開啟：** 每一欄各自是一段語音；游標先移到該欄，播放該欄後才移到下一欄並
    開始播放。播放結束後游標回到播放前的位置。
  - **同步游標關閉：** 整句以一段自然語音播放；游標停在原位。
- 按兩下欄位會選取該欄並播放其句子。同步游標開啟時，游標在播放後回到被按下的欄；
  關閉時，游標留在被按下的欄，等待自然整句播放完畢。
- 拼音使用**字典本調**，所以 `一起` 顯示 `yī qǐ`、`不是` 顯示 `bù shì`。同步游標開啟
  時，語音逐欄分開產生，每欄獨立朗讀；關閉時，整句由一段自然語音朗讀。
- **慢 / 正常 / 快**以 SSML 韻律速度（80% / 125% / 160%）套用。同步游標開啟時，每欄的
  播放時間變長或變短，游標也會以同一節奏移動；關閉時，只有語音速度改變。
- 最後一個表仍保留十二欄；未使用的欄位留空。
- 標點會放入間隙。連續很長的標點（例如 `……` 或 `?!`）會縮小以保持於間隙內。
- 各表會跨句子連續填滿；句子界線只影響句子播放，不影響表格換行。

### macOS 的語音

`語音` / `Voice` 選單列出語言為 `zh-CN` 或 `zh-TW` 的系統語音。標籤會隨介面語言切換
（中文顯示 `女聲` / `男聲` / `表情豐富`，English 顯示 `Female` / `Male` / `Expressive`
等）。這部 Mac 目前有：

- **女聲標準語音：** Tingting（大陸）和 Meijia（臺灣），以及 Flo、Sandy、Shelley、
  Grandma（Apple 的表情豐富語音）。
- **男聲：** Eddy、Reed、Rocko、Grandpa（表情豐富語音）。

同步游標開啟時，所有語音都會逐欄播放：程式先把游標設到某一欄，再播放該欄，等待這段
語音結束後才移到下一欄。同步游標關閉時，所選語音會以一段自然語音播放整句，游標不動。
沒有以估計時間猜測游標位置的備援機制。若想要更自然的男聲普通話，可在
**系統設定 → 輔助使用 → 語音內容 → 系統語音 → 管理語音**安裝更多語音，然後重新啟動
程式；新安裝的語音會自動出現在 `語音` 選單。

英文詞會由目前選取的系統語音朗讀。普通話語音朗讀內嵌英文時會帶有自己的口音；這個版本
沒有另設英文語音選單。

本程式不使用付費的 TonePerfect 服務或雲端 TTS，只使用本機的 macOS 語音合成。

### Windows 的語音

Windows 後端透過 SAPI 列舉本機桌面語音，只列出 `zh-CN` 和 `zh-TW` 語音，預設優先
選擇中國大陸普通話（`zh-CN`）語音。測試電腦的清單包括 **Microsoft Huihui Desktop**
（`zh-CN`，女聲）。Microsoft Tracy Desktop 屬於 `zh-HK`，按目前的語音語言規格不會列出。
語音名稱會因 Windows 版本和已安裝的語言元件而不同；程式不會寫死語音名稱。

Windows 使用本機 SAPI 引擎，慢／正常／快對應 SAPI 的速率設定。語音只在本機處理。
英文詞和 macOS 一樣由目前選取的普通話語音朗讀。

### 麥克風與後續版本

**程式可以取用麥克風嗎？** 可以，需經一般 macOS 權限流程。這個版本不錄音，但應用程式
套件的 `Info.plist` 已包含 `NSMicrophoneUsageDescription`，下一版可以要求麥克風權限。
若要獲得可靠的權限提示，請使用 `.app` 套件，而不是直接執行 `cargo run` 的執行檔；macOS
可能會把命令列程序的麥克風存取權限歸給終端機，而不是歸給應用程式。

合理的下一版方向：

1. 使用 `AVAudioEngine` / `AVAudioRecorder`（例如透過 `objc2-avf-audio` 綁定）或 CoreAudio
   後端的 `cpal` 錄下使用者的聲音。
2. 使用程式已知的句子語音和逐欄時間，對齊錄音，比較每個音節的聲調輪廓／時間。
3. 顯示逐欄的聲調回饋和簡單分數。

音訊會留在本機。目前的程式不會把任何資料傳送到其他地方。

### 已知限制

- **英文詞沒有拼音或聲調：** 英文不是普通話，沒有普通話讀音，因此拼音和聲調欄留空。
  詞本身佔一欄，並由系統語音朗讀。
- **多音字的語音：** 表格中的拼音按句子上下文選取（例如 `银行` 得 `háng`），但按一下
  單字時一律逐欄獨立合成；同步游標開啟時的整句播放也一樣。系統語音可能選擇不同的預設
  讀音。同步游標關閉時使用一段自然整句語音。
- **逐欄播放：** 同步游標開啟時，每一欄各自是一段語音。這樣可讓游標在各種速度下精準
  對應，但句子會比同步游標關閉時的自然語音更慢、更不連續。
- 聲調欄和拼音由字典產生。部分罕見字可能沒有普通話讀音；它們仍會佔一個欄位。
- 表格不會在句子結尾另起一列；句子界線用於句子播放（`播放整句` 按鈕和按兩下）。

### 開發與產生的檔案

```bash
cargo test                      # 權杖、聲調、標點、SSML 和游標測試
cargo run --example preview -- "今天，我跟朋友出去玩。" /tmp/preview.ppm   # 預設深色
cargo run --example preview -- "Hello, world! I love 你。" /tmp/preview-en.ppm en dark
cargo run --example tts_loop    # 驗證語音完成事件能送達視窗事件迴圈
```

專案不儲存預覽截圖；可用上面的指令（或自訂輸出路徑）重新產生。

以下本機建置／產生的檔案列在 `.gitignore`：

- `target/`、`dist/`、`*.app/`、`*.dmg`、`*.zip` — 建置輸出
- `preview.png`、`preview-dark-en.png`、`*.ppm` — 產生的預覽截圖
- `assets/AppIcon.icns`、`assets/AppIcon-preview.png`、`assets/AppIcon.iconset/` —
  產生的應用程式圖示檔案

- `src/pinyin.rs` — 簡繁處理、上下文拼音、聲調、中英文分詞、標點間隙和句子界線。
- `src/speech/mod.rs` — 共用語音 API、語音標籤、話語 ID、通知佇列及自然整句文字組合。
- `src/speech/macos.rs` — Apple 語音後端、語音列舉、SSML 韻律，以及逐欄或自然整句播放。
- `src/speech/windows.rs` — 本機 SAPI 後端、語音列舉、速率對應、完成事件、停止，以及
  逐欄或自然整句播放。
- `src/lib.rs` — rust-glass 介面、表格繪製、間隙標點、反白和各種控制項。
- `src/main.rs` — 精簡入口。
- `scripts/make_icon.py` — 重新產生 iconset、`assets/AppIcon.icns` 和預覽圖；需要
  Python 3 與 Pillow，以及 `iconutil`。
- `scripts/make-app.sh` — 建置 release 執行檔和 macOS 應用程式套件；若圖示不存在會先
  自動重新產生。
- `scripts/build-windows.ps1` — 建置 release 執行檔，並複製到
  `dist\LearningMandarin-windows\`。
