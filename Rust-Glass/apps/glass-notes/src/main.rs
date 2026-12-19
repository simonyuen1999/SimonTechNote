//! Glass Notes: a small multi-note editor built with Rust Glass.

use rust_glass::input::Key;
use rust_glass::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

const AUTOSAVE_DELAY: f64 = 0.8;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Note {
    title: String,
    body: String,
}

#[derive(Clone, Debug)]
enum SaveState {
    Saved,
    Unsaved,
    Error(String),
}

struct GlassNotes {
    notes: Vec<Note>,
    selected: usize,
    path: PathBuf,
    dirty: bool,
    save_due: Option<f64>,
    state: SaveState,
}

impl GlassNotes {
    fn new() -> Self {
        Self::open(default_notes_path())
    }

    fn open(path: PathBuf) -> Self {
        let (notes, state, dirty, save_due) = match load_notes(&path) {
            Ok(mut notes) => {
                if notes.is_empty() {
                    notes.push(welcome_note());
                    (notes, SaveState::Unsaved, true, Some(0.0))
                } else {
                    (notes, SaveState::Saved, false, None)
                }
            }
            Err(error) => (
                vec![welcome_note()],
                SaveState::Error(format!("Could not load notes: {error}")),
                false,
                None,
            ),
        };

        Self {
            notes,
            selected: 0,
            path,
            dirty,
            save_due,
            state,
        }
    }

    fn mark_dirty(&mut self, ctx: &mut Context) {
        self.dirty = true;
        self.save_due = Some(ctx.time + AUTOSAVE_DELAY);
        self.state = SaveState::Unsaved;
        ctx.request_repaint_after(Duration::from_secs_f64(AUTOSAVE_DELAY));
    }

    fn tick_autosave(&mut self, ctx: &mut Context) {
        if !self.dirty {
            return;
        }
        if let Some(due) = self.save_due {
            if ctx.time >= due {
                self.save();
            } else {
                ctx.request_repaint_after(Duration::from_secs_f64((due - ctx.time).max(0.0)));
            }
        }
    }

    fn save(&mut self) {
        match save_notes(&self.path, &self.notes) {
            Ok(()) => {
                self.dirty = false;
                self.save_due = None;
                self.state = SaveState::Saved;
            }
            Err(error) => {
                self.save_due = None;
                self.state = SaveState::Error(format!("Could not save notes: {error}"));
            }
        }
    }

    fn new_note(&mut self, ctx: &mut Context) {
        self.notes.push(Note {
            title: "Untitled note".into(),
            body: String::new(),
        });
        self.selected = self.notes.len() - 1;
        self.mark_dirty(ctx);
    }

    fn delete_selected(&mut self, ctx: &mut Context) {
        if self.notes.is_empty() {
            return;
        }

        let index = self.selected.min(self.notes.len() - 1);
        self.notes.remove(index);
        self.selected = if self.notes.is_empty() {
            0
        } else {
            index.min(self.notes.len() - 1)
        };
        self.mark_dirty(ctx);
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        ui.spacing = 8.0;
        ui.heading("Glass Notes");
        ui.caption(&format!(
            "{} {}",
            self.notes.len(),
            if self.notes.len() == 1 {
                "note"
            } else {
                "notes"
            }
        ));

        let mut create = false;
        let mut delete = false;
        ui.horizontal(|ui| {
            if ui
                .add(Button::new("New").icon(Icon::Plus).prominent())
                .clicked()
            {
                create = true;
            }
            if ui
                .add_enabled(!self.notes.is_empty(), |ui| {
                    ui.add(Button::new("Delete").icon(Icon::Trash))
                })
                .clicked()
            {
                delete = true;
            }
        });

        if create {
            self.new_note(ui.ctx);
            ui.ctx.request_relayout();
        }
        if delete {
            self.delete_selected(ui.ctx);
            ui.ctx.request_relayout();
        }

        ui.separator();

        if self.notes.is_empty() {
            ui.caption("No notes yet. Press New to create one.");
            return;
        }

        let labels: Vec<String> = self.notes.iter().map(note_label).collect();
        let items: Vec<(Icon, &str)> = labels
            .iter()
            .map(|label| (Icon::Pencil, label.as_str()))
            .collect();
        let mut selected = self.selected;

        let changed = ScrollArea::new()
            .id("note-list")
            .show(ui, |ui| nav_list(ui, &mut selected, &items));

        if changed {
            self.selected = selected;
            ui.ctx.request_relayout();
        }
    }

    fn editor(&mut self, ui: &mut Ui) {
        ui.spacing = 8.0;

        if self.notes.is_empty() {
            ui.align = Align::Center;
            ui.space(50.0);
            ui.heading("No notes yet");
            ui.secondary("Press New in the sidebar to create a note.");
            return;
        }

        let index = self.selected.min(self.notes.len() - 1);
        self.selected = index;

        let mut save_clicked = false;
        ui.horizontal(|ui| {
            if ui.add(Button::new("Save").icon(Icon::Check)).clicked() {
                save_clicked = true;
            }
            self.status_text(ui);
        });

        if save_clicked {
            self.save();
            ui.ctx.request_relayout();
        }

        ui.separator();

        let mut changed = false;
        {
            let note = &mut self.notes[index];
            let width = ui.available_width();

            let title = ui.add(
                TextEdit::new(&mut note.title)
                    .hint("Note title")
                    .width(width),
            );
            changed |= title.changed();

            let line_height = (ui.ctx.theme.body_size * 1.28).ceil();
            let rows = (((ui.available_height() - 22.0) / line_height)
                .floor()
                .max(3.0)) as usize;
            let body = ui.add(
                TextEdit::new(&mut note.body)
                    .hint("Start writing...")
                    .rows(rows)
                    .width(width),
            );
            changed |= body.changed();
        }

        if changed {
            self.mark_dirty(ui.ctx);
            ui.ctx.request_relayout();
        }
    }

    fn status_text(&self, ui: &mut Ui) {
        match &self.state {
            SaveState::Saved => {
                ui.caption("All changes saved");
            }
            SaveState::Unsaved => {
                ui.caption("Unsaved changes - saving soon");
            }
            SaveState::Error(message) => {
                let style = TextStyle::new(ui.ctx.theme.body_size);
                ui.styled_text(message, style, Color::RED);
            }
        }
    }
}

impl App for GlassNotes {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.theme.dark = true;
    }

    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        if ctx.input.modifiers.command && ctx.input.take_key(Key::Char('s')) {
            self.save();
            ctx.request_relayout();
        }

        self.tick_autosave(ctx);
        draw_background(ctx);

        let screen = ctx.screen;
        let margin = 24.0;
        let top = screen.min.y + margin;
        let bottom = screen.max.y - margin;
        let sidebar_width = (screen.width() * 0.25).clamp(220.0, 280.0);
        let sidebar = Rect::from_min_size(
            vec2(screen.min.x + margin, top),
            vec2(sidebar_width, bottom - top),
        );
        let editor = Rect {
            min: vec2(sidebar.max.x + 16.0, top),
            max: vec2(screen.max.x - margin, bottom),
        };

        Panel::new("notes-sidebar", sidebar)
            .padding(14.0)
            .show(ctx, |ui| self.sidebar(ui));
        Panel::new("notes-editor", editor)
            .padding(20.0)
            .show(ctx, |ui| self.editor(ui));
    }

    fn close_requested(&mut self, _ctx: &mut Context) -> bool {
        if self.dirty {
            self.save();
        }
        true
    }
}

fn draw_background(ctx: &mut Context) {
    let screen = ctx.screen;
    let width = screen.width();
    let height = screen.height();

    let mut painter = ctx.background();
    painter.gradient(
        screen.expand(64.0),
        0.0,
        Color::hex(0x08141D),
        Color::hex(0x123148),
        vec2(0.2, 0.9),
    );

    let teal = Rect::from_center_size(
        vec2(screen.min.x + width * 0.2, screen.min.y + height * 0.25),
        Vec2::splat(height * 1.15),
    );
    painter.fill(teal, height * 0.575, Color::hex(0x1D9EAD).alpha(0.28));

    let rose = Rect::from_center_size(
        vec2(screen.min.x + width * 0.84, screen.min.y + height * 0.8),
        Vec2::splat(height * 1.0),
    );
    painter.fill(rose, height * 0.5, Color::hex(0xE06C8A).alpha(0.25));

    let amber = Rect::from_center_size(
        vec2(screen.min.x + width * 0.55, screen.min.y + height * 0.02),
        Vec2::splat(height * 0.6),
    );
    painter.fill(amber, height * 0.3, Color::hex(0xF0A35E).alpha(0.16));
}

fn note_label(note: &Note) -> String {
    let title = note.title.trim();
    let title = if title.is_empty() {
        "Untitled note"
    } else {
        title
    };

    let mut label: String = title.chars().take(30).collect();
    if title.chars().count() > 30 {
        label.push('…');
    }
    label
}

fn welcome_note() -> Note {
    Note {
        title: "Welcome to Glass Notes".into(),
        body: "This is a small Rust Glass notes app.\n\n\
               Click New to add a note, then edit its title and text. \
               Changes are saved automatically. Close the window at any time \
               and your notes will be here when you return.\n\n\
               Use Delete to remove the selected note."
            .into(),
    }
}

fn default_notes_path() -> PathBuf {
    if cfg!(target_os = "macos") {
        let base = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("Library/Application Support/Glass Notes/notes.json")
    } else if cfg!(target_os = "windows") {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("Glass Notes").join("notes.json")
    } else {
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
            })
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("glass-notes").join("notes.json")
    }
}

fn load_notes(path: &Path) -> Result<Vec<Note>, String> {
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text)
            .map_err(|error| format!("invalid notes file {}: {error}", path.display())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(format!("cannot read {}: {error}", path.display())),
    }
}

fn save_notes(path: &Path, notes: &[Note]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }

    let json = serde_json::to_string_pretty(notes)
        .map_err(|error| format!("cannot serialize notes: {error}"))?;
    fs::write(path, json).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn main() -> Result<(), String> {
    let options = Options {
        title: "Glass Notes".into(),
        size: (1040.0, 720.0),
        min_size: (780.0, 560.0),
        ..Default::default()
    };

    run(options, GlassNotes::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_path(name: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("the test clock should be after the epoch")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "glass-notes-{name}-{}-{stamp}.json",
            std::process::id()
        ))
    }

    #[test]
    fn missing_file_starts_with_welcome_note() {
        let path = temp_path("missing");
        let app = GlassNotes::open(path.clone());

        assert_eq!(app.notes.len(), 1);
        assert_eq!(app.notes[0].title, "Welcome to Glass Notes");
        assert!(app.dirty);
        assert!(matches!(app.state, SaveState::Unsaved));
        assert!(!path.exists(), "opening should not write the file yet");
    }

    #[test]
    fn notes_round_trip_through_json() {
        let path = temp_path("roundtrip");
        let notes = vec![
            Note {
                title: "First note".into(),
                body: "Body with unicode: café, 東京".into(),
            },
            Note {
                title: "Second".into(),
                body: String::new(),
            },
        ];

        save_notes(&path, &notes).expect("saving should succeed");
        let loaded = load_notes(&path).expect("loading should succeed");

        assert_eq!(loaded, notes);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn invalid_json_is_reported() {
        let path = temp_path("invalid");
        fs::write(&path, "this is not json").expect("the test file should be writable");

        assert!(load_notes(&path).is_err());
        let _ = fs::remove_file(path);
    }

    #[test]
    fn sidebar_labels_use_a_fallback_and_truncate() {
        let empty = Note::default();
        assert_eq!(note_label(&empty), "Untitled note");

        let long = Note {
            title: "A very long note title that should be shortened for the sidebar".into(),
            body: String::new(),
        };
        let label = note_label(&long);
        assert!(label.ends_with('…'));
        assert_eq!(label.chars().count(), 31);
    }
}
