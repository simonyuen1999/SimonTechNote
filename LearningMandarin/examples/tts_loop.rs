//! Diagnostic: verify that a finished speech utterance reaches a
//! rust-glass/winit event loop through the shared SpeechEngine API.
//!
//! Run on either platform with:
//! cargo run --example tts_loop

use std::time::Duration;

use learning_mandarin::Language;
use learning_mandarin::speech::{SpeechEngine, SpeechNotice, SpeechSpeed, UtteranceId};
use rust_glass::context::HostCommand;
use rust_glass::prelude::*;

struct Probe {
    engine: SpeechEngine,
    started_at: f64,
}

impl App for Probe {
    fn setup(&mut self, ctx: &mut Context) {
        self.engine.install_handler(ctx.waker());
        self.started_at = ctx.time;

        let voice = self.engine.voices()[self.engine.default_voice_index()].clone();
        if let Err(error) = self.engine.speak_column(
            "今天",
            SpeechSpeed::Normal,
            &voice,
            UtteranceId::new(1),
            Language::Chinese,
        ) {
            eprintln!("speech failed to start: {error}");
            ctx.host_commands.push(HostCommand::Close);
        }
        // If the backend's waker is broken, close with a diagnostic instead of
        // leaving the probe window open forever.
        ctx.request_repaint_after(Duration::from_secs(10));
    }

    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        let mut finished = false;
        for notice in self.engine.drain_notices() {
            match notice {
                SpeechNotice::Finished { utterance } => {
                    println!("event: finished {utterance:?}");
                    finished = true;
                }
            }
        }
        if finished {
            ctx.host_commands.push(HostCommand::Close);
        } else if ctx.time - self.started_at >= 9.0 {
            eprintln!("timed out waiting for the speech-finished event");
            ctx.host_commands.push(HostCommand::Close);
        }
    }
}

fn main() -> Result<(), String> {
    let engine = SpeechEngine::new()?;
    println!(
        "voices: {}; default: {}",
        engine.voices().len(),
        engine.voices()[engine.default_voice_index()].label(Language::English)
    );
    let app = Probe {
        engine,
        started_at: 0.0,
    };
    let options = Options {
        title: "TTS probe".into(),
        visible: true,
        ..Default::default()
    };
    run(options, app)
}
