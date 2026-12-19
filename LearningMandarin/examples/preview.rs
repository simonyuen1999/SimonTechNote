//! Render the app headlessly to a PPM file, useful for checking the layout.
//!
//! cargo run --example preview -- "今天我跟朋友出去玩。" /tmp/mandarin-preview.ppm
//! Optional arguments: width height [zh|en] [light|dark]. Dark is the default.

use learning_mandarin::{Language, ToneTableApp};
use rust_glass::headless::Headless;
use rust_glass::prelude::*;

fn main() -> Result<(), String> {
    let input = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "今天我跟朋友出去玩。".to_owned());
    let output = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "/tmp/mandarin-preview.ppm".to_owned());
    let width = std::env::args()
        .nth(3)
        .and_then(|value| value.parse().ok())
        .unwrap_or(1180u32);
    let height = std::env::args()
        .nth(4)
        .and_then(|value| value.parse().ok())
        .unwrap_or(860u32);
    let language = match std::env::args().nth(5).as_deref() {
        Some("en") => Language::English,
        _ => Language::Chinese,
    };
    let dark = std::env::args().nth(6).as_deref() != Some("light");

    let mut app = ToneTableApp::with_input(input)?;
    app.set_language(language);
    app.set_dark(dark);
    let mut headless = Headless::new(width, height, 1.0)?;
    app.setup(&mut headless.ctx);
    headless.settle(&mut app, 2.0);
    let pixels = headless.pixels();

    let mut ppm = Vec::with_capacity(width as usize * height as usize * 3 + 32);
    ppm.extend_from_slice(format!("P6\n{width} {height}\n255\n").as_bytes());
    for pixel in pixels.as_chunks::<4>().0 {
        ppm.extend_from_slice(&pixel[..3]);
    }
    std::fs::write(&output, ppm).map_err(|error| error.to_string())?;
    println!("wrote {output}");
    Ok(())
}
