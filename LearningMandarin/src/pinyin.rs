//! Turns a Chinese/English sentence into table columns and punctuation gaps.

use character_converter::traditional_to_simplified;
use pinyin_pro::options::{NonZh, PinyinOptions, PinyinOutput, TypeMode};
use pinyin_pro::pinyin;
use rust_glass::Color;

/// The sentence limit, counted in Unicode characters including punctuation.
pub const MAX_CHARS: usize = 120;

/// Mandarin's four tones plus the neutral tone and "not a Mandarin syllable".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    First,
    Second,
    Third,
    Fourth,
    Neutral,
    None,
}

impl Tone {
    /// Tone number from `pinyin_pro`: 1–4, 0 for neutral, anything else unknown.
    pub fn from_number(number: i64) -> Self {
        match number {
            1 => Self::First,
            2 => Self::Second,
            3 => Self::Third,
            4 => Self::Fourth,
            0 => Self::Neutral,
            _ => Self::None,
        }
    }

    /// Colour used for the Pinyin, character and tone contour.
    pub fn color(self, dark: bool) -> Color {
        if dark {
            match self {
                Self::First => Color::hex(0xFF7B72),
                Self::Second => Color::hex(0xFFB454),
                Self::Third => Color::hex(0x5FD39B),
                Self::Fourth => Color::hex(0x6FB6FF),
                Self::Neutral => Color::hex(0xA6A6AD),
                Self::None => Color::gray(0.72),
            }
        } else {
            match self {
                Self::First => Color::hex(0xD9534F),
                Self::Second => Color::hex(0xE09A2D),
                Self::Third => Color::hex(0x2E9E6B),
                Self::Fourth => Color::hex(0x2E6DA4),
                Self::Neutral => Color::hex(0x8A8A8E),
                Self::None => Color::gray(0.42),
            }
        }
    }
}

/// What a table column holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Hanzi,
    English,
}

/// One column of a tone table: a Chinese character or a complete English word.
#[derive(Clone, Debug)]
pub struct Token {
    pub text: String,
    pub pinyin: String,
    pub tone: Tone,
    pub kind: TokenKind,
}

impl Token {
    pub fn is_english(&self) -> bool {
        self.kind == TokenKind::English
    }

    pub fn has_tone_mark(&self) -> bool {
        !self.pinyin.is_empty()
    }

    pub fn color(&self, dark: bool) -> Color {
        match self.kind {
            TokenKind::Hanzi => self.tone.color(dark),
            TokenKind::English => {
                if dark {
                    Color::gray(0.95)
                } else {
                    Color::gray(0.18)
                }
            }
        }
    }
}

/// Punctuation that sits in the gap after `after` table columns. It never takes
/// a column of its own. Consecutive punctuation shares one gap.
#[derive(Clone, Debug)]
pub struct Punctuation {
    pub text: String,
    /// Number of table tokens before this punctuation.
    pub after: usize,
    /// True when this gap contains `.`, `。`, `?` or `!`.
    pub sentence_end: bool,
}

/// The parsed sentence: columns plus the punctuation that belongs in their gaps.
#[derive(Clone, Debug, Default)]
pub struct ParsedSentence {
    pub tokens: Vec<Token>,
    pub punctuation: Vec<Punctuation>,
}

/// Punctuation belonging to the sentence that starts at `start` and ends at
/// `end` (both token indices), rebased so the sentence's first token is 0.
pub fn punctuation_for_range(
    punctuation: &[Punctuation],
    start: usize,
    end: usize,
) -> Vec<Punctuation> {
    punctuation
        .iter()
        .filter_map(|group| {
            let include = if start == 0 {
                group.after <= end
            } else {
                group.after > start && group.after <= end
            };
            include.then(|| Punctuation {
                text: group.text.clone(),
                after: group.after.saturating_sub(start),
                sentence_end: group.sentence_end,
            })
        })
        .collect()
}

/// Text for one utterance per column. Leading punctuation is included with the
/// first column, and each column carries the punctuation that follows it. This
/// lets voices without bookmark callbacks speak a whole sentence with an exact
/// start event per column.
pub fn column_speech_texts(tokens: &[Token], punctuation: &[Punctuation]) -> Vec<String> {
    let mut prefix = vec![String::new(); tokens.len()];
    let mut suffix = vec![String::new(); tokens.len()];
    for group in punctuation {
        if group.after == 0 {
            if let Some(first) = prefix.first_mut() {
                first.push_str(&group.text);
            }
        } else if group.after <= tokens.len()
            && let Some(previous) = suffix.get_mut(group.after - 1)
        {
            previous.push_str(&group.text);
        }
    }
    tokens
        .iter()
        .zip(prefix)
        .zip(suffix)
        .map(|((token, prefix), suffix)| format!("{prefix}{}{suffix}", token.text))
        .collect()
}

/// Token ranges for each sentence, split at sentence-ending punctuation.
pub fn sentence_ranges(token_count: usize, punctuation: &[Punctuation]) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut start = 0;
    for group in punctuation {
        if group.sentence_end {
            let end = group.after.min(token_count);
            if end > start {
                ranges.push((start, end));
            }
            start = start.max(end);
        }
    }
    if start < token_count {
        ranges.push((start, token_count));
    }
    ranges
}

/// Truncate to at most `max` Unicode scalar values.
pub fn truncate_chars(input: &str, max: usize) -> String {
    input.chars().take(max).collect()
}

/// Convert a sentence into columns plus punctuation gaps.
///
/// A Chinese character is one column. A run of ASCII letters/digits is one
/// English-word column. Spaces are ignored (and therefore removed between
/// Chinese characters); spaces and punctuation separate English words. Every
/// other character is punctuation and is placed in the gap before/after the
/// surrounding columns, never in a column.
///
/// Traditional input is converted to Simplified only for dictionary lookup;
/// the original character is kept for display. The Pinyin uses citation tones
/// (tone sandhi is disabled), so the mark under a character matches the
/// character's dictionary reading rather than a running-speech variant.
pub fn build_sentence(input: &str) -> ParsedSentence {
    let original: Vec<char> = input.chars().collect();
    if original.is_empty() {
        return ParsedSentence::default();
    }

    let converted = traditional_to_simplified(input);
    let simplified = if converted.chars().count() == original.len() {
        converted.into_owned()
    } else {
        aligned_simplified(&original, converted.as_ref())
    };

    let options = |type_mode| PinyinOptions {
        type_mode,
        non_zh: NonZh::Spaced,
        tone_sandhi: false,
        ..Default::default()
    };

    let info = match pinyin(&simplified, options(TypeMode::All)) {
        PinyinOutput::All(items) if items.len() == original.len() => items,
        _ => fallback_per_char(&original, &options),
    };

    let mut out = ParsedSentence::default();
    let mut english = String::new();
    let mut punctuation_text = String::new();
    let mut punctuation_sentence_end = false;

    for (ch, item) in original.iter().copied().zip(info) {
        if ch.is_whitespace() {
            flush_english(&mut out.tokens, &mut english);
            continue;
        }
        if item.is_zh {
            flush_english(&mut out.tokens, &mut english);
            flush_punctuation(
                &mut out.punctuation,
                out.tokens.len(),
                &mut punctuation_text,
                &mut punctuation_sentence_end,
            );
            let pinyin = if !item.pinyin.is_empty() {
                item.pinyin
            } else {
                String::new()
            };
            let tone = if !pinyin.is_empty() {
                Tone::from_number(item.num)
            } else {
                Tone::None
            };
            out.tokens.push(Token {
                text: ch.to_string(),
                pinyin,
                tone,
                kind: TokenKind::Hanzi,
            });
        } else if ch.is_ascii_alphanumeric() {
            flush_punctuation(
                &mut out.punctuation,
                out.tokens.len(),
                &mut punctuation_text,
                &mut punctuation_sentence_end,
            );
            english.push(ch);
        } else {
            flush_english(&mut out.tokens, &mut english);
            punctuation_text.push(ch);
            punctuation_sentence_end |= is_sentence_end(ch);
        }
    }
    flush_english(&mut out.tokens, &mut english);
    flush_punctuation(
        &mut out.punctuation,
        out.tokens.len(),
        &mut punctuation_text,
        &mut punctuation_sentence_end,
    );
    out
}

fn flush_english(tokens: &mut Vec<Token>, english: &mut String) {
    if english.is_empty() {
        return;
    }
    let word = std::mem::take(english);
    tokens.push(Token {
        text: word,
        pinyin: String::new(),
        tone: Tone::None,
        kind: TokenKind::English,
    });
}

fn flush_punctuation(
    punctuation: &mut Vec<Punctuation>,
    after: usize,
    text: &mut String,
    sentence_end: &mut bool,
) {
    if text.is_empty() {
        return;
    }
    punctuation.push(Punctuation {
        text: std::mem::take(text),
        after,
        sentence_end: std::mem::replace(sentence_end, false),
    });
}

fn is_sentence_end(ch: char) -> bool {
    matches!(ch, '.' | '。' | '?' | '!' | '？' | '！')
}

/// If a phrase-level Traditional→Simplified conversion changes the number of
/// characters, fall back to a character-by-character mapping so columns stay
/// aligned with the user's text.
fn aligned_simplified(original: &[char], converted: &str) -> String {
    let mut out = String::with_capacity(original.len());
    for ch in original {
        let mut one = String::new();
        one.push(*ch);
        let single = traditional_to_simplified(&one);
        let mut chars = single.chars();
        match (chars.next(), chars.next()) {
            (Some(first), None) => out.push(first),
            _ => out.push(*ch),
        }
    }
    if out.chars().count() == original.len() {
        out
    } else {
        converted.to_string()
    }
}

/// Last-resort alignment when a whole-sentence prompt cannot be mapped.
fn fallback_per_char(
    original: &[char],
    options: &impl Fn(TypeMode) -> PinyinOptions,
) -> Vec<pinyin_pro::options::AllInfo> {
    original
        .iter()
        .map(|ch| {
            let mut single = String::new();
            single.push(*ch);
            match pinyin(&single, options(TypeMode::All)) {
                PinyinOutput::All(mut items) if !items.is_empty() => items.remove(0),
                _ => pinyin_pro::options::AllInfo {
                    origin: single,
                    pinyin: String::new(),
                    initial: String::new(),
                    final_: String::new(),
                    num: 0,
                    first: String::new(),
                    final_head: String::new(),
                    final_body: String::new(),
                    final_tail: String::new(),
                    is_zh: false,
                    polyphonic: Vec::new(),
                    in_zh_range: false,
                    result: String::new(),
                },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token_texts(sentence: &ParsedSentence) -> Vec<&str> {
        sentence
            .tokens
            .iter()
            .map(|token| token.text.as_str())
            .collect()
    }

    #[test]
    fn sample_matches_the_reference_picture() {
        let sentence = build_sentence("今天我跟朋友出去玩。");
        let pinyin: Vec<&str> = sentence.tokens.iter().map(|t| t.pinyin.as_str()).collect();
        assert_eq!(
            pinyin,
            [
                "jīn", "tiān", "wǒ", "gēn", "péng", "yǒu", "chū", "qù", "wán"
            ]
        );
        let tones: Vec<Tone> = sentence.tokens.iter().map(|t| t.tone).collect();
        assert_eq!(
            tones,
            [
                Tone::First,
                Tone::First,
                Tone::Third,
                Tone::First,
                Tone::Second,
                Tone::Third,
                Tone::First,
                Tone::Fourth,
                Tone::Second
            ]
        );
        assert_eq!(sentence.punctuation.len(), 1);
        assert_eq!(sentence.punctuation[0].text, "。");
        assert_eq!(sentence.punctuation[0].after, 9);
        assert!(sentence.punctuation[0].sentence_end);
    }

    #[test]
    fn traditional_text_keeps_its_characters_and_contextual_readings() {
        let sentence = build_sentence("我們一起去銀行");
        assert_eq!(
            sentence
                .tokens
                .iter()
                .map(|t| t.text.as_str())
                .collect::<String>(),
            "我們一起去銀行"
        );
        assert_eq!(sentence.tokens[1].pinyin, "men");
        assert_eq!(sentence.tokens[2].pinyin, "yī");
        assert_eq!(sentence.tokens[3].pinyin, "qǐ");
        assert_eq!(sentence.tokens[5].pinyin, "yín");
        assert_eq!(sentence.tokens[6].pinyin, "háng");
    }

    #[test]
    fn punctuation_goes_in_gaps_and_never_takes_a_column() {
        let sentence = build_sentence("你好，世界！");
        assert_eq!(token_texts(&sentence), ["你", "好", "世", "界"]);
        assert_eq!(sentence.punctuation.len(), 2);
        assert_eq!(sentence.punctuation[0].text, "，");
        assert_eq!(sentence.punctuation[0].after, 2);
        assert!(!sentence.punctuation[0].sentence_end);
        assert_eq!(sentence.punctuation[1].text, "！");
        assert_eq!(sentence.punctuation[1].after, 4);
        assert!(sentence.punctuation[1].sentence_end);
    }

    #[test]
    fn english_words_are_one_column_each_without_pinyin_or_tone() {
        let sentence = build_sentence("Hello, world! I love 你.");
        assert_eq!(
            token_texts(&sentence),
            ["Hello", "world", "I", "love", "你"]
        );
        assert_eq!(sentence.tokens[0].kind, TokenKind::English);
        assert!(sentence.tokens[0].pinyin.is_empty());
        assert_eq!(sentence.tokens[0].tone, Tone::None);
        assert_eq!(sentence.tokens[4].text, "你");
        assert_eq!(sentence.tokens[4].tone, Tone::Third);
        assert_eq!(sentence.punctuation.len(), 3);
        assert_eq!(sentence.punctuation[0].text, ",");
        assert_eq!(sentence.punctuation[0].after, 1);
        assert_eq!(sentence.punctuation[1].text, "!");
        assert_eq!(sentence.punctuation[1].after, 2);
        assert!(sentence.punctuation[1].sentence_end);
        assert_eq!(sentence.punctuation[2].text, ".");
        assert_eq!(sentence.punctuation[2].after, 5);
        assert!(sentence.punctuation[2].sentence_end);
    }

    #[test]
    fn spaces_are_removed_for_chinese_and_separate_english_words() {
        let chinese = build_sentence("你 好 世 界");
        assert_eq!(token_texts(&chinese), ["你", "好", "世", "界"]);
        assert!(chinese.punctuation.is_empty());
        let english = build_sentence("Hello world");
        assert_eq!(token_texts(&english), ["Hello", "world"]);
        let mixed = build_sentence("我 love 你");
        assert_eq!(token_texts(&mixed), ["我", "love", "你"]);
    }

    #[test]
    fn sentence_ending_punctuation_splits_sentence_ranges() {
        let sentence = build_sentence("Hello. 你好！How are you?");
        assert_eq!(
            sentence_ranges(sentence.tokens.len(), &sentence.punctuation),
            vec![(0, 1), (1, 3), (3, 6)]
        );
        assert_eq!(sentence.punctuation.len(), 3);
        assert!(sentence.punctuation.iter().all(|p| p.sentence_end));
    }

    #[test]
    fn punctuation_for_a_sentence_excludes_the_previous_sentence_end() {
        let sentence = build_sentence("Hello. 你好！");
        let first = punctuation_for_range(&sentence.punctuation, 0, 1);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].text, ".");
        assert_eq!(first[0].after, 1);

        let second = punctuation_for_range(&sentence.punctuation, 1, 3);
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].text, "！");
        assert_eq!(second[0].after, 2);
    }

    #[test]
    fn column_speech_texts_keep_punctuation_with_the_preceding_column() {
        let sentence = build_sentence("Hello, 你好！");
        let punctuation = punctuation_for_range(&sentence.punctuation, 0, 3);
        assert_eq!(
            column_speech_texts(&sentence.tokens, &punctuation),
            ["Hello,", "你", "好！"]
        );
    }

    #[test]
    fn limit_and_table_count() {
        let long: String = "字".repeat(120);
        assert_eq!(
            truncate_chars(&"字".repeat(121), MAX_CHARS).chars().count(),
            120
        );
        let sentence = build_sentence(&long);
        assert_eq!(sentence.tokens.len(), 120);
        assert_eq!(sentence.tokens.len().div_ceil(12), 10);
    }
}
