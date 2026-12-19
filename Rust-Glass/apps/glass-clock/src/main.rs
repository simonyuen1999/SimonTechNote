//! Glass Clock: a small Rust Glass GUI that shows the local time.

use chrono::{Datelike, Local, Timelike};
use rust_glass::Painter;
use rust_glass::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::Duration;

const FACE_SIZE: f32 = 214.0;

struct GlassClock {
    use_24_hour: bool,
    show_seconds: bool,
}

impl Default for GlassClock {
    fn default() -> Self {
        Self {
            use_24_hour: false,
            show_seconds: true,
        }
    }
}

impl GlassClock {
    fn page(&mut self, ui: &mut Ui, now: &chrono::DateTime<Local>) {
        ui.spacing = 8.0;
        ui.align = Align::Center;

        ui.caption("LOCAL TIME");
        ui.heading("Glass Clock");
        ui.space(2.0);

        draw_clock_face(
            ui,
            now.hour(),
            now.minute(),
            now.second(),
            self.show_seconds,
        );

        let time = format_time(
            now.hour(),
            now.minute(),
            now.second(),
            self.use_24_hour,
            self.show_seconds,
        );
        let time_style = TextStyle::new(46.0).weight(Weight::Semibold).mono();
        ui.styled_text(&time, time_style, Color::WHITE);

        let date = format!(
            "{}, {} {}, {}",
            now.format("%A"),
            now.format("%B"),
            now.day(),
            now.year()
        );
        ui.secondary(&date);

        ui.horizontal_centered(|ui| {
            ui.toggle(&mut self.use_24_hour, "24-hour");
            ui.toggle(&mut self.show_seconds, "Seconds");
        });
    }
}

impl App for GlassClock {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.theme.dark = true;
    }

    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        let now = Local::now();

        // Ask for a frame just after the next whole second. A minimum of one
        // millisecond keeps a frame from being requested in a tight loop.
        let remaining = 1_000_000_000u64.saturating_sub(now.timestamp_subsec_nanos() as u64);
        ctx.request_repaint_after(Duration::from_nanos(remaining.max(1_000_000)));

        draw_background(ctx);

        let width = (ctx.screen.width() - 80.0).clamp(420.0, 620.0);
        let height = (ctx.screen.height() - 70.0).clamp(410.0, 560.0);
        let panel = Rect::from_center_size(ctx.screen.center(), vec2(width, height));
        Panel::new("clock", panel)
            .padding(26.0)
            .show(ctx, |ui| self.page(ui, &now));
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
        Color::hex(0x071321),
        Color::hex(0x152C49),
        vec2(0.18, 0.86),
    );

    let blue = Rect::from_center_size(
        vec2(screen.min.x + width * 0.16, screen.min.y + height * 0.22),
        Vec2::splat(height * 1.1),
    );
    painter.fill(blue, height * 0.55, Color::hex(0x3D5AFE).alpha(0.32));

    let orange = Rect::from_center_size(
        vec2(screen.min.x + width * 0.88, screen.min.y + height * 0.82),
        Vec2::splat(height * 1.0),
    );
    painter.fill(orange, height * 0.5, Color::hex(0xFF7A59).alpha(0.26));

    let teal = Rect::from_center_size(
        vec2(screen.min.x + width * 0.5, screen.min.y + height * 0.02),
        Vec2::splat(height * 0.6),
    );
    painter.fill(teal, height * 0.3, Color::hex(0x20C7B5).alpha(0.16));
}

fn draw_clock_face(ui: &mut Ui, hour: u32, minute: u32, second: u32, show_seconds: bool) {
    let face = ui.allocate(vec2(FACE_SIZE, FACE_SIZE));
    let center = face.center();
    let radius = face.width() * 0.5 - 4.0;
    let accent = Color::hex(0xFF7A59);

    let mut painter = ui.painter();
    painter.fill(face, Corner::Capsule, Color::black(0.22));
    painter.stroke(face, Corner::Capsule, 1.5, Color::WHITE.fade(0.24));

    // Minute ticks, with longer and brighter marks at the twelve hours.
    for tick in 0..60 {
        let angle = tick as f32 / 60.0 * TAU - FRAC_PI_2;
        let direction = vec2(angle.cos(), angle.sin());
        let major = tick % 5 == 0;
        let inner = radius * if major { 0.84 } else { 0.91 };
        let outer = radius * 0.95;
        painter.line(
            center + direction * inner,
            center + direction * outer,
            if major { 2.4 } else { 1.0 },
            if major {
                Color::WHITE.fade(0.78)
            } else {
                Color::WHITE.fade(0.30)
            },
        );
    }

    let hour_angle = ((hour % 12) as f32 + minute as f32 / 60.0 + second as f32 / 3600.0) / 12.0
        * TAU
        - FRAC_PI_2;
    let minute_angle = (minute as f32 + second as f32 / 60.0) / 60.0 * TAU - FRAC_PI_2;

    draw_hand(
        &mut painter,
        center,
        hour_angle,
        radius * 0.08,
        radius * 0.47,
        5.0,
        Color::WHITE,
    );
    draw_hand(
        &mut painter,
        center,
        minute_angle,
        radius * 0.10,
        radius * 0.67,
        3.0,
        Color::WHITE,
    );

    if show_seconds {
        let second_angle = second as f32 / 60.0 * TAU - FRAC_PI_2;
        draw_hand(
            &mut painter,
            center,
            second_angle,
            radius * 0.16,
            radius * 0.77,
            1.6,
            accent,
        );
    }

    painter.fill(
        Rect::from_center_size(center, Vec2::splat(10.0)),
        Corner::Capsule,
        Color::WHITE,
    );
    painter.fill(
        Rect::from_center_size(center, Vec2::splat(5.0)),
        Corner::Capsule,
        accent,
    );
}

fn draw_hand(
    painter: &mut Painter,
    center: Vec2,
    angle: f32,
    inner: f32,
    outer: f32,
    width: f32,
    color: Color,
) {
    let direction = vec2(angle.cos(), angle.sin());
    painter.line(
        center - direction * inner,
        center + direction * outer,
        width,
        color,
    );
}

fn format_time(
    hour: u32,
    minute: u32,
    second: u32,
    use_24_hour: bool,
    show_seconds: bool,
) -> String {
    let mut text = if use_24_hour {
        format!("{hour:02}:{minute:02}")
    } else {
        let hour12 = hour % 12;
        let hour12 = if hour12 == 0 { 12 } else { hour12 };
        format!("{hour12}:{minute:02}")
    };

    if show_seconds {
        text.push_str(&format!(":{second:02}"));
    }
    if !use_24_hour {
        text.push_str(if hour < 12 { " AM" } else { " PM" });
    }

    text
}

fn main() -> Result<(), String> {
    let options = Options {
        title: "Glass Clock".into(),
        size: (660.0, 600.0),
        min_size: (500.0, 480.0),
        ..Default::default()
    };

    run(options, GlassClock::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_twelve_hour_times() {
        assert_eq!(format_time(0, 5, 9, false, true), "12:05:09 AM");
        assert_eq!(format_time(12, 0, 0, false, true), "12:00:00 PM");
        assert_eq!(format_time(13, 5, 9, false, true), "1:05:09 PM");
        assert_eq!(format_time(23, 59, 59, false, false), "11:59 PM");
    }

    #[test]
    fn formats_twenty_four_hour_times() {
        assert_eq!(format_time(0, 5, 9, true, true), "00:05:09");
        assert_eq!(format_time(13, 5, 9, true, false), "13:05");
    }
}
