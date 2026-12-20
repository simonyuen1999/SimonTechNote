//! 普通話聲調 — 一個用來閱讀拼音與聲調的 Rust Glass 應用程式。

mod i18n;
mod pinyin;
pub mod speech;

pub use i18n::Language;

use std::time::Duration;

use rust_glass::Painter;
use rust_glass::context::Cursor;
use rust_glass::prelude::*;
use rust_glass::winit::window::{Theme as WindowTheme, Window};

use pinyin::{
    MAX_CHARS, Punctuation, Token, Tone, build_sentence, column_speech_texts,
    punctuation_for_range, sentence_ranges, truncate_chars,
};
use speech::{SpeechEngine, SpeechNotice, SpeechSpeed, UtteranceId};

const COLUMNS: usize = 12;
const CELL_HEIGHT: f32 = 104.0;
const GRID_GAP: f32 = 18.0;
/// Cards in the table scroll area use the default 10-point spacing.
const TABLE_SPACING: f32 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlayMode {
    Single,
    Sentence,
}

struct Playback {
    /// Identifies every utterance belonging to this playback run.
    utterance: UtteranceId,
    mode: PlayMode,
    /// First column of this utterance.
    token_start: usize,
    /// For sentence playback, one utterance per column is started after the
    /// previous column finishes. The cursor is set before each utterance.
    sequence: Option<ColumnSequence>,
}

/// The remaining columns of a sentence playback.
struct ColumnSequence {
    texts: Vec<String>,
    next: usize,
}

/// A single click waits briefly so that the first click of a double click does
/// not start a word before the sentence. The delay matches rust-glass's
/// double-click window.
#[derive(Clone, Copy)]
struct PendingClick {
    index: usize,
    due: f64,
}

#[derive(Clone, Copy, Debug)]
enum TableAction {
    PlayToken(usize),
    PlaySentence(usize),
}

/// State of the application.
pub struct ToneTableApp {
    input: String,
    cached_input: String,
    tokens: Vec<Token>,
    punctuation: Vec<Punctuation>,
    selected_voice: usize,
    speed: usize,
    engine: SpeechEngine,
    /// Cycles through 1,000 utterance ids. macOS carries that id in a tiny
    /// pitch multiplier; Windows matches SAPI stream numbers to it.
    generation: u64,
    playback: Option<Playback>,
    pending_click: Option<PendingClick>,
    /// The persistent selected column. It is always the highlighted column.
    cursor: Option<usize>,
    /// The cursor to restore when a sync-cursor sentence playback finishes or
    /// is stopped. `None` while a single word, natural playback or nothing is
    /// playing.
    sentence_return: Option<usize>,
    /// True: sentence playback walks the cursor column by column. False: the
    /// sentence is spoken naturally and the cursor does not move.
    sync_cursor: bool,
    status: String,
    language: Language,
    dark: bool,
    /// The winit window, used to update the title bar and window theme when
    /// the user changes the language or appearance.
    window: Option<*const Window>,
}

impl ToneTableApp {
    /// Creates an app with an empty sentence.
    pub fn new() -> Result<Self, String> {
        Self::with_input(String::new())
    }

    /// Creates an app with an initial sentence (used by the preview example).
    pub fn with_input(input: String) -> Result<Self, String> {
        let engine = SpeechEngine::new()?;
        let selected_voice = engine.default_voice_index();
        let mut app = Self {
            input,
            cached_input: String::new(),
            tokens: Vec::new(),
            punctuation: Vec::new(),
            selected_voice,
            speed: 1,
            engine,
            generation: 0,
            playback: None,
            pending_click: None,
            cursor: None,
            sentence_return: None,
            sync_cursor: true,
            status: String::new(),
            language: Language::Chinese,
            dark: true,
            window: None,
        };
        let _ = app.sync_sentence();
        Ok(app)
    }

    /// Change the interface language at runtime.
    pub fn set_language(&mut self, language: Language) {
        if self.language != language {
            self.language = language;
            self.apply_window_chrome();
        }
    }

    /// Change between the light and dark appearance at runtime.
    pub fn set_dark(&mut self, dark: bool) {
        if self.dark != dark {
            self.dark = dark;
            self.apply_window_chrome();
        }
    }

    fn apply_window_chrome(&self) {
        let Some(window) = self.window else { return };
        // SAFETY: rust-glass owns the window for as long as the app runs; this
        // pointer is only used while the app is alive and on its main thread.
        let window = unsafe { &*window };
        window.set_title(self.language.title());
        window.set_theme(Some(if self.dark {
            WindowTheme::Dark
        } else {
            WindowTheme::Light
        }));
    }

    fn sync_sentence(&mut self) -> bool {
        let mut changed = false;
        let over_limit = self.input.chars().count() > MAX_CHARS;
        if over_limit {
            self.input = truncate_chars(&self.input, MAX_CHARS);
            self.status = self.language.truncation_status(MAX_CHARS);
            changed = true;
        }
        if self.cached_input != self.input {
            self.stop_playback();
            let parsed = build_sentence(&self.input);
            self.tokens = parsed.tokens;
            self.punctuation = parsed.punctuation;
            self.cached_input = self.input.clone();
            self.cursor = if self.tokens.is_empty() {
                None
            } else {
                Some(0)
            };
            if !over_limit {
                self.status.clear();
            }
            changed = true;
        }
        changed
    }

    fn speech_speed(&self) -> SpeechSpeed {
        match self.speed {
            0 => SpeechSpeed::Slow,
            1 => SpeechSpeed::Normal,
            _ => SpeechSpeed::Fast,
        }
    }

    fn next_utterance_id(&mut self) -> UtteranceId {
        self.generation = (self.generation + 1) % 1_000;
        UtteranceId::new(self.generation)
    }

    fn halt_speech(&mut self) {
        self.engine.stop();
        self.playback = None;
        self.pending_click = None;
    }

    fn stop_playback(&mut self) {
        if let Some(previous) = self.sentence_return.take() {
            self.cursor = Some(previous);
        }
        self.halt_speech();
    }

    fn schedule_token(&mut self, index: usize, now: f64) {
        // A click selects the column immediately. If it is the first click of a
        // double click, the sentence action on the next click overrides the
        // queued word playback.
        let previous = self.pending_click.take();
        self.sentence_return = None;
        self.cursor = Some(index);
        self.halt_speech();
        if let Some(previous) = previous
            && previous.index != index
        {
            self.play_token(previous.index);
        }
        self.cursor = Some(index);
        self.pending_click = Some(PendingClick {
            index,
            due: now + 0.35,
        });
    }

    fn voice(&self) -> Option<&speech::VoiceChoice> {
        self.engine.voices().get(self.selected_voice)
    }

    fn sentence_range_at(&self, index: usize) -> Option<(usize, usize)> {
        sentence_ranges(self.tokens.len(), &self.punctuation)
            .into_iter()
            .find(|&(start, end)| start <= index && index < end)
    }

    fn play_sentence(&mut self) {
        let Some(cursor) = self.cursor else {
            self.status = self.language.nothing_to_read().into();
            return;
        };
        let Some((start, end)) = self.sentence_range_at(cursor) else {
            self.status = self.language.nothing_to_read().into();
            return;
        };
        self.play_sentence_range(start, end, cursor);
    }

    /// Double-clicking a column selects it and plays the sentence that contains it.
    fn play_sentence_at(&mut self, index: usize) {
        if index >= self.tokens.len() {
            return;
        }
        self.cursor = Some(index);
        self.sentence_return = None;
        let Some((start, end)) = self.sentence_range_at(index) else {
            return;
        };
        self.play_sentence_range(start, end, index);
    }

    fn play_sentence_range(&mut self, start: usize, end: usize, return_cursor: usize) {
        if start >= end || end > self.tokens.len() {
            self.status = self.language.nothing_to_read().into();
            return;
        }
        let Some(voice) = self.voice().cloned() else {
            self.status = self.language.no_voice().into();
            return;
        };
        let punctuation = punctuation_for_range(&self.punctuation, start, end);
        let (first_column, sequence) = if self.sync_cursor {
            let texts = column_speech_texts(&self.tokens[start..end], &punctuation);
            let Some(first) = texts.first() else {
                self.status = self.language.nothing_to_read().into();
                return;
            };
            (Some(first.clone()), Some(ColumnSequence { texts, next: 1 }))
        } else {
            (None, None)
        };
        let utterance = self.next_utterance_id();
        let speed = self.speech_speed();
        let active_cursor = if self.sync_cursor {
            start
        } else {
            return_cursor
        };
        self.sentence_return = self.sync_cursor.then_some(return_cursor);
        self.cursor = Some(active_cursor);
        self.halt_speech();
        let spoken = match first_column.as_deref() {
            Some(text) => self
                .engine
                .speak_column(text, speed, &voice, utterance, self.language),
            None => self.engine.speak_sentence(
                &self.tokens[start..end],
                &punctuation,
                speed,
                &voice,
                utterance,
                self.language,
            ),
        };
        match spoken {
            Ok(()) => {
                self.playback = Some(Playback {
                    utterance,
                    mode: PlayMode::Sentence,
                    token_start: start,
                    sequence,
                });
                self.cursor = Some(active_cursor);
                self.status.clear();
            }
            Err(error) => {
                self.status = error;
                self.playback = None;
                self.sentence_return = None;
                self.cursor = Some(return_cursor);
            }
        }
    }

    fn play_token(&mut self, index: usize) {
        let Some(token) = self.tokens.get(index).cloned() else {
            return;
        };
        let Some(voice) = self.voice().cloned() else {
            self.status = self.language.no_voice().into();
            return;
        };
        let utterance = self.next_utterance_id();
        let speed = self.speech_speed();
        self.sentence_return = None;
        self.cursor = Some(index);
        self.halt_speech();
        match self
            .engine
            .speak_column(&token.text, speed, &voice, utterance, self.language)
        {
            Ok(()) => {
                self.playback = Some(Playback {
                    utterance,
                    mode: PlayMode::Single,
                    token_start: index,
                    sequence: None,
                });
                self.cursor = Some(index);
                self.status.clear();
            }
            Err(error) => {
                self.status = error;
                self.playback = None;
                self.cursor = Some(index);
            }
        }
    }

    /// Take the next column of the current sentence, setting the cursor before
    /// the caller starts its tone.
    fn take_next_column(&mut self) -> Option<(UtteranceId, usize, String)> {
        let next = {
            let playback = self.playback.as_mut()?;
            let sequence = playback.sequence.as_mut()?;
            if sequence.next >= sequence.texts.len() {
                return None;
            }
            let local = sequence.next;
            sequence.next += 1;
            (
                playback.utterance,
                playback.token_start + local,
                sequence.texts[local].clone(),
            )
        };
        self.cursor = Some(next.1);
        Some(next)
    }

    /// Start the next column only after the current column's utterance has
    /// finished. The cursor is set before the next tone starts.
    fn handle_notices(&mut self) {
        for notice in self.engine.drain_notices() {
            let SpeechNotice::Finished { utterance } = notice;
            let matches = self
                .playback
                .as_ref()
                .is_some_and(|playback| playback.utterance == utterance);
            if !matches {
                continue;
            }
            if let Some((utterance, _token_index, text)) = self.take_next_column() {
                let Some(voice) = self.voice().cloned() else {
                    self.status = self.language.no_voice().into();
                    self.playback = None;
                    if let Some(previous) = self.sentence_return.take() {
                        self.cursor = Some(previous);
                    }
                    continue;
                };
                let speed = self.speech_speed();
                if let Err(error) =
                    self.engine
                        .speak_column(&text, speed, &voice, utterance, self.language)
                {
                    self.status = error;
                    self.playback = None;
                    if let Some(previous) = self.sentence_return.take() {
                        self.cursor = Some(previous);
                    }
                }
                continue;
            }

            let was_sentence = self
                .playback
                .as_ref()
                .is_some_and(|playback| playback.mode == PlayMode::Sentence);
            self.playback = None;
            if was_sentence && let Some(previous) = self.sentence_return.take() {
                self.cursor = Some(previous);
            }
        }
    }
}

impl App for ToneTableApp {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.theme.dark = self.dark;
        ctx.theme.body_size = 15.0;
        ctx.theme.control_height = 36.0;
        ctx.theme.spacing = 10.0;
        ctx.theme.glass_tint = 0.25;
        let waker = ctx.waker();
        self.engine.install_handler(waker);
    }

    fn window_created(&mut self, window: &Window) {
        self.window = Some(window as *const Window);
        self.apply_window_chrome();
    }

    fn update(&mut self, ctx: &mut Context, _info: &FrameInfo) {
        ctx.theme.dark = self.dark;
        let now = ctx.time;
        if let Some(pending) = self.pending_click {
            if now >= pending.due {
                self.pending_click = None;
                self.play_token(pending.index);
            } else {
                let wait = ((pending.due - now).max(0.0) * 1000.0).ceil() as u64;
                ctx.request_repaint_after(Duration::from_millis(wait.max(16)));
            }
        }
        self.handle_notices();

        let screen = ctx.screen;
        let (background_start, background_end) = if self.dark {
            (Color::hex(0x0B1220), Color::hex(0x291A19))
        } else {
            (Color::hex(0xEEF4FF), Color::hex(0xFFF0E5))
        };
        ctx.background().gradient(
            screen.expand(64.0),
            0.0,
            background_start,
            background_end,
            vec2(1.0, 0.8),
        );

        let page = screen.shrink(24.0);
        region(ctx, "page", page, |ui| {
            ui.with_max_width(1040.0, |ui| {
                let lang = self.language;
                let title_color = if self.dark {
                    Color::hex(0xF5F5F7)
                } else {
                    Color::hex(0x1C1C1E)
                };
                ui.styled_text(
                    lang.title(),
                    TextStyle::new(30.0).weight(Weight::Bold),
                    title_color,
                );
                ui.space(2.0);
                ui.caption(lang.subtitle());
                ui.space(12.0);

                let material = ui.ctx.theme.thick;
                ui.glass_panel(material, |ui| {
                    let input_width = (ui.available_width() - 280.0).max(300.0);
                    ui.horizontal(|ui| {
                        ui.add(
                            TextEdit::new(&mut self.input)
                                .hint(self.language.input_hint())
                                .width(input_width),
                        );
                        if (self.cached_input != self.input
                            || self.input.chars().count() > MAX_CHARS)
                            && self.sync_sentence()
                        {
                            ui.ctx.request_relayout();
                        }
                        let can_play = !self.tokens.is_empty()
                            && !self
                                .playback
                                .as_ref()
                                .is_some_and(|playback| playback.mode == PlayMode::Sentence);
                        if ui
                            .add_enabled(can_play, |ui| {
                                ui.prominent_button(self.language.play_sentence())
                            })
                            .clicked()
                        {
                            self.play_sentence();
                        }
                        if ui
                            .add_enabled(
                                self.playback.is_some() || self.pending_click.is_some(),
                                |ui| ui.button(self.language.stop()),
                            )
                            .clicked()
                        {
                            self.stop_playback();
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.label(self.language.voice());
                        let labels: Vec<String> = self
                            .engine
                            .voices()
                            .iter()
                            .map(|voice| voice.label(self.language).to_string())
                            .collect();
                        let labels_ref: Vec<&str> = labels.iter().map(String::as_str).collect();
                        let voice_changed = ComboBox::new(&mut self.selected_voice, &labels_ref)
                            .width(330.0)
                            .show(ui);
                        if voice_changed && self.playback.is_some() {
                            self.stop_playback();
                            self.status = self.language.voice_changed_status().into();
                        }

                        ui.label(self.language.speed());
                        let speed_changed = ui
                            .segmented(&mut self.speed, &self.language.speed_options())
                            .changed();
                        if speed_changed && self.playback.is_some() {
                            self.stop_playback();
                            self.status = self.language.speed_changed_status().into();
                        }

                        if ui.button(self.language.clear()).clicked() {
                            self.input.clear();
                            self.sync_sentence();
                            self.status.clear();
                            ui.ctx.request_relayout();
                        }
                    });

                    ui.horizontal(|ui| {
                        let current = self.language;
                        ui.label(current.language_label());
                        let mut language_index = current.index();
                        if ui
                            .segmented(&mut language_index, &Language::OPTIONS)
                            .changed()
                        {
                            self.set_language(Language::from_index(language_index));
                            ui.ctx.request_relayout();
                        }

                        let current = self.language;
                        ui.label(current.appearance_label());
                        let mut appearance_index = if self.dark { 1 } else { 0 };
                        if ui
                            .segmented(&mut appearance_index, &current.appearance_options())
                            .changed()
                        {
                            self.set_dark(appearance_index == 1);
                            ui.ctx.request_relayout();
                        }

                        let mut sync_cursor = self.sync_cursor;
                        if ui
                            .toggle(&mut sync_cursor, current.sync_cursor_label())
                            .changed()
                        {
                            self.sync_cursor = sync_cursor;
                            if self.playback.is_some() {
                                self.stop_playback();
                                self.status = current.sync_cursor_changed_status().into();
                            }
                            ui.ctx.request_relayout();
                        }
                    });

                    ui.caption(
                        &self
                            .language
                            .count_line(self.input.chars().count(), MAX_CHARS),
                    );
                    // Keep the caption row in the layout even when there is no
                    // status. Otherwise an appearing/disappearing status line
                    // shifts the whole table up or down.
                    ui.caption(if self.status.is_empty() {
                        "\u{00A0}"
                    } else {
                        &self.status
                    });
                });

                ui.space(12.0);

                if self.tokens.is_empty() {
                    ui.card(|ui| {
                        ui.align = Align::Center;
                        ui.space(18.0);
                        ui.heading(self.language.empty_heading());
                        ui.label(self.language.empty_body());
                        ui.label(self.language.empty_note());
                        ui.space(18.0);
                    });
                } else {
                    let visual_highlight = self.cursor;
                    let tokens = self.tokens.clone();
                    let punctuation = self.punctuation.clone();
                    let dark = self.dark;
                    let mut action = None;
                    ScrollArea::new()
                        .id("tables")
                        .fade(16.0, 16.0)
                        .show(ui, |ui| {
                            ui.spacing = TABLE_SPACING;
                            for (group_index, chunk) in tokens.chunks(COLUMNS).enumerate() {
                                ui.card(|ui| {
                                    let mut cell_rects = vec![Rect::default(); COLUMNS];
                                    ui.grid(COLUMNS, GRID_GAP, |ui, column| {
                                        let token = chunk.get(column);
                                        let index = group_index * COLUMNS + column;
                                        let (rect, cell_action) =
                                            draw_cell(ui, token, index, visual_highlight, dark);
                                        cell_rects[column] = rect;
                                        if let Some(cell_action) = cell_action {
                                            action = Some(cell_action);
                                        }
                                    });
                                    draw_punctuation(
                                        ui,
                                        &cell_rects,
                                        &punctuation,
                                        group_index * COLUMNS,
                                        chunk.len(),
                                        dark,
                                    );
                                });
                            }
                        });
                    if let Some(action) = action {
                        match action {
                            TableAction::PlayToken(index) => {
                                self.schedule_token(index, now);
                                ui.ctx.request_repaint_after(Duration::from_millis(350));
                            }
                            TableAction::PlaySentence(index) => self.play_sentence_at(index),
                        }
                        ui.ctx.request_repaint();
                    }
                }
            });
        });
    }
}

fn draw_cell(
    ui: &mut Ui,
    token: Option<&Token>,
    index: usize,
    highlight: Option<usize>,
    dark: bool,
) -> (Rect, Option<TableAction>) {
    let width = ui.available_width();
    let response = ui.allocate_response(vec2(width, CELL_HEIGHT), Sense::Click);
    let rect = response.rect;
    let Some(token) = token else {
        return (rect, None);
    };

    if response.hovered {
        ui.ctx.cursor = Cursor::Pointer;
    }
    let is_highlighted = highlight == Some(index);
    let color = token.color(dark);
    let weight = if is_highlighted {
        Weight::Semibold
    } else {
        Weight::Medium
    };

    let pinyin_layout = if token.has_tone_mark() {
        Some(ui.layout_text(&token.pinyin, &TextStyle::new(15.0).weight(weight)))
    } else {
        None
    };
    let ch_layout = ui.layout_text(&token.text, &TextStyle::new(31.0).weight(weight));

    {
        let mut painter = ui.painter();
        let accent = if dark {
            Color::hex(0x5AB0FF)
        } else {
            Color::hex(0x0A84FF)
        };
        if is_highlighted {
            painter.fill(
                rect.shrink(2.0),
                15.0,
                accent.alpha(if dark { 0.28 } else { 0.14 }),
            );
            painter.stroke(
                rect.shrink(2.0),
                15.0,
                1.2,
                accent.alpha(if dark { 0.68 } else { 0.34 }),
            );
        } else if response.hovered {
            painter.fill(
                rect.shrink(2.0),
                15.0,
                if dark {
                    Color::white(0.06)
                } else {
                    Color::gray(0.5).alpha(0.06)
                },
            );
        }

        let pinyin_area = Rect {
            min: rect.min + vec2(4.0, 3.0),
            max: vec2(rect.max.x - 4.0, rect.min.y + 25.0),
        };
        if let Some(layout) = &pinyin_layout {
            let scale = ((pinyin_area.width() - 2.0).max(1.0) / layout.size.x).min(1.0);
            painter.text_centered(pinyin_area, layout, color, scale);
        }

        let char_area = Rect {
            min: vec2(rect.min.x + 2.0, rect.min.y + 24.0),
            max: vec2(rect.max.x - 2.0, rect.min.y + 72.0),
        };
        let scale = ((char_area.width() - 2.0).max(1.0) / ch_layout.size.x).min(1.0);
        painter.text_centered(char_area, &ch_layout, color, scale);

        let y = rect.min.y + 73.0;
        painter.line(
            vec2(rect.min.x + 8.0, y),
            vec2(rect.max.x - 8.0, y),
            1.0,
            if dark {
                Color::gray(0.28)
            } else {
                Color::gray(0.82)
            },
        );

        if token.tone != Tone::None {
            let tone_area = Rect {
                min: vec2(rect.min.x + 14.0, rect.min.y + 79.0),
                max: vec2(rect.max.x - 14.0, rect.min.y + 101.0),
            };
            draw_tone_symbol(&mut painter, tone_area, token.tone, color);
        }
    }

    if response.double_clicked {
        return (rect, Some(TableAction::PlaySentence(index)));
    }
    if response.clicked {
        return (rect, Some(TableAction::PlayToken(index)));
    }
    (rect, None)
}

fn draw_punctuation(
    ui: &mut Ui,
    cells: &[Rect],
    punctuation: &[Punctuation],
    token_start: usize,
    token_count: usize,
    dark: bool,
) {
    if cells.len() != COLUMNS || token_count == 0 {
        return;
    }
    let color = if dark {
        Color::gray(0.72)
    } else {
        Color::gray(0.38)
    };
    let style = TextStyle::new(18.0).weight(Weight::Medium);
    let y = cells[0].min.y + 48.0;
    for group in punctuation {
        let gap = if token_start == 0 && group.after == 0 {
            Some((cells[0].min.x - 9.0, 18.0))
        } else if group.after > token_start && group.after <= token_start + token_count {
            let gap_index = group.after - token_start - 1;
            if gap_index + 1 >= COLUMNS {
                Some((cells[COLUMNS - 1].max.x + 9.0, 18.0))
            } else {
                let left = cells[gap_index].max.x;
                let right = cells[gap_index + 1].min.x;
                Some(((left + right) * 0.5, (right - left).max(1.0)))
            }
        } else {
            None
        };
        let Some((x, width)) = gap else {
            continue;
        };
        let layout = ui.layout_text(&group.text, &style);
        let scale = ((width - 2.0).max(1.0) / layout.size.x).min(1.0);
        let area = Rect::from_center_size(vec2(x, y), vec2(width, 28.0));
        let mut painter = ui.painter();
        painter.text_centered(area, &layout, color, scale);
    }
}

fn draw_tone_symbol(painter: &mut Painter, area: Rect, tone: Tone, color: Color) {
    let left = area.min.x + 2.0;
    let right = area.max.x - 2.0;
    let top = area.min.y + 2.0;
    let bottom = area.max.y - 2.0;
    let width = 3.5;
    match tone {
        Tone::First => {
            painter.line(vec2(left, top), vec2(right, top), width, color);
        }
        Tone::Second => {
            painter.line(vec2(left, bottom), vec2(right, top), width, color);
        }
        Tone::Third => {
            let bottom_center = vec2((left + right) * 0.5, bottom);
            painter.line(vec2(left, top), bottom_center, width, color);
            painter.line(bottom_center, vec2(right, top), width, color);
        }
        Tone::Fourth => {
            painter.line(vec2(left, top), vec2(right, bottom), width, color);
        }
        Tone::Neutral => {
            painter.fill(
                Rect::from_center_size(area.center(), vec2(6.0, 6.0)),
                Corner::Capsule,
                color,
            );
        }
        Tone::None => {}
    }
}

/// Launch the application.
pub fn run_app() -> Result<(), String> {
    let app = ToneTableApp::new()?;
    let options = Options {
        title: "普通話聲調".into(),
        size: (1180.0, 860.0),
        min_size: (940.0, 640.0),
        ..Default::default()
    };
    run(options, app)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sentence_playback(token_start: usize) -> Playback {
        Playback {
            utterance: UtteranceId::new(1),
            mode: PlayMode::Sentence,
            token_start,
            sequence: None,
        }
    }

    fn sequence_playback(token_start: usize, token_end: usize) -> Playback {
        let total = token_end - token_start;
        Playback {
            utterance: UtteranceId::new(1),
            mode: PlayMode::Sentence,
            token_start,
            sequence: Some(ColumnSequence {
                texts: (0..total).map(|index| format!("column {index}")).collect(),
                next: total,
            }),
        }
    }

    #[test]
    fn speed_buttons_map_to_the_shared_speech_speeds() {
        let mut app = ToneTableApp::with_input("你好".into()).unwrap();
        app.speed = 0;
        assert_eq!(app.speech_speed(), SpeechSpeed::Slow);
        app.speed = 1;
        assert_eq!(app.speech_speed(), SpeechSpeed::Normal);
        app.speed = 2;
        assert_eq!(app.speech_speed(), SpeechSpeed::Fast);
    }

    #[test]
    fn sync_cursor_defaults_on() {
        let app = ToneTableApp::with_input("你好".into()).unwrap();
        assert!(app.sync_cursor);
    }

    #[test]
    fn cursor_starts_at_the_first_column_and_a_click_moves_it() {
        let mut app = ToneTableApp::with_input("你好世界。".into()).unwrap();
        assert_eq!(app.cursor, Some(0));

        app.schedule_token(2, 0.0);
        assert_eq!(app.cursor, Some(2));
        assert_eq!(app.pending_click.map(|pending| pending.index), Some(2));
    }

    #[test]
    fn play_sentence_uses_the_sentence_containing_the_cursor() {
        let mut app = ToneTableApp::with_input("Hello. 你好！How are you?".into()).unwrap();
        app.cursor = Some(2);
        assert_eq!(app.sentence_range_at(2), Some((1, 3)));
        app.cursor = Some(4);
        assert_eq!(app.sentence_range_at(4), Some((3, 6)));
    }

    #[test]
    fn new_input_resets_the_cursor_to_the_first_column() {
        let mut app = ToneTableApp::with_input("你好世界。".into()).unwrap();
        app.cursor = Some(3);
        app.input = "新的句子。".into();
        assert!(app.sync_sentence());
        assert_eq!(app.cursor, Some(0));
    }

    #[test]
    fn stopping_a_sentence_restores_the_previous_cursor() {
        let mut app = ToneTableApp::with_input("你好世界。".into()).unwrap();
        app.cursor = Some(3);
        app.sentence_return = Some(1);
        app.playback = Some(sentence_playback(0));
        app.stop_playback();
        assert_eq!(app.cursor, Some(1));
    }

    #[test]
    fn taking_the_next_column_sets_the_cursor_before_its_tone() {
        let mut app = ToneTableApp::with_input("你好世界。".into()).unwrap();
        let mut playback = sequence_playback(0, 4);
        if let Some(sequence) = playback.sequence.as_mut() {
            sequence.next = 1;
        }
        app.playback = Some(playback);

        let (_, index, text) = app.take_next_column().expect("a next column");
        assert_eq!(index, 1);
        assert_eq!(text, "column 1");
        assert_eq!(app.cursor, Some(1));
    }

    #[test]
    fn finishing_a_natural_sentence_leaves_the_cursor_where_it_was() {
        let mut app = ToneTableApp::with_input("你好世界。".into()).unwrap();
        app.cursor = Some(2);
        app.sentence_return = None;
        app.playback = Some(sentence_playback(0));
        app.engine.push_notice_for_test(SpeechNotice::Finished {
            utterance: UtteranceId::new(1),
        });
        app.handle_notices();
        assert!(app.playback.is_none());
        assert_eq!(app.cursor, Some(2));
    }

    #[test]
    fn finishing_the_last_column_restores_the_previous_cursor() {
        let mut app = ToneTableApp::with_input("你好世界。".into()).unwrap();
        app.cursor = Some(3);
        app.sentence_return = Some(1);
        app.playback = Some(sequence_playback(0, 4));
        app.engine.push_notice_for_test(SpeechNotice::Finished {
            utterance: UtteranceId::new(1),
        });
        app.handle_notices();
        assert!(app.playback.is_none());
        assert_eq!(app.cursor, Some(1));
    }

    #[test]
    fn stopping_a_single_word_keeps_the_clicked_cursor() {
        let mut app = ToneTableApp::with_input("你好世界。".into()).unwrap();
        app.cursor = Some(2);
        app.playback = Some(Playback {
            utterance: UtteranceId::new(1),
            mode: PlayMode::Single,
            token_start: 2,
            sequence: None,
        });
        app.stop_playback();
        assert_eq!(app.cursor, Some(2));
    }

    #[cfg(target_os = "windows")]
    fn pump_until(
        app: &mut ToneTableApp,
        timeout: Duration,
        mut done: impl FnMut(&ToneTableApp) -> bool,
    ) {
        let started = std::time::Instant::now();
        loop {
            app.handle_notices();
            if done(app) {
                return;
            }
            assert!(
                started.elapsed() < timeout,
                "timed out waiting for real speech playback to advance"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    #[cfg(target_os = "windows")]
    #[ignore = "requires an audible Windows desktop session with a Mandarin voice"]
    fn sapi_sync_cursor_waits_for_each_column_and_restores() {
        let _speaker = crate::speech::SPEECH_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut app = ToneTableApp::with_input("今天天气很好。".into()).unwrap();
        app.speed = 2; // Fast keeps this integration test shorter.
        app.cursor = Some(4);
        app.play_sentence();
        assert_eq!(app.cursor, Some(0));
        assert!(app.playback.as_ref().unwrap().sequence.is_some());

        for expected in 1..=5 {
            pump_until(&mut app, Duration::from_secs(8), |app| {
                app.cursor == Some(expected) && app.playback.is_some()
            });
        }
        pump_until(&mut app, Duration::from_secs(8), |app| {
            app.playback.is_none()
        });
        assert_eq!(app.cursor, Some(4), "the pre-sentence cursor is restored");
    }

    #[test]
    #[cfg(target_os = "windows")]
    #[ignore = "requires an audible Windows desktop session with a Mandarin voice"]
    fn sapi_natural_sentence_keeps_cursor_and_stop_restores_sync_cursor() {
        let _speaker = crate::speech::SPEECH_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut app = ToneTableApp::with_input("今天天气很好。".into()).unwrap();
        app.sync_cursor = false;
        app.speed = 2;
        app.cursor = Some(2);
        app.play_sentence();
        assert_eq!(app.cursor, Some(2));
        assert!(app.playback.as_ref().unwrap().sequence.is_none());
        pump_until(&mut app, Duration::from_secs(10), |app| {
            app.playback.is_none()
        });
        assert_eq!(
            app.cursor,
            Some(2),
            "natural playback leaves the cursor alone"
        );

        app.sync_cursor = true;
        app.speed = 0;
        app.cursor = Some(3);
        app.play_sentence();
        assert_eq!(app.cursor, Some(0));
        std::thread::sleep(Duration::from_millis(200));
        app.stop_playback();
        assert_eq!(app.cursor, Some(3));
        assert!(app.playback.is_none());
        std::thread::sleep(Duration::from_millis(400));
        app.handle_notices();
        assert!(
            app.playback.is_none() && app.cursor == Some(3),
            "a cancelled column must not advance or restore the cursor again"
        );
    }
}
