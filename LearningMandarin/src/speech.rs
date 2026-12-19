//! macOS speech synthesis via AVSpeechSynthesizer, with one utterance per column.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use avspeechsynthesizer::prelude::*;
use rust_glass::Waker;

use crate::i18n::Language;
use crate::pinyin::{Punctuation, Token};

/// 一個可用於普通話的語音。
#[derive(Clone)]
pub struct VoiceChoice {
    pub voice: SpeechSynthesisVoice,
    pub label_zh: String,
    pub label_en: String,
    pub name: String,
    pub language: String,
}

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

/// A small message posted by the speech delegate callbacks.
///
/// The callback runs on the main thread. It only forwards simple data, so the
/// AVFoundation objects never leave that thread.
#[derive(Clone, Debug)]
pub enum SpeechNotice {
    Finished { pitch: f32 },
}

/// 語音合成器、普通話語音清單，以及委派事件的通知佇列。
pub struct SpeechEngine {
    synth: SpeechSynthesizer,
    voices: Vec<VoiceChoice>,
    inbox: Arc<Mutex<VecDeque<SpeechNotice>>>,
}

impl SpeechEngine {
    pub fn new() -> Result<Self, String> {
        let synth = SpeechSynthesizer::new().map_err(|e| format!("無法啟動語音：{e}"))?;
        let raw_voices =
            SpeechSynthesisVoice::speech_voices().map_err(|e| format!("無法讀取系統語音：{e}"))?;

        let mut voices: Vec<VoiceChoice> = raw_voices
            .into_iter()
            .filter(|v| v.language() == "zh-CN" || v.language() == "zh-TW")
            .map(VoiceChoice::from_system)
            .collect();
        voices.sort_by_key(|v| {
            let rank = match v.name.as_str() {
                "Tingting" => 0,
                "Meijia" => 1,
                "Eddy" => 2,
                "Reed" => 3,
                "Flo" => 4,
                "Sandy" => 5,
                "Shelley" => 6,
                "Rocko" => 7,
                "Grandma" => 8,
                "Grandpa" => 9,
                _ => 100,
            };
            (rank, v.language.clone(), v.name.clone())
        });
        if voices.is_empty() {
            return Err("未安裝普通話系統語音。請在「系統設定」中加入，然後重新啟動。".into());
        }
        Ok(Self {
            synth,
            voices,
            inbox: Arc::new(Mutex::new(VecDeque::new())),
        })
    }

    pub fn voices(&self) -> &[VoiceChoice] {
        &self.voices
    }

    pub fn default_voice_index(&self) -> usize {
        self.voices
            .iter()
            .position(|v| v.name == "Tingting" && v.language == "zh-CN")
            .or_else(|| self.voices.iter().position(|v| v.language == "zh-CN"))
            .unwrap_or(0)
    }

    pub fn install_handler(&mut self, waker: Option<Waker>) {
        let Some(waker) = waker else { return };
        let inbox = Arc::clone(&self.inbox);
        self.synth.set_event_handler(move |event| {
            if let Some(notice) = notice_from_event(event) {
                if let Ok(mut queue) = inbox.lock() {
                    queue.push_back(notice);
                }
                waker.wake();
            }
        });
    }

    #[cfg(test)]
    pub(crate) fn push_notice_for_test(&self, notice: SpeechNotice) {
        if let Ok(mut queue) = self.inbox.lock() {
            queue.push_back(notice);
        }
    }

    pub fn drain_notices(&self) -> Vec<SpeechNotice> {
        match self.inbox.lock() {
            Ok(mut queue) => queue.drain(..).collect(),
            Err(poisoned) => poisoned.into_inner().drain(..).collect(),
        }
    }

    pub fn stop(&self) {
        if self.synth.is_speaking() {
            let _ = self.synth.stop_speaking(SpeechBoundary::Immediate);
        }
    }

    pub fn speak_ssml(
        &self,
        ssml: &str,
        voice: &SpeechSynthesisVoice,
        pitch: f32,
        language: Language,
    ) -> Result<(), String> {
        let utterance = SpeechUtterance::from_ssml(ssml)
            .map_err(|e| format!("{}: {e}", language.speech_markup_error()))?;
        let utterance = utterance
            .with_voice(voice.clone())
            .with_pitch_multiplier(pitch);
        self.synth
            .speak(&utterance)
            .map_err(|e| format!("{}: {e}", language.speech_start_error()))
    }
}

impl VoiceChoice {
    pub fn label(&self, language: Language) -> &str {
        match language {
            Language::Chinese => &self.label_zh,
            Language::English => &self.label_en,
        }
    }

    fn from_system(voice: SpeechSynthesisVoice) -> Self {
        let language = voice.language().to_string();
        let name = voice.name().to_string();
        let gender = infer_gender(&voice);
        let novelty = voice
            .traits()
            .contains(SpeechSynthesisVoiceTraits::IS_NOVELTY_VOICE);
        let locale_zh = match language.as_str() {
            "zh-CN" => "中國大陸",
            "zh-TW" => "臺灣",
            _ => "普通話",
        };
        let locale_en = match language.as_str() {
            "zh-CN" => "Mainland",
            "zh-TW" => "Taiwan",
            _ => "Mandarin",
        };
        let quality_zh = match voice.quality() {
            SpeechSynthesisVoiceQuality::Enhanced => " · 增強",
            SpeechSynthesisVoiceQuality::Premium => " · 高級",
            _ => "",
        };
        let quality_en = match voice.quality() {
            SpeechSynthesisVoiceQuality::Enhanced => " · Enhanced",
            SpeechSynthesisVoiceQuality::Premium => " · Premium",
            _ => "",
        };
        let extra_zh = if novelty { " · 表情豐富" } else { "" };
        let extra_en = if novelty { " · Expressive" } else { "" };
        let label_zh = format!(
            "{name} · {locale_zh} · {}{quality_zh}{extra_zh}",
            gender.label_zh()
        );
        let label_en = format!(
            "{name} · {locale_en} · {}{quality_en}{extra_en}",
            gender.label_en()
        );
        Self {
            voice,
            label_zh,
            label_en,
            name,
            language,
        }
    }
}

fn infer_gender(voice: &SpeechSynthesisVoice) -> VoiceGender {
    match voice.gender() {
        Some(SpeechSynthesisVoiceGender::Female) => VoiceGender::Female,
        Some(SpeechSynthesisVoiceGender::Male) => VoiceGender::Male,
        _ => match voice.name() {
            "Eddy" | "Reed" | "Rocko" | "Grandpa" => VoiceGender::Male,
            "Flo" | "Sandy" | "Shelley" | "Grandma" => VoiceGender::Female,
            _ => VoiceGender::Unspecified,
        },
    }
}

fn notice_from_event(event: SpeechEvent) -> Option<SpeechNotice> {
    match event {
        SpeechEvent::DidFinish(utterance) | SpeechEvent::DidCancel(utterance) => {
            Some(SpeechNotice::Finished {
                pitch: utterance.pitch_multiplier(),
            })
        }
        _ => None,
    }
}

/// A near-inaudible pitch multiplier used as a unique id for one utterance.
/// The macOS delegate callbacks resolve SSML to plain text, so the speech string
/// cannot identify a replay of the same sentence; the pitch value survives in
/// every callback and does.
pub fn utterance_pitch(generation: u64) -> f32 {
    1.0 + (generation % 1_000) as f32 * 1.0e-6
}

/// Build one natural-language SSML utterance for a whole sentence, used when
/// Sync Cursor is off. Punctuation is spoken; English words get word spaces.
pub fn sentence_ssml(tokens: &[Token], punctuation: &[Punctuation], prosody_rate: &str) -> String {
    let mut body = String::new();
    let mut punctuation_index = 0;
    for local in 0..=tokens.len() {
        let mut punctuation_here = false;
        while punctuation_index < punctuation.len() && punctuation[punctuation_index].after == local
        {
            push_escaped_text(&mut body, &punctuation[punctuation_index].text);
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
            push_escaped_text(&mut body, &tokens[local].text);
        }
    }
    format!("<speak><prosody rate=\"{prosody_rate}\">{body}</prosody></speak>")
}

/// Build the SSML for a single character or English word.
pub fn single_ssml(text: &str, prosody_rate: &str) -> String {
    let mut body = String::new();
    push_escaped_text(&mut body, text);
    format!("<speak><prosody rate=\"{prosody_rate}\">{body}</prosody></speak>")
}

fn push_escaped_text(out: &mut String, text: &str) {
    for ch in text.chars() {
        push_escaped(out, ch);
    }
}

fn push_escaped(out: &mut String, ch: char) {
    match ch {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        '\'' => out.push_str("&apos;"),
        _ => out.push(ch),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pinyin::build_sentence;

    #[test]
    fn natural_sentence_keeps_english_spacing_and_punctuation() {
        let sentence = build_sentence("Hello world 你好。");
        let ssml = sentence_ssml(&sentence.tokens, &sentence.punctuation, "125%");
        assert_eq!(
            ssml,
            "<speak><prosody rate=\"125%\">Hello world 你好。</prosody></speak>"
        );
    }

    #[test]
    fn special_characters_are_escaped() {
        assert_eq!(
            single_ssml("&<", "100%"),
            "<speak><prosody rate=\"100%\">&amp;&lt;</prosody></speak>"
        );
    }

    #[test]
    fn finished_notices_carry_the_utterance_pitch() {
        let utterance = SpeechUtterance::new("今天").with_pitch_multiplier(1.000001);
        let pitch = 1.000001_f32;

        assert!(notice_from_event(SpeechEvent::DidStart(utterance.clone())).is_none());
        match notice_from_event(SpeechEvent::DidFinish(utterance)) {
            Some(SpeechNotice::Finished { pitch: got }) => assert_eq!(got, pitch),
            other => panic!("unexpected notice: {other:?}"),
        }
    }

    #[test]
    fn utterance_pitch_is_unique_for_recent_utterances() {
        assert_ne!(utterance_pitch(1), utterance_pitch(2));
        assert_ne!(utterance_pitch(1), utterance_pitch(1_000));
        assert_eq!(utterance_pitch(1), utterance_pitch(1_001));
    }
}
