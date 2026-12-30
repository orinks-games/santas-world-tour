//! A single interruptible performance through Hearken's commentary channel.
//! Only start a cue after the actual preceding sound has finished. In
//! particular an optional sung ident has no estimated or hard-coded delay.
use super::{
    copy::{Cue, Speaker},
    lines, Desk,
};
use crate::{Ctx, Ride};
use hearken::{audio::Start, Bus, Sound};
use std::{collections::VecDeque, sync::Arc};
#[cfg(any(not(feature = "packed-audio"), test))]
use std::{io::Read, path::Path};

pub(crate) const MASTER: &str = "station/holiday_day_ident_breakfast_bells.wav";
pub(crate) const ROLE: &str = "parcel-desk";
pub(crate) const SQUARE_FILE: &str = "santa-desk-square.wav";

pub(crate) fn grandma_file(id: &str) -> String {
    format!("grandma-{id}.wav")
}

// The official export has a 44-byte PCM header. Accept normal RIFF metadata
// chunks too, but never feed an unchecked user path or an unbounded file to
// the mixer. Package assembly checks the hash of the official master.
pub(crate) fn pcm(bytes: &[u8]) -> bool {
    fn u32le(b: &[u8]) -> usize {
        u32::from_le_bytes(b[..4].try_into().unwrap()) as usize
    }
    if bytes.len() < 44
        || &bytes[..4] != b"RIFF"
        || &bytes[8..12] != b"WAVE"
        || u32le(&bytes[4..]) != bytes.len() - 8
    {
        return false;
    }
    let mut offset = 12;
    let mut format = false;
    let mut samples = false;
    while offset + 8 <= bytes.len() {
        let head = &bytes[offset..];
        let len = u32le(&head[4..]);
        if len > head.len() - 8 {
            return false;
        }
        match &head[..4] {
            b"fmt " if !format && len >= 16 => {
                let f = &head[8..];
                format = f[..4] == [1, 0, 2, 0]
                    && u32le(&f[4..]) == 44100
                    && u32le(&f[8..]) == 176400
                    && f[12..16] == [4, 0, 16, 0];
                if !format {
                    return false;
                }
            }
            b"data"
                if format
                    && !samples
                    && (17640..=1764000).contains(&len)
                    && len.is_multiple_of(4) =>
            {
                samples = true
            }
            b"data" | b"fmt " => return false,
            _ => {}
        }
        offset += 8 + len + len % 2;
    }
    format && samples && offset == bytes.len()
}

#[cfg(any(not(feature = "packed-audio"), test))]
pub(crate) fn master(root: &Path) -> Option<Arc<[u8]>> {
    let path = root.join(MASTER);
    let meta = path.metadata().ok()?;
    if !meta.is_file() || meta.len() > 1_800_000 {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(1_800_001)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= 1_800_000 && pcm(&bytes)).then(|| Arc::from(bytes))
}

#[cfg(any(feature = "kokoro", not(feature = "stub-audio")))]
fn effect(key: &str) -> Option<&'static [u8]> {
    macro_rules! effects {
        ($($name:literal),*)=>{match key {
            $($name=>Some(&include_bytes!(concat!("../../desk/fx-",$name,".wav"))[..]),)*
            _=>None
        }}
    }
    effects!("private", "brake", "off", "gate", "letter", "choir", "theme")
}

#[cfg(all(feature = "stub-audio", not(feature = "kokoro")))]
fn effect(_key: &str) -> Option<&'static [u8]> {
    None
}

#[derive(Default)]
pub(crate) struct Production {
    queue: VecDeque<Cue>,
    ident: Option<Arc<[u8]>>,
}

impl Production {
    pub(crate) fn new(ident: Option<Arc<[u8]>>) -> Self {
        if ident.is_some() {
            log::info!("Parcel Desk: loaded {MASTER} (stereo PCM, 44100 Hz)");
        } else {
            log::info!("Parcel Desk: original station cue (no compatible {MASTER})");
        }
        Self {
            ident,
            ..Self::default()
        }
    }
    pub(crate) fn ready(ctx: &Ctx<Ride>, desk: Desk) -> bool {
        desk.cues(&ctx.game.book.run)
            .into_iter()
            .all(|cue| match cue {
                Cue::Line(Speaker::Grandma, id, _) => {
                    ctx.game.parts.contains_key(&grandma_file(id))
                }
                Cue::Line(Speaker::Pip, id, _) => lines::audio(id).is_some(),
                Cue::Line(Speaker::Santa, _, _) => ctx.game.parts.contains_key(SQUARE_FILE),
                _ => true,
            })
    }

    pub(crate) fn clear(&mut self) {
        self.queue.clear()
    }
    pub(crate) fn start(&mut self, ctx: &mut Ctx<Ride>, desk: Desk) -> Option<Sound> {
        self.queue = desk.cues(&ctx.game.book.run).into();
        ctx.transcribe(ctx.tr(desk.heading()));
        self.next(ctx)
    }
    pub(crate) fn next(&mut self, ctx: &mut Ctx<Ride>) -> Option<Sound> {
        while let Some(cue) = self.queue.pop_front() {
            let (key, bytes, caption, level): (&str, Arc<[u8]>, String, f32) = match cue {
                Cue::Line(person, id, words) => {
                    let who = person.name();
                    (
                        id,
                        match person {
                            Speaker::Grandma => ctx.game.parts.get(&grandma_file(id))?.clone(),
                            Speaker::Pip => Arc::from(lines::audio(id)?),
                            Speaker::Santa => ctx.game.parts.get(SQUARE_FILE)?.clone(),
                        },
                        if id == "ID" || lines::is_show_title(id) {
                            format!("[voice] {words}")
                        } else {
                            format!("[voice] {who}. {words}")
                        },
                        1.,
                    )
                }
                Cue::Effect(id, words) => (id, Arc::from(effect(id)?), words.into(), 1.),
                Cue::Ident => {
                    if let Some(bytes) = &self.ident {
                        (
                            MASTER,
                            bytes.clone(),
                            "Channel 3000. Christmas on 87.7 FM.".into(),
                            0.82,
                        )
                    } else {
                        self.fallback();
                        continue;
                    }
                }
            };
            let sound = ctx.audio.try_play_clip(
                key,
                bytes,
                Bus::VOICE,
                Start {
                    volume: level,
                    ..Start::ONCE
                },
            );
            if let Ok(sound) = sound {
                if sound != Sound::NONE {
                    ctx.transcribe(caption);
                    // Commentary keeps the duck engaged while the sound plays.
                    ctx.hold_duck(0.15);
                    return Some(sound);
                }
            }
            if key == MASTER {
                self.fallback();
            } else {
                // If the output device was lost, the reader can finish the
                // story without a competing audio queue.
                let mut words = vec![caption];
                for cue in self.queue.drain(..) {
                    match cue {
                        Cue::Line(person, "SQUARE" | "CLAIM", text) => {
                            words.push(crate::line(
                                ctx,
                                "{speaker}. {words}",
                                &[("speaker", ctx.tr(person.name())), ("words", ctx.tr(text))],
                            ));
                        }
                        Cue::Line(_, _, text) | Cue::Effect(_, text) => words.push(text.into()),
                        Cue::Ident => {}
                    }
                }
                ctx.say(words.join(" "));
                break;
            }
        }
        None
    }
    fn fallback(&mut self) {
        self.queue.push_front(lines::ID);
        self.queue
            .push_front(Cue::Effect("theme", "The station bells ring."));
    }
}
