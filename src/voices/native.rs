//! Keep the player alive while Hearken's detached voice worker releases ONNX.
//! A short session can otherwise exit during the very first model load.
use crate::{Ctx, Ride};
use hearken::voice::{
    package_dir, Error, Kokoro, Speech, Synth, Voice, VoiceConfig, NOT_INSTALLED,
};
use std::ops::{Deref, DerefMut};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

// Field order matters on both sides of the channel. Closing Voice disconnects
// the request queue before we wait. The model is destroyed before its sender.
pub(super) struct Pilot {
    voice: Voice<Ride>,
    _drain: Drain,
}

struct Model {
    engine: Kokoro,
    _alive: Sender<()>,
}

struct Drain(Receiver<()>);

impl Drop for Drain {
    fn drop(&mut self) {
        // No messages are sent. Disconnection covers reloads, failed loads
        // and pending synthesis. Bound the wait if a native library stalls.
        let _ = self.0.recv_timeout(Duration::from_secs(10));
    }
}

impl Pilot {
    pub(super) fn new(ctx: &Ctx<Ride>, config: VoiceConfig) -> Self {
        let (tx, rx) = channel();
        let voice = Voice::with_loader(ctx, config, move |config, voices| {
            let dir = voices
                .and_then(package_dir)
                .ok_or_else(|| NOT_INSTALLED.to_string())?;
            let lexicon = config.lexicon.clone();
            let alive = tx.clone();
            Ok(Box::new(move || {
                let mut engine = Kokoro::load(&dir)?;
                if let Some(path) = lexicon {
                    engine.add_lexicon(&path)?;
                }
                Ok(Box::new(Model {
                    engine,
                    _alive: alive,
                }))
            }))
        });
        Self {
            voice,
            _drain: Drain(rx),
        }
    }
}

impl Synth for Model {
    fn speakers(&self) -> Vec<String> {
        self.engine.speakers()
    }
    fn synthesize(&mut self, text: &str, voice: &str, rate: f32) -> Result<Speech, Error> {
        self.engine.synthesize(text, voice, rate)
    }
}

impl Deref for Pilot {
    type Target = Voice<Ride>;
    fn deref(&self) -> &Self::Target {
        &self.voice
    }
}

impl DerefMut for Pilot {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.voice
    }
}
