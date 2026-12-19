//! The application launcher window.

use rust_glass::accessibility::Role;
use rust_glass::context::Cursor;
use rust_glass::prelude::*;

use crate::process::{LaunchError, launch_detached, project_root};
use crate::registry::AppEntry;

/// Height of one application row, including its clickable padding.
const ROW_HEIGHT: f32 = 72.0;
/// Corner radius used by rows and their focus rings.
const ROW_CORNER: f32 = 18.0;

type LauncherFn = Box<dyn Fn(&AppEntry) -> Result<u32, LaunchError>>;

/// State of the launcher window.
pub struct LauncherApp {
    entries: &'static [AppEntry],
    selected: Option<usize>,
    status: Status,
    launcher: LauncherFn,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Status {
    Hint,
    Selected(&'static str),
    Launched { name: &'static str, pid: u32 },
    Failed { name: &'static str, error: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowAction {
    None,
    Select,
    Launch,
}

impl LauncherApp {
    /// Creates a launcher for `entries` that starts commands with
    /// [`launch_detached`].
    pub fn new(entries: &'static [AppEntry]) -> Self {
        Self::with_launcher(entries, |app| launch_detached(app.command, &project_root()))
    }

    /// Creates a launcher with a custom launch function.
    ///
    /// This is mainly useful for tests and for replacing the process logic
    /// without changing the interface.
    pub fn with_launcher<F>(entries: &'static [AppEntry], launcher: F) -> Self
    where
        F: Fn(&AppEntry) -> Result<u32, LaunchError> + 'static,
    {
        Self {
            entries,
            selected: None,
            status: Status::Hint,
            launcher: Box::new(launcher),
        }
    }

    fn launch(&mut self, index: usize) {
        let Some(app) = self.entries.get(index).copied() else {
            return;
        };

        let result = (self.launcher)(&app);
        self.status = match result {
            Ok(pid) => Status::Launched {
                name: app.name,
                pid,
            },
            Err(error) => Status::Failed {
                name: app.name,
                error: error.to_string(),
            },
        };
    }

    fn page(&mut self, ui: &mut Ui) {
        ui.spacing = 8.0;

        ui.heading("Rust Glass Launcher");
        ui.caption("Double-click an application to launch it in a detached process.");
        ui.space(2.0);

        let mut launch_requested = None;

        ui.horizontal(|ui| {
            self.status_text(ui);
            if ui
                .add_enabled(self.selected.is_some(), |ui| {
                    ui.prominent_button("Launch selected")
                })
                .clicked()
            {
                launch_requested = self.selected;
            }
        });

        ui.separator();

        let entries = self.entries;
        let selected = self.selected;
        let mut select_requested = None;
        let mut double_click_requested = None;

        ScrollArea::new().id("applications").show(ui, |ui| {
            ui.spacing = 8.0;

            for (index, app) in entries.iter().enumerate() {
                match app_row(ui, app, selected == Some(index)) {
                    RowAction::Select => select_requested = Some(index),
                    RowAction::Launch => double_click_requested = Some(index),
                    RowAction::None => {}
                }
            }
        });

        // A double click produces a press (the launch) and a release (a normal
        // click). Only update the selection/status when the selected row
        // actually changes, so the release does not overwrite the launch
        // message.
        if let Some(index) = select_requested
            && self.selected != Some(index)
        {
            self.selected = Some(index);
            self.status = Status::Selected(self.entries[index].name);
            ui.ctx.request_relayout();
        }

        if let Some(index) = double_click_requested.or(launch_requested) {
            self.selected = Some(index);
            self.launch(index);
            ui.ctx.request_relayout();
        }
    }

    fn status_text(&self, ui: &mut Ui) {
        match &self.status {
            Status::Hint => {
                ui.caption("Select an application, or double-click one to launch it.");
            }
            Status::Selected(name) => {
                ui.secondary(&format!("Selected: {name}"));
            }
            Status::Launched { name, pid } => {
                ui.label(&format!("Launched {name} (pid {pid})"));
            }
            Status::Failed { name, error } => {
                let style = TextStyle::new(ui.ctx.theme.body_size);
                ui.styled_text(
                    &format!("Could not launch {name}: {error}"),
                    style,
                    Color::RED,
                );
            }
        }
    }
}

impl App for LauncherApp {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.theme.dark = true;
    }

    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        draw_background(ctx);

        let panel = ctx.screen.shrink(28.0);
        Panel::new("launcher", panel)
            .padding(24.0)
            .show(ctx, |ui| self.page(ui));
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
        Color::hex(0x071324),
        Color::hex(0x102D55),
        vec2(0.25, 0.85),
    );

    // Large soft color fields give the glass something to bend.
    let blue = Rect::from_center_size(
        vec2(screen.min.x + width * 0.18, screen.min.y + height * 0.24),
        Vec2::splat(height * 1.25),
    );
    painter.fill(blue, height * 0.625, Color::hex(0x3D5AFE).alpha(0.34));

    let orange = Rect::from_center_size(
        vec2(screen.min.x + width * 0.86, screen.min.y + height * 0.78),
        Vec2::splat(height * 0.96),
    );
    painter.fill(orange, height * 0.48, Color::hex(0xFF7A59).alpha(0.28));

    let teal = Rect::from_center_size(
        vec2(screen.min.x + width * 0.58, screen.min.y + height * 0.06),
        Vec2::splat(height * 0.62),
    );
    painter.fill(teal, height * 0.31, Color::hex(0x20C7B5).alpha(0.18));
}

/// Draws one application row and reports the interaction it saw.
fn app_row(ui: &mut Ui, app: &AppEntry, selected: bool) -> RowAction {
    let rect = ui.allocate(vec2(ui.available_width(), ROW_HEIGHT));
    let id = ui.make_id(("application", app.key));
    let response = ui.interact(id, rect, Sense::Click);

    if ui.enabled {
        ui.ctx.focusable(id);
    }
    if response.hovered {
        ui.ctx.cursor = Cursor::Pointer;
    }

    let hover = ui.ctx.animate_bool(
        id.with("hover"),
        response.hovered && !selected,
        Tuning::SNAP,
    );
    let on = ui
        .ctx
        .animate_bool(id.with("selected"), selected, Tuning::SNAP);

    let accent = ui.ctx.theme.accent;
    let title_color = ui.surface.text_color().lerp(Color::WHITE, on);
    let detail_color = ui
        .surface
        .secondary_color()
        .lerp(Color::WHITE.fade(0.84), on);
    let fill = ui
        .surface
        .fill_color()
        .fade(hover * 0.7)
        .lerp(accent.fade(0.86), on);

    ui.painter().fill(rect, Corner::Radius(ROW_CORNER), fill);

    let badge = Rect::from_center_size(vec2(rect.min.x + 38.0, rect.center().y), Vec2::splat(44.0));
    {
        let mut painter = ui.painter();
        painter.gradient(
            badge,
            12.0,
            app.color.lerp(Color::WHITE, 0.24),
            app.color,
            vec2(0.0, 1.0),
        );
        painter.icon(badge.center(), 23.0, app.icon, Color::WHITE);
    }

    let text_x = rect.min.x + 72.0;
    let title_style = TextStyle::new(ui.ctx.theme.body_size + 1.0).weight(Weight::Semibold);
    let detail_style = TextStyle::new(ui.ctx.theme.caption_size);
    let title = ui.layout_text(app.name, &title_style);
    let detail = ui.layout_text(app.description, &detail_style);
    let gap = 3.0;
    let top = rect.center().y - (title.size.y + gap + detail.size.y) * 0.5;

    {
        let mut painter = ui.painter();
        painter.text(vec2(text_x, top), &title, title_color);
        painter.text(
            vec2(text_x, top + title.size.y + gap),
            &detail,
            detail_color,
        );
        painter.icon(
            vec2(rect.max.x - 24.0, rect.center().y),
            16.0,
            Icon::ChevronRight,
            detail_color.fade(0.7),
        );
    }

    ui.focus_ring(id, rect, Corner::Radius(ROW_CORNER));
    if let Some(node) = ui.access(id, Role::ListItem, rect) {
        node.label(format!("{}: {}", app.name, app.description))
            .selected(selected);
    }

    // The second press of a double click is the launch. Releasing it will
    // arrive as a normal click on the next frame; the launcher treats that as
    // a selection of the already-selected row and keeps the launch status.
    if response.double_clicked {
        RowAction::Launch
    } else if response.clicked {
        RowAction::Select
    } else {
        RowAction::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_glass::input::Event;
    use std::cell::Cell;
    use std::rc::Rc;

    struct Rig {
        ctx: Context,
        time: f64,
    }

    impl Rig {
        fn new() -> Self {
            Self {
                ctx: Context::new(),
                time: 0.0,
            }
        }

        fn frame(&mut self, events: &[Event], draw: &mut dyn FnMut(&mut Context)) {
            self.time += 1.0 / 60.0;
            self.ctx
                .begin_frame(vec2(640.0, 200.0), 1.0, self.time, events);
            draw(&mut self.ctx);
            self.ctx.end_frame();
        }

        fn click(&mut self, point: Vec2, draw: &mut dyn FnMut(&mut Context)) {
            self.frame(&[Event::PointerMoved(point)], draw);
            self.frame(&[Event::PointerDown], draw);
            self.frame(&[Event::PointerUp], draw);
            self.frame(&[], draw);
        }
    }

    #[test]
    fn single_click_selects_and_double_click_launches_once() {
        let mut rig = Rig::new();
        let selected = Cell::new(false);
        let launches = Cell::new(0u32);
        let entry = &crate::registry::APPLICATIONS[0];

        let mut draw = |ctx: &mut Context| {
            region(
                ctx,
                "row-test",
                rect(0.0, 0.0, 640.0, 100.0),
                |ui| match app_row(ui, entry, selected.get()) {
                    RowAction::Select => selected.set(true),
                    RowAction::Launch => launches.set(launches.get() + 1),
                    RowAction::None => {}
                },
            );
        };

        // Let the first frame establish layout state.
        rig.frame(&[], &mut draw);

        rig.click(vec2(320.0, ROW_HEIGHT * 0.5), &mut draw);
        assert!(selected.get(), "a single click should select the row");
        assert_eq!(launches.get(), 0, "a single click must not launch");

        rig.click(vec2(320.0, ROW_HEIGHT * 0.5), &mut draw);
        assert_eq!(
            launches.get(),
            1,
            "a double click should launch exactly once"
        );
    }

    fn app_index(key: &str) -> usize {
        crate::registry::APPLICATIONS
            .iter()
            .position(|entry| entry.key == key)
            .unwrap_or_else(|| panic!("missing registry entry {key}"))
    }

    #[test]
    fn launcher_uses_the_injected_launch_function() {
        let calls = Rc::new(std::cell::RefCell::new(Vec::new()));
        let seen = Rc::clone(&calls);
        let mut app = LauncherApp::with_launcher(crate::registry::APPLICATIONS, move |entry| {
            seen.borrow_mut().push(entry.key);
            Ok(4321)
        });

        app.launch(app_index("python-clock"));

        assert_eq!(calls.borrow().as_slice(), ["python-clock"]);
        assert!(matches!(
            app.status,
            Status::Launched {
                name: "Clock (Python)",
                pid: 4321
            }
        ));
    }

    #[test]
    fn launcher_reports_launch_errors() {
        let mut app = LauncherApp::with_launcher(crate::registry::APPLICATIONS, |_| {
            Err(LaunchError::Unsupported)
        });

        app.launch(app_index("python-clock"));

        assert!(matches!(
            app.status,
            Status::Failed {
                name: "Clock (Python)",
                error: _
            }
        ));
    }
}
