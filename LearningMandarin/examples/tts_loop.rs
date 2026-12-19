//! Diagnostic: verify that AVSpeechSynthesizer delegate events reach a
//! rust-glass/winit event loop through the app's Waker.
//!
//! cargo run --example tts_loop

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use avspeechsynthesizer::prelude::*;
use rust_glass::context::HostCommand;
use rust_glass::prelude::*;

struct Probe {
    synth: SpeechSynthesizer,
    events: Arc<Mutex<VecDeque<String>>>,
}

impl App for Probe {
    fn setup(&mut self, ctx: &mut Context) {
        let waker = ctx.waker().expect("a live window has a waker");
        let events = Arc::clone(&self.events);
        self.synth.set_event_handler(move |event| {
            let message = match event {
                SpeechEvent::DidStart(_) => "start".to_owned(),
                SpeechEvent::DidFinish(_) => "finish".to_owned(),
                SpeechEvent::DidCancel(_) => "cancel".to_owned(),
                SpeechEvent::WillSpeakMarker { marker, .. } => {
                    format!("marker {:?}", marker.bookmark_name)
                }
                SpeechEvent::WillSpeakRangeOfSpeechString {
                    character_range, ..
                } => {
                    format!("range {:?}", character_range)
                }
                _ => "other".to_owned(),
            };
            if let Ok(mut queue) = events.lock() {
                queue.push_back(message);
            }
            waker.wake();
        });

        let voice = SpeechSynthesisVoice::speech_voices()
            .unwrap()
            .into_iter()
            .find(|voice| voice.name() == "Tingting" && voice.language() == "zh-CN")
            .unwrap();
        let ssml = "<speak><mark name=\"g1\"/><mark name=\"0\"/>今<mark name=\"1\"/>天<mark name=\"2\"/>我</speak>";
        let utterance = SpeechUtterance::from_ssml(ssml)
            .unwrap()
            .with_voice(voice)
            .with_rate(0.5)
            .with_volume(0.0);
        self.synth.speak(&utterance).unwrap();
    }

    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        let events = {
            let mut queue = self.events.lock().unwrap();
            queue.drain(..).collect::<Vec<_>>()
        };
        for event in events {
            println!("event: {event}");
            if event == "finish" || event == "cancel" {
                ctx.host_commands.push(HostCommand::Close);
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
}

fn main() -> Result<(), String> {
    let events = Arc::new(Mutex::new(VecDeque::new()));
    let app = Probe {
        synth: SpeechSynthesizer::new().map_err(|e| e.to_string())?,
        events: Arc::clone(&events),
    };
    let options = Options {
        title: "TTS probe".into(),
        visible: false,
        ..Default::default()
    };
    let result = run(options, app);
    let events = events.lock().unwrap();
    println!("collected {} events: {:?}", events.len(), *events);
    result
}
