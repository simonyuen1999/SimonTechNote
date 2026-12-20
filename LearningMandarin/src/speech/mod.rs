//! Platform-neutral local speech API.
//!
//! The GUI drives this API one column or one natural sentence at a time. The
//! platform backend is selected at compile time: Apple speech on macOS and
//! SAPI on Windows. The table, cursor and playback code only sees this module.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use rust_glass::Waker;

use crate::i18n::Language;
use crate::pinyin::{Punctuation, Token};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "macos")]
use macos as backend;
#[cfg(target_os = "windows")]
use windows as backend;

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
compile_error!("Speech is implemented only for macOS and Windows.");

/// Real SAPI playback tests share the machine's speakers, so run them one at a
/// time even when Cargo's test harness uses several threads.
#[cfg(all(test, target_os = "windows"))]
pub(crate) static SPEECH_TEST_LOCK: Mutex<()> = Mutex::new(());

/// Speaking pace selected by the interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechSpeed {
    Slow,
    Normal,
    Fast,
}

/// The platform's best knowledge of a voice's gender.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoiceGender {
    Female,
    Male,
    Unspecified,
}

impl VoiceGender {
    fn label_zh(self) -> &'static str {
        match self {
            Self::Female => "女聲",
            Self::Male => "男聲",
            Self::Unspecified => "未指定",
        }
    }

    fn label_en(self) -> &'static str {
        match self {
            Self::Female => "Female",
            Self::Male => "Male",
            Self::Unspecified => "Unspecified",
        }
    }
}

/// Quality label exposed by the platform, when it has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) enum VoiceQuality {
    Standard,
    Enhanced,
    Premium,
}

/// Plain metadata a backend supplies for a voice. Labels are formatted here so
/// both platforms use the same wording.
pub(crate) struct VoiceMetadata {
    pub name: String,
    pub language: String,
    pub gender: VoiceGender,
    pub quality: VoiceQuality,
    pub expressive: bool,
}

/// A Mandarin voice available from the current platform backend.
#[derive(Clone)]
pub struct VoiceChoice {
    pub(crate) handle: backend::VoiceHandle,
    pub label_zh: String,
    pub label_en: String,
    pub name: String,
    pub language: String,
}

impl VoiceChoice {
    pub(crate) fn new(handle: backend::VoiceHandle, metadata: VoiceMetadata) -> Self {
        let (label_zh, label_en) = voice_labels(&metadata);
        Self {
            handle,
            label_zh,
            label_en,
            name: metadata.name,
            language: metadata.language,
        }
    }

    pub fn label(&self, language: Language) -> &str {
        match language {
            Language::Chinese => &self.label_zh,
            Language::English => &self.label_en,
        }
    }
}

fn voice_labels(metadata: &VoiceMetadata) -> (String, String) {
    let locale_zh = match metadata.language.as_str() {
        "zh-CN" => "中國大陸",
        "zh-TW" => "臺灣",
        _ => "普通話",
    };
    let locale_en = match metadata.language.as_str() {
        "zh-CN" => "Mainland",
        "zh-TW" => "Taiwan",
        _ => "Mandarin",
    };
    let quality_zh = match metadata.quality {
        VoiceQuality::Enhanced => " · 增強",
        VoiceQuality::Premium => " · 高級",
        VoiceQuality::Standard => "",
    };
    let quality_en = match metadata.quality {
        VoiceQuality::Enhanced => " · Enhanced",
        VoiceQuality::Premium => " · Premium",
        VoiceQuality::Standard => "",
    };
    let extra_zh = if metadata.expressive {
        " · 表情豐富"
    } else {
        ""
    };
    let extra_en = if metadata.expressive {
        " · Expressive"
    } else {
        ""
    };
    let name = &metadata.name;
    let label_zh = format!(
        "{name} · {locale_zh} · {}{quality_zh}{extra_zh}",
        metadata.gender.label_zh()
    );
    let label_en = format!(
        "{name} · {locale_en} · {}{quality_en}{extra_en}",
        metadata.gender.label_en()
    );
    (label_zh, label_en)
}

/// Identifies one playback across the interface and the speech backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UtteranceId(u64);

impl UtteranceId {
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    #[cfg(target_os = "macos")]
    pub(crate) const fn value(self) -> u64 {
        self.0
    }
}

/// A message posted by the speech backend when an utterance ends.
#[derive(Clone, Debug)]
pub enum SpeechNotice {
    Finished { utterance: UtteranceId },
}

/// Queue shared by the backend, the window waker and the UI thread.
#[derive(Clone, Default)]
pub(crate) struct NoticeQueue {
    inbox: Arc<Mutex<VecDeque<SpeechNotice>>>,
    waker: Arc<Mutex<Option<Waker>>>,
}

impl NoticeQueue {
    pub(crate) fn set_waker(&self, waker: Option<Waker>) {
        let Some(waker) = waker else { return };
        match self.waker.lock() {
            Ok(mut slot) => *slot = Some(waker),
            Err(poisoned) => *poisoned.into_inner() = Some(waker),
        }
    }

    pub(crate) fn push(&self, notice: SpeechNotice) {
        match self.inbox.lock() {
            Ok(mut inbox) => inbox.push_back(notice),
            Err(poisoned) => poisoned.into_inner().push_back(notice),
        }
        self.wake();
    }

    pub(crate) fn wake(&self) {
        let waker = match self.waker.lock() {
            Ok(slot) => slot.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    fn drain(&self) -> Vec<SpeechNotice> {
        match self.inbox.lock() {
            Ok(mut inbox) => inbox.drain(..).collect(),
            Err(poisoned) => poisoned.into_inner().drain(..).collect(),
        }
    }
}

/// The speech engine used by the GUI.
///
/// Platform modules supply the same small set of operations. Voice labels,
/// utterances, notice routing and natural-sentence text assembly stay here.
pub struct SpeechEngine {
    // Voices are declared first so Windows releases COM voice tokens before the
    // backend drops its COM apartment on engine destruction.
    voices: Vec<VoiceChoice>,
    backend: backend::SpeechEngine,
    default_voice_index: usize,
    notices: NoticeQueue,
}

impl SpeechEngine {
    pub fn new() -> Result<Self, String> {
        let notices = NoticeQueue::default();
        let (backend, voices, default_voice_index) = backend::SpeechEngine::new(notices.clone())?;
        Ok(Self {
            voices,
            backend,
            default_voice_index,
            notices,
        })
    }

    pub fn voices(&self) -> &[VoiceChoice] {
        &self.voices
    }

    pub fn default_voice_index(&self) -> usize {
        self.default_voice_index
    }

    pub fn install_handler(&mut self, waker: Option<Waker>) {
        self.notices.set_waker(waker);
    }

    #[cfg(test)]
    pub(crate) fn push_notice_for_test(&self, notice: SpeechNotice) {
        self.notices.push(notice);
    }

    pub fn drain_notices(&self) -> Vec<SpeechNotice> {
        // Windows SAPI queues events and wakes the window; they are read here
        // on the UI thread. The macOS handler posts directly, so this is a
        // no-op there.
        self.backend.poll_notices(&self.notices);
        self.notices.drain()
    }

    pub fn stop(&self) {
        self.backend.stop();
    }

    pub fn speak_column(
        &self,
        text: &str,
        speed: SpeechSpeed,
        voice: &VoiceChoice,
        utterance: UtteranceId,
        language: Language,
    ) -> Result<(), String> {
        self.backend
            .speak_column(text, speed, voice, utterance, language)
    }

    pub fn speak_sentence(
        &self,
        tokens: &[Token],
        punctuation: &[Punctuation],
        speed: SpeechSpeed,
        voice: &VoiceChoice,
        utterance: UtteranceId,
        language: Language,
    ) -> Result<(), String> {
        self.backend
            .speak_sentence(tokens, punctuation, speed, voice, utterance, language)
    }
}

/// Plain text for natural sentence playback, with word spaces and punctuation
/// in reading order. The macOS backend wraps and escapes this as SSML; Windows
/// sends it to SAPI as plain text.
pub(crate) fn natural_speech_text(tokens: &[Token], punctuation: &[Punctuation]) -> String {
    let mut body = String::new();
    let mut punctuation_index = 0;
    for local in 0..=tokens.len() {
        let mut punctuation_here = false;
        while punctuation_index < punctuation.len() && punctuation[punctuation_index].after == local
        {
            body.push_str(&punctuation[punctuation_index].text);
            punctuation_here = true;
            punctuation_index += 1;
        }
        if local < tokens.len() {
            if local > 0
                && !punctuation_here
                && (tokens[local - 1].is_english() || tokens[local].is_english())
            {
                body.push(' ');
            }
            body.push_str(&tokens[local].text);
        }
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pinyin::build_sentence;

    #[test]
    fn natural_sentence_keeps_english_spacing_and_punctuation() {
        let sentence = build_sentence("Hello world 你好。");
        assert_eq!(
            natural_speech_text(&sentence.tokens, &sentence.punctuation),
            "Hello world 你好。"
        );
    }

    #[test]
    fn voice_labels_describe_locale_gender_quality_and_expression() {
        let metadata = VoiceMetadata {
            name: "Example".into(),
            language: "zh-TW".into(),
            gender: VoiceGender::Female,
            quality: VoiceQuality::Enhanced,
            expressive: true,
        };
        let (label_zh, label_en) = voice_labels(&metadata);
        assert_eq!(label_zh, "Example · 臺灣 · 女聲 · 增強 · 表情豐富");
        assert_eq!(
            label_en,
            "Example · Taiwan · Female · Enhanced · Expressive"
        );
    }
}
