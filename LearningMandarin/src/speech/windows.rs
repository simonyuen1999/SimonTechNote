//! Windows speech synthesis via the local Speech API (SAPI) `ISpVoice`.

use std::sync::Mutex;

use windows::Win32::Media::Speech::{
    ISpDataKey, ISpNotifySink, ISpNotifySink_Impl, ISpObjectToken, ISpObjectTokenCategory,
    ISpVoice, SPCAT_VOICES, SPEI_END_INPUT_STREAM, SPEVENT, SPF_ASYNC, SPF_IS_NOT_XML,
    SPF_PURGEBEFORESPEAK, SpObjectTokenCategory, SpVoice,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize,
};
use windows::core::{HSTRING, PCWSTR, PWSTR, implement, w};

use crate::i18n::Language;
use crate::pinyin::{Punctuation, Token};
use crate::speech::{
    NoticeQueue, SpeechNotice, SpeechSpeed, UtteranceId, VoiceChoice, VoiceGender, VoiceMetadata,
    VoiceQuality, natural_speech_text,
};

pub(crate) type VoiceHandle = ISpObjectToken;

const END_STREAM_EVENT_ID: i32 = SPEI_END_INPUT_STREAM.0;
// SPFEI() from sapi.h adds the two reserved flag-check bits to the event bit.
const SPFEI_FLAGCHECK: u64 = (1u64 << 30) | (1u64 << 33);
const END_STREAM_INTEREST: u64 = (1u64 << END_STREAM_EVENT_ID) | SPFEI_FLAGCHECK;
const EVENT_BATCH: usize = 16;
const SPERR_NOT_FOUND: i32 = 0x8004503A_u32 as i32;

struct ActiveUtterance {
    stream: u32,
    utterance: UtteranceId,
}

/// Keeps the COM apartment alive for as long as the SAPI voice exists.
struct ComApartment;

impl ComApartment {
    fn init() -> Result<Self, String> {
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if hr.is_ok() {
            Ok(Self)
        } else {
            Err(format!("無法啟動 Windows 語音服務：{hr:?}"))
        }
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

/// SAPI calls this from its worker thread when an event is queued. Reading the
/// event queue happens later on the UI thread in `poll_notices`.
#[implement(ISpNotifySink)]
struct SpeechNotifySink {
    notices: NoticeQueue,
}

impl ISpNotifySink_Impl for SpeechNotifySink_Impl {
    fn Notify(&self) -> windows::core::Result<()> {
        self.notices.wake();
        Ok(())
    }
}

/// The platform engine, wrapped by the shared speech interface.
pub(crate) struct SpeechEngine {
    // Field order matters: release the COM voice before uninitialising the
    // apartment in `_com`.
    voice: ISpVoice,
    active: Mutex<Option<ActiveUtterance>>,
    // Keep our notification sink alive independently of the voice's reference.
    _sink: ISpNotifySink,
    _com: ComApartment,
}

impl SpeechEngine {
    pub(crate) fn new(notices: NoticeQueue) -> Result<(Self, Vec<VoiceChoice>, usize), String> {
        let com = ComApartment::init()?;
        let voice: ISpVoice = unsafe { CoCreateInstance(&SpVoice, None, CLSCTX_ALL) }
            .map_err(|e| format!("無法啟動語音：{e}"))?;
        let mut voices = enumerate_voices()?;
        voices.sort_by_key(|voice| {
            let locale_rank = match voice.language.as_str() {
                "zh-CN" => 0,
                "zh-TW" => 1,
                _ => 2,
            };
            (locale_rank, voice.name.clone())
        });
        if voices.is_empty() {
            return Err(
                "未安裝普通話系統語音。請在 Windows「設定」→「時間與語言」→「語言與地區」中加入中文語音，然後重新啟動。"
                    .into(),
            );
        }
        let default_voice_index = voices
            .iter()
            .position(|voice| voice.language == "zh-CN")
            .unwrap_or(0);

        let sink: ISpNotifySink = SpeechNotifySink { notices }.into();
        unsafe {
            voice
                .SetInterest(END_STREAM_INTEREST, END_STREAM_INTEREST)
                .map_err(|e| format!("無法設定系統語音事件：{e}"))?;
            voice
                .SetNotifySink(&sink)
                .map_err(|e| format!("無法設定系統語音通知：{e}"))?;
        }

        Ok((
            Self {
                voice,
                active: Mutex::new(None),
                _sink: sink,
                _com: com,
            },
            voices,
            default_voice_index,
        ))
    }

    pub(crate) fn poll_notices(&self, notices: &NoticeQueue) {
        let waiting = self
            .lock_active()
            .as_ref()
            .map(|active| (active.stream, active.utterance));
        let Some((waiting_stream, waiting_utterance)) = waiting else {
            // Discard events that belong to a stopped utterance.
            self.read_events(|_| {});
            return;
        };
        let mut finished = None;
        self.read_events(|event| {
            if is_end_of_stream(event, waiting_stream) {
                finished = Some(waiting_utterance);
            }
        });
        if let Some(utterance) = finished {
            *self.lock_active() = None;
            notices.push(SpeechNotice::Finished { utterance });
        }
    }

    pub(crate) fn stop(&self) {
        *self.lock_active() = None;
        let flags = (SPF_ASYNC.0 | SPF_PURGEBEFORESPEAK.0) as u32;
        // A null string with PURGEBEFORESPEAK cancels queued/current speech.
        let _ = unsafe { self.voice.Speak(PCWSTR::null(), flags, None) };
    }

    pub(crate) fn speak_column(
        &self,
        text: &str,
        speed: SpeechSpeed,
        voice: &VoiceChoice,
        utterance: UtteranceId,
        language: Language,
    ) -> Result<(), String> {
        self.speak_text(text, speed, voice, utterance, language)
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
        let text = natural_speech_text(tokens, punctuation);
        self.speak_text(&text, speed, voice, utterance, language)
    }

    fn speak_text(
        &self,
        text: &str,
        speed: SpeechSpeed,
        voice: &VoiceChoice,
        utterance: UtteranceId,
        language: Language,
    ) -> Result<(), String> {
        let text = HSTRING::from(text);
        let flags = (SPF_ASYNC.0 | SPF_IS_NOT_XML.0 | SPF_PURGEBEFORESPEAK.0) as u32;
        let mut stream = 0u32;
        let configured = unsafe {
            self.voice
                .SetVoice(&voice.handle)
                .and_then(|_| self.voice.SetRate(speed.sapi_rate()))
        };
        if let Err(error) = configured {
            *self.lock_active() = None;
            return Err(speech_start_error(language, &error));
        }
        match unsafe { self.voice.Speak(&text, flags, Some(&mut stream)) } {
            Ok(()) => {
                *self.lock_active() = Some(ActiveUtterance { stream, utterance });
                Ok(())
            }
            Err(error) => {
                *self.lock_active() = None;
                Err(speak_error(language, &error))
            }
        }
    }

    fn read_events(&self, mut visit: impl FnMut(&SPEVENT)) {
        let mut events = [SPEVENT::default(); EVENT_BATCH];
        loop {
            let mut fetched = 0u32;
            let result = unsafe {
                self.voice
                    .GetEvents(EVENT_BATCH as u32, events.as_mut_ptr(), &mut fetched)
            };
            if result.is_err() || fetched == 0 {
                break;
            }
            let count = (fetched as usize).min(EVENT_BATCH);
            for event in &events[..count] {
                visit(event);
            }
            if count < EVENT_BATCH {
                break;
            }
        }
    }

    fn lock_active(&self) -> std::sync::MutexGuard<'_, Option<ActiveUtterance>> {
        self.active
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl SpeechSpeed {
    fn sapi_rate(self) -> i32 {
        match self {
            Self::Slow => -3,
            Self::Normal => 0,
            Self::Fast => 3,
        }
    }
}

fn speech_start_error(language: Language, error: &windows::core::Error) -> String {
    format!("{}: {error}", language.speech_start_error())
}

fn speak_error(language: Language, error: &windows::core::Error) -> String {
    let base = speech_start_error(language, error);
    if error.code().0 != SPERR_NOT_FOUND {
        return base;
    }
    let hint = match language {
        Language::Chinese => {
            "Windows 找不到可用的音訊輸出。請從一般桌面工作階段直接執行程式，不要在低完整性或沙箱環境中啟動。"
        }
        Language::English => {
            "Windows could not open an audio output. Run the app directly from a normal desktop session, not from a low-integrity or sandboxed process."
        }
    };
    format!("{base} — {hint}")
}

fn enumerate_voices() -> Result<Vec<VoiceChoice>, String> {
    let category: ISpObjectTokenCategory =
        unsafe { CoCreateInstance(&SpObjectTokenCategory, None, CLSCTX_ALL) }
            .map_err(|e| format!("無法讀取系統語音：{e}"))?;
    let enumerator = unsafe {
        category
            .SetId(SPCAT_VOICES, false)
            .and_then(|_| category.EnumTokens(PCWSTR::null(), PCWSTR::null()))
    }
    .map_err(|e| format!("無法讀取系統語音：{e}"))?;

    let mut count = 0u32;
    unsafe { enumerator.GetCount(&mut count) }.map_err(|e| format!("無法讀取系統語音：{e}"))?;
    let mut voices = Vec::new();
    for index in 0..count {
        let Ok(token) = (unsafe { enumerator.Item(index) }) else {
            continue;
        };
        let Some(language) = voice_language(&token) else {
            continue;
        };
        if language != "zh-CN" && language != "zh-TW" {
            continue;
        }
        let name = token_string(&token, w!("Name"))
            .filter(|name| !name.is_empty())
            .or_else(|| token_id(&token))
            .unwrap_or_else(|| "Windows voice".to_string());
        let gender = match token_string(&token, w!("Gender"))
            .map(|gender| gender.to_ascii_lowercase())
            .as_deref()
        {
            Some("female") => VoiceGender::Female,
            Some("male") => VoiceGender::Male,
            _ => VoiceGender::Unspecified,
        };
        let metadata = VoiceMetadata {
            name,
            language: language.to_string(),
            gender,
            quality: VoiceQuality::Standard,
            expressive: false,
        };
        voices.push(VoiceChoice::new(token, metadata));
    }
    Ok(voices)
}

fn voice_language(token: &ISpObjectToken) -> Option<&'static str> {
    let raw = token_string(token, w!("Language"))?;
    parse_voice_language(&raw)
}

fn parse_voice_language(raw: &str) -> Option<&'static str> {
    for part in raw.split(|ch| ch == ';' || ch == ',') {
        let value = part.trim().to_ascii_lowercase().replace('_', "-");
        match value.as_str() {
            "zh-cn" | "zh-hans-cn" => return Some("zh-CN"),
            "zh-tw" | "zh-hant-tw" => return Some("zh-TW"),
            _ => {}
        }
        let hex = value.strip_prefix("0x").unwrap_or(&value);
        let lcid = u32::from_str_radix(hex, 16)
            .ok()
            .or_else(|| value.parse::<u32>().ok());
        match lcid {
            Some(0x0804) => return Some("zh-CN"),
            Some(0x0404) => return Some("zh-TW"),
            _ => {}
        }
    }
    None
}

fn token_string(token: &ISpObjectToken, key: PCWSTR) -> Option<String> {
    if let Ok(attributes) = unsafe { token.OpenKey(w!("Attributes")) } {
        if let Some(value) = data_key_string(&attributes, key) {
            return Some(value);
        }
    }
    data_key_string(token, key)
}

fn data_key_string(key: &ISpDataKey, name: PCWSTR) -> Option<String> {
    let value: PWSTR = unsafe { key.GetStringValue(name) }.ok()?;
    let text = unsafe { value.to_string() }.ok();
    unsafe { CoTaskMemFree(Some(value.0 as *const _)) };
    text
}

fn token_id(token: &ISpObjectToken) -> Option<String> {
    let value = unsafe { token.GetId() }.ok()?;
    let text = unsafe { value.to_string() }.ok();
    unsafe { CoTaskMemFree(Some(value.0 as *const _)) };
    text
}

fn is_end_of_stream(event: &SPEVENT, stream: u32) -> bool {
    // SPEVENT packs the event id in the low 16 bits and the parameter type in
    // the high 16 bits.
    (event._bitfield & 0xFFFF) == END_STREAM_EVENT_ID && event.ulStreamNum == stream
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pinyin::build_sentence;
    use std::thread;
    use std::time::{Duration, Instant};

    #[test]
    fn sapi_rate_mapping_has_three_distinct_paces() {
        assert_eq!(SpeechSpeed::Slow.sapi_rate(), -3);
        assert_eq!(SpeechSpeed::Normal.sapi_rate(), 0);
        assert_eq!(SpeechSpeed::Fast.sapi_rate(), 3);
        assert!(SpeechSpeed::Slow.sapi_rate() < SpeechSpeed::Normal.sapi_rate());
        assert!(SpeechSpeed::Normal.sapi_rate() < SpeechSpeed::Fast.sapi_rate());
    }

    #[test]
    fn voice_language_accepts_lcid_and_bcp47_attributes() {
        assert_eq!(parse_voice_language("804"), Some("zh-CN"));
        assert_eq!(parse_voice_language("409;404"), Some("zh-TW"));
        assert_eq!(parse_voice_language("zh-CN"), Some("zh-CN"));
        assert_eq!(parse_voice_language("zh_TW"), Some("zh-TW"));
        assert_eq!(parse_voice_language("C04"), None);
        assert_eq!(parse_voice_language("409"), None);
    }

    #[test]
    fn end_stream_matches_only_its_event_type_and_stream_number() {
        let event = SPEVENT {
            _bitfield: END_STREAM_EVENT_ID,
            ulStreamNum: 17,
            ..Default::default()
        };
        assert!(is_end_of_stream(&event, 17));
        assert!(!is_end_of_stream(&event, 18));

        let other_event = SPEVENT {
            _bitfield: 1,
            ulStreamNum: 17,
            ..Default::default()
        };
        assert!(!is_end_of_stream(&other_event, 17));

        let with_param_type = SPEVENT {
            _bitfield: END_STREAM_EVENT_ID
                | (windows::Win32::Media::Speech::SPET_LPARAM_IS_TOKEN.0 << 16),
            ulStreamNum: 17,
            ..Default::default()
        };
        assert!(is_end_of_stream(&with_param_type, 17));
    }

    #[test]
    fn sapi_enumerates_mandarin_voices_and_prefers_mainland_chinese() {
        let engine = crate::speech::SpeechEngine::new().expect("a Mandarin SAPI voice");
        assert!(!engine.voices().is_empty());
        assert!(engine.default_voice_index() < engine.voices().len());
        assert!(
            engine
                .voices()
                .iter()
                .all(|voice| matches!(voice.language.as_str(), "zh-CN" | "zh-TW"))
        );
        assert!(
            engine
                .voices()
                .iter()
                .all(|voice| !voice.label(Language::Chinese).is_empty()
                    && !voice.label(Language::English).is_empty())
        );
        if engine
            .voices()
            .iter()
            .any(|voice| voice.language == "zh-CN")
        {
            assert_eq!(
                engine.voices()[engine.default_voice_index()].language,
                "zh-CN"
            );
        }
    }

    fn wait_for_finish(
        engine: &crate::speech::SpeechEngine,
        expected: UtteranceId,
        timeout: Duration,
    ) -> Duration {
        let started = Instant::now();
        while started.elapsed() < timeout {
            for notice in engine.drain_notices() {
                let SpeechNotice::Finished { utterance } = notice;
                if utterance == expected {
                    return started.elapsed();
                }
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("timed out waiting for utterance {expected:?}");
    }

    #[test]
    #[ignore = "requires an audible Windows desktop session with a Mandarin voice"]
    fn sapi_speaks_natural_sentences_at_all_three_speeds_and_stops_cleanly() {
        let _speaker = crate::speech::SPEECH_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let engine = crate::speech::SpeechEngine::new().expect("a Mandarin SAPI voice");
        let voice = engine.voices()[engine.default_voice_index()].clone();
        let sentence = build_sentence("今天天氣很好，我們一起學習普通話。");

        let measure = |speed, id| {
            let utterance = UtteranceId::new(id);
            engine
                .speak_sentence(
                    &sentence.tokens,
                    &sentence.punctuation,
                    speed,
                    &voice,
                    utterance,
                    Language::Chinese,
                )
                .expect("start natural sentence");
            wait_for_finish(&engine, utterance, Duration::from_secs(20))
        };
        let slow = measure(SpeechSpeed::Slow, 1);
        let normal = measure(SpeechSpeed::Normal, 2);
        let fast = measure(SpeechSpeed::Fast, 3);
        println!("SAPI sentence durations: slow={slow:?} normal={normal:?} fast={fast:?}");
        assert!(
            slow > normal + Duration::from_millis(150),
            "Slow should be measurably slower than Normal: slow={slow:?} normal={normal:?}"
        );
        assert!(
            fast + Duration::from_millis(150) < normal,
            "Fast should be measurably faster than Normal: fast={fast:?} normal={normal:?}"
        );

        engine
            .speak_sentence(
                &sentence.tokens,
                &sentence.punctuation,
                SpeechSpeed::Slow,
                &voice,
                UtteranceId::new(4),
                Language::Chinese,
            )
            .expect("start sentence to stop");
        thread::sleep(Duration::from_millis(200));
        engine.stop();
        thread::sleep(Duration::from_millis(400));
        assert!(
            engine.drain_notices().is_empty(),
            "Stop must not leave a finish notice for the cancelled sentence"
        );

        engine
            .speak_column(
                "Hello",
                SpeechSpeed::Normal,
                &voice,
                UtteranceId::new(5),
                Language::English,
            )
            .expect("start English word");
        wait_for_finish(&engine, UtteranceId::new(5), Duration::from_secs(10));
    }
}
