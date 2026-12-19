//! Interface text for the two supported interface languages.

/// The language of the interface. (The sentence being studied can be in either
/// script regardless of this setting.)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Chinese,
    English,
}

impl Language {
    pub const OPTIONS: [&'static str; 2] = ["中文", "English"];

    pub fn index(self) -> usize {
        match self {
            Self::Chinese => 0,
            Self::English => 1,
        }
    }

    pub fn from_index(index: usize) -> Self {
        match index {
            0 => Self::Chinese,
            _ => Self::English,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Chinese => "普通話聲調",
            Self::English => "Mandarin Tone",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Chinese => {
                "貼上簡體或繁體中文句子，也可以混入英文詞語。按一下字或詞聽發音；按兩下或按「播放整句」聽所在的整句。"
            }
            Self::English => {
                "Paste a sentence in Simplified or Traditional Chinese, optionally with English words. Click a character or word to hear it; double-click or press Play sentence to hear its sentence."
            }
        }
    }

    pub fn input_hint(self) -> &'static str {
        match self {
            Self::Chinese => "貼上或輸入中英文句子（最多 120 個字元）",
            Self::English => "Paste or type a Chinese/English sentence (up to 120 characters)",
        }
    }

    pub fn play_sentence(self) -> &'static str {
        match self {
            Self::Chinese => "播放整句",
            Self::English => "Play sentence",
        }
    }

    pub fn stop(self) -> &'static str {
        match self {
            Self::Chinese => "停止",
            Self::English => "Stop",
        }
    }

    pub fn clear(self) -> &'static str {
        match self {
            Self::Chinese => "清除",
            Self::English => "Clear",
        }
    }

    pub fn voice(self) -> &'static str {
        match self {
            Self::Chinese => "語音",
            Self::English => "Voice",
        }
    }

    pub fn speed(self) -> &'static str {
        match self {
            Self::Chinese => "速度",
            Self::English => "Speed",
        }
    }

    pub fn speed_options(self) -> [&'static str; 3] {
        match self {
            Self::Chinese => ["慢", "正常", "快"],
            Self::English => ["Slow", "Normal", "Fast"],
        }
    }

    pub fn language_label(self) -> &'static str {
        match self {
            Self::Chinese => "語言",
            Self::English => "Language",
        }
    }

    pub fn appearance_label(self) -> &'static str {
        match self {
            Self::Chinese => "外觀",
            Self::English => "Appearance",
        }
    }

    pub fn appearance_options(self) -> [&'static str; 2] {
        match self {
            Self::Chinese => ["淺色", "深色"],
            Self::English => ["Light", "Dark"],
        }
    }
    pub fn sync_cursor_label(self) -> &'static str {
        match self {
            Self::Chinese => "同步游標",
            Self::English => "Sync Cursor",
        }
    }

    pub fn sync_cursor_changed_status(self) -> &'static str {
        match self {
            Self::Chinese => "已切換同步游標 — 請按「播放整句」。",
            Self::English => "Sync Cursor changed — press Play sentence.",
        }
    }

    pub fn count_line(self, count: usize, max: usize) -> String {
        match self {
            Self::Chinese => {
                format!("{count} / {max} 個字元 · 按一下字或詞聽發音 · 按兩下聽整句。")
            }
            Self::English => format!(
                "{count} / {max} characters · Click a character or word for its sound · Double-click to play its sentence."
            ),
        }
    }

    pub fn truncation_status(self, max: usize) -> String {
        match self {
            Self::Chinese => format!("只會使用前 {max} 個字元（標點和空格也計算在內）。"),
            Self::English => {
                format!("Only the first {max} characters are used (punctuation and spaces count).")
            }
        }
    }

    pub fn voice_changed_status(self) -> &'static str {
        match self {
            Self::Chinese => "已切換語音 — 請按「播放整句」聽新語音。",
            Self::English => "Voice changed — press Play sentence to hear the new voice.",
        }
    }

    pub fn speed_changed_status(self) -> &'static str {
        match self {
            Self::Chinese => "已切換速度 — 請按「播放整句」聽新速度。",
            Self::English => "Speed changed — press Play sentence to hear the new speed.",
        }
    }

    pub fn nothing_to_read(self) -> &'static str {
        match self {
            Self::Chinese => "沒有可朗讀的內容。",
            Self::English => "Nothing to read.",
        }
    }

    pub fn no_voice(self) -> &'static str {
        match self {
            Self::Chinese => "沒有可用的普通話語音。",
            Self::English => "No Mandarin voice is available.",
        }
    }

    pub fn empty_heading(self) -> &'static str {
        match self {
            Self::Chinese => "貼上一句開始",
            Self::English => "Paste a sentence to begin",
        }
    }

    pub fn empty_body(self) -> &'static str {
        match self {
            Self::Chinese => {
                "表格會顯示拼音、中文字、英文詞和聲調符號 — 每表十二欄，標點放在欄與欄之間。"
            }
            Self::English => {
                "The table shows Pinyin, Chinese characters, English words, and tone contours — twelve columns per table, with punctuation in the gaps."
            }
        }
    }

    pub fn empty_note(self) -> &'static str {
        match self {
            Self::Chinese => "簡體或繁體中文，以及英文詞語都可以。",
            Self::English => {
                "Simplified and Traditional Chinese, plus English words, are accepted."
            }
        }
    }

    pub fn speech_markup_error(self) -> &'static str {
        match self {
            Self::Chinese => "語音標記無效",
            Self::English => "Invalid speech markup",
        }
    }

    pub fn speech_start_error(self) -> &'static str {
        match self {
            Self::Chinese => "語音無法啟動",
            Self::English => "Speech failed to start",
        }
    }
}
