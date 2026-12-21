//! The fixed English story cast is separate from the voice that reads menus.
//! Only registered story text acquires a clip. The recording stays in Hearken's
//! pack until the player reaches its scene.
use crate::{Ctx, Ride};
use hearken::{EventPriority, Line};
use serde::Deserialize;
use std::{collections::HashMap, sync::OnceLock};

pub(super) const ROLE: &str = "recorded-story";

#[derive(Clone, Copy, Deserialize, Eq, Hash, PartialEq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Moment {
    Letter,
    Radio,
    Adventure,
    Delivery,
    Waypoint,
    Outcome,
    Home,
}

#[derive(Deserialize)]
struct Cue {
    moment: Moment,
    text: String,
    file: String,
}

type Catalog = HashMap<(Moment, String), String>;
const RATE: u32 = 24_000;
const MAX_SECONDS: f64 = 40.;

fn cues() -> &'static Catalog {
    static INDEX: OnceLock<Catalog> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut catalog = Catalog::new();
        let rows: Vec<Cue> = serde_json::from_str(include_str!("story-cast.json"))
            .expect("fixed story cue catalogue");
        for cue in rows {
            assert!(!cue.text.is_empty());
            assert!(
                !cue.file.is_empty()
                    && cue
                        .file
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            );
            assert!(
                catalog.insert((cue.moment, cue.text), cue.file).is_none(),
                "duplicate story cue"
            );
        }
        catalog
    })
}

pub(super) fn files() -> impl Iterator<Item = &'static str> {
    cues()
        .values()
        .map(String::as_str)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
}

pub(crate) fn has_cast() -> bool {
    !cues().is_empty()
}

/// Recordings cover only the authored story. Captions keep the original text;
/// focus, localized controls and save status remain on the local reader.
pub(crate) fn play(ctx: &mut Ctx<Ride>, moment: Moment, text: &str, following: String) -> bool {
    play_with(ctx, cues(), moment, text, following)
}

pub(super) fn valid_wave(wave: &[u8]) -> Option<f64> {
    if wave.get(24..28)? != RATE.to_le_bytes() {
        return None;
    }
    super::wav_seconds(wave)
}

fn play_with(
    ctx: &mut Ctx<Ride>,
    catalog: &'static Catalog,
    moment: Moment,
    text: &str,
    following: String,
) -> bool {
    if !ctx.translator.is_english() || !super::allow_recorded_reading(ctx) || !ctx.has_commentary()
    {
        return false;
    }
    let Some(clips) = &mut ctx.game.story_clips else {
        return false;
    };
    let mut tail = text;
    let mut playing: Option<(&str, std::sync::Arc<[u8]>)> = None;
    let mut combined = Vec::new();
    let mut length = 0.;
    loop {
        // The scene may end with a live time, reward detail or control prompt.
        // Match authored text from the beginning and give the rest to the reader.
        let next =
            catalog
                .iter()
                .filter_map(|((kind, prefix), file)| {
                    if *kind != moment {
                        return None;
                    }
                    let remaining = tail.strip_prefix(prefix)?;
                    (remaining.is_empty() || remaining.starts_with(char::is_whitespace))
                        .then_some((prefix.len(), file, remaining.trim_start()))
                })
                .max_by_key(|(length, _, _)| *length);
        let Some((_, file, remaining)) = next else {
            break;
        };
        let Some(wave) = clips.load(&format!("performances/story/{file}")) else {
            break;
        };
        let Some(seconds) = valid_wave(&wave) else {
            break;
        };
        if length + seconds + 0.15 > MAX_SECONDS {
            break;
        }
        if let Some((_, first)) = &playing {
            if combined.is_empty() {
                combined.extend_from_slice(first);
            }
            combined.resize(combined.len() + 7_200, 0);
            combined.extend_from_slice(&wave[44..]);
            length += 0.15;
        } else {
            playing = Some((file.as_str(), wave));
        }
        length += seconds;
        tail = remaining;
    }
    let Some((file, mut wave)) = playing else {
        return false;
    };
    if !combined.is_empty() {
        let size = (combined.len() - 44) as u32;
        combined[4..8].copy_from_slice(&(size + 36).to_le_bytes());
        combined[40..44].copy_from_slice(&size.to_le_bytes());
        wave = std::sync::Arc::from(combined);
    }
    let spoken = text[..text.len() - tail.len()].trim_end();
    let following = if tail.is_empty() {
        following
    } else {
        format!("{tail} {following}").trim_end().to_owned()
    };
    ctx.game.story_reading = Some(Reading {
        file,
        wave,
        seconds: length,
        following,
    });
    ctx.commentate(Line::new(ROLE, spoken).priority(EventPriority::Critical));
    true
}

pub(crate) struct Reading {
    pub(super) file: &'static str,
    pub(super) wave: std::sync::Arc<[u8]>,
    pub(super) seconds: f64,
    pub(super) following: String,
}

#[cfg(test)]
#[test]
fn cast_keys_are_valid() {
    let _ = cues();
}

#[cfg(all(test, feature = "kokoro"))]
#[test]
fn fixed_story_queues_the_local_reader_and_can_be_interrupted() {
    use hearken::{Headless, Key, MemoryClips};
    let index: &'static Catalog = Box::leak(Box::new(
        [(
            (Moment::Adventure, "A fixed story.".into()),
            "fixture".into(),
        )]
        .into(),
    ));
    let mut h = Headless::new(crate::World::default(), crate::Title::default());
    h.frame(0.);
    h.app.ctx.game.story_clips = Some(Box::new(MemoryClips::default().with(
        "performances/story/fixture",
        &include_bytes!("../../desk/QUIP.wav")[..],
    )));
    let present = |ctx: &mut Ctx<Ride>| {
        play_with(
            ctx,
            index,
            Moment::Adventure,
            "A fixed story. Local time 07:30.",
            "The current choice and controls.".into(),
        )
    };
    h.clear();
    assert!(present(&mut h.app.ctx));
    let sound = h.sounds.channel_of("fixture").unwrap();
    assert!(h.spoken().is_empty());
    h.sounds.finish(sound);
    h.frame(0.03);
    h.frame(0.03);
    let spoken = h.spoken().join(" ");
    assert!(
        spoken.contains("Local time 07:30. The current choice and controls."),
        "{spoken:?}"
    );
    h.clear();
    assert!(present(&mut h.app.ctx));
    h.press(Key::F2);
    h.frame(0.1);
    assert!(!h.app.ctx.commentary_speaking());
    assert!(h.spoken().is_empty());
    h.app.ctx.settings.game.voice.mode = hearken::voice::VoiceMode::ScreenReader;
    assert!(!present(&mut h.app.ctx));
}

#[cfg(all(test, feature = "kokoro"))]
#[test]
fn reunion_plays_the_home_recording_and_waits_for_the_delivery_reply() {
    use crate::{Book, Page, Title, World};
    use hearken::{Headless, Key, MemoryClips};

    let mut book = Book::default();
    book.start(false);
    book.run.change(Page::Place);
    book.run.cursor = 2;
    book.advance();
    book.advance();
    assert_eq!(book.run.page, Page::Reunion);
    let mut world = World::default();
    world.book = book;
    let mut h = Headless::new(world, Title::default());
    h.frame(0.);
    let home = "Maia runs up the path. The gate swings in. Grandpa drops his trowel. He's at the gate before she can call his name.";
    let reply = h.app.ctx.game.book.run.delivery_story.unwrap().outro(crate::City::Auckland).unwrap();
    let names = [home, reply].map(|text| cues()[&(Moment::Home, text.to_owned())].as_str());
    let wave = &include_bytes!("../../desk/QUIP.wav")[..];
    let clips = names.iter().fold(MemoryClips::default(), |clips, name| {
        clips.with(&format!("performances/story/{name}"), wave)
    });
    h.app.ctx.game.story_clips = Some(Box::new(clips));
    h.press(Key::Return);
    assert_eq!(h.phase(), Some("reunion"));
    assert!(h.sounds.channel_of(names[0]).is_some());
    h.frame(7.);
    assert_eq!(h.phase(), Some("reunion"));
    let run = &h.app.ctx.game.book.run;
    assert_eq!(Some(run.elapsed), run.duration());
    assert!(h.app.ctx.commentary_speaking());
    h.press(Key::F2);
    h.frame(0.1);
    assert_eq!(h.phase(), Some("route"));
}
