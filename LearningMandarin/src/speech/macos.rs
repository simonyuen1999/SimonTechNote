//! macOS speech synthesis via AVSpeechSynthesizer, with one utterance per column.

use avspeechsynthesizer::prelude::*;

use crate::i18n::Language;
use crate::pinyin::{Punctuation, Token};
use crate::speech::{
    NoticeQueue, SpeechNotice, SpeechSpeed, UtteranceId, VoiceChoice, VoiceGender, VoiceMetadata,
    VoiceQuality, natural_speech_text,
};

pub(crate) type VoiceHandle = SpeechSynthesisVoice;

/// The platform engine, wrapped by the shared speech interface.
pub(crate) struct SpeechEngine {
    synth: SpeechSynthesizer,
}

impl SpeechEngine {
    pub(crate) fn new(notices: NoticeQueue) -> Result<(Self, Vec<VoiceChoice>, usize), String> {
        let mut synth = SpeechSynthesizer::new().map_err(|e| format!("無法啟動語音：{e}"))?;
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
        let default_voice_index = voices
            .iter()
            .position(|v| v.name == "Tingting" && v.language == "zh-CN")
            .or_else(|| voices.iter().position(|v| v.language == "zh-CN"))
            .unwrap_or(0);

        let inbox = notices;
        synth.set_event_handler(move |event| {
            if let Some(notice) = notice_from_event(event) {
                inbox.push(notice);
            }
        });
        Ok((Self { synth }, voices, default_voice_index))
    }

    pub(crate) fn poll_notices(&self, _notices: &NoticeQueue) {}

    pub(crate) fn stop(&self) {
        if self.synth.is_speaking() {
            let _ = self.synth.stop_speaking(SpeechBoundary::Immediate);
        }
    }

    pub(crate) fn speak_column(
        &self,
        text: &str,
        speed: SpeechSpeed,
        voice: &VoiceChoice,
        utterance: UtteranceId,
        language: Language,
    ) -> Result<(), String> {
        let ssml = single_ssml(text, speed.prosody_rate());
        self.speak_ssml(&ssml, &voice.handle, utterance_pitch(utterance), language)
    }

    pub(crate) fn speak_sentence(
        &self,
        tokens: &[Token],
        punctuation: &[Punctuation],
        speed: SpeechSpeed,
        voice: &VoiceChoice,
        utterance: UtteranceId,
        language: Language,
    ) -> Result<(), String> {
        let body = natural_speech_text(tokens, punctuation);
        let ssml = natural_sentence_ssml(&body, speed.prosody_rate());
        self.speak_ssml(&ssml, &voice.handle, utterance_pitch(utterance), language)
    }

    fn speak_ssml(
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

impl SpeechSpeed {
    fn prosody_rate(self) -> &'static str {
        match self {
            Self::Slow => "80%",
            Self::Normal => "125%",
            Self::Fast => "160%",
        }
    }
}

impl VoiceChoice {
    fn from_system(voice: SpeechSynthesisVoice) -> Self {
        let language = voice.language().to_string();
        let name = voice.name().to_string();
        let gender = infer_gender(&voice);
        let expressive = voice
            .traits()
            .contains(SpeechSynthesisVoiceTraits::IS_NOVELTY_VOICE);
        let quality = match voice.quality() {
            SpeechSynthesisVoiceQuality::Enhanced => VoiceQuality::Enhanced,
            SpeechSynthesisVoiceQuality::Premium => VoiceQuality::Premium,
            _ => VoiceQuality::Standard,
        };
        let metadata = VoiceMetadata {
            name,
            language,
            gender,
            quality,
            expressive,
        };
        VoiceChoice::new(voice, metadata)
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
                utterance: utterance_id_from_pitch(utterance.pitch_multiplier()),
            })
        }
        _ => None,
    }
}

/// A near-inaudible pitch multiplier used as a unique id for one utterance.
/// The macOS delegate callbacks resolve SSML to plain text, so the speech string
/// cannot identify a replay of the same sentence; the pitch value survives in
/// every callback and does.
fn utterance_pitch(utterance: UtteranceId) -> f32 {
    1.0 + (utterance.value() % 1_000) as f32 * 1.0e-6
}

fn utterance_id_from_pitch(pitch: f32) -> UtteranceId {
    let step = ((pitch - 1.0) * 1_000_000.0).round() as i64;
    UtteranceId::new(step.rem_euclid(1_000) as u64)
}

fn natural_sentence_ssml(body: &str, prosody_rate: &str) -> String {
    format!(
        "<speak><prosody rate=\"{prosody_rate}\">{}</prosody></speak>",
        escaped_text(body)
    )
}

/// Build the SSML for a single character or English word.
fn single_ssml(text: &str, prosody_rate: &str) -> String {
    format!(
        "<speak><prosody rate=\"{prosody_rate}\">{}</prosody></speak>",
        escaped_text(text)
    )
}

fn escaped_text(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pinyin::build_sentence;

    #[test]
    fn natural_sentence_keeps_english_spacing_and_punctuation() {
        let sentence = build_sentence("Hello world 你好。");
        let ssml = natural_sentence_ssml(
            &natural_speech_text(&sentence.tokens, &sentence.punctuation),
            "125%",
        );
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
    fn finished_notices_carry_the_utterance_id() {
        let id = UtteranceId::new(1);
        let utterance = SpeechUtterance::new("今天").with_pitch_multiplier(utterance_pitch(id));

        assert!(notice_from_event(SpeechEvent::DidStart(utterance.clone())).is_none());
        match notice_from_event(SpeechEvent::DidFinish(utterance)) {
            Some(SpeechNotice::Finished { utterance }) => assert_eq!(utterance, id),
            other => panic!("unexpected notice: {other:?}"),
        }
    }

    #[test]
    fn utterance_pitch_is_unique_for_recent_utterances() {
        assert_ne!(
            utterance_pitch(UtteranceId::new(1)),
            utterance_pitch(UtteranceId::new(2))
        );
        assert_ne!(
            utterance_pitch(UtteranceId::new(1)),
            utterance_pitch(UtteranceId::new(1_000))
        );
        assert_eq!(
            utterance_pitch(UtteranceId::new(1)),
            utterance_pitch(UtteranceId::new(1_001))
        );
    }
}
