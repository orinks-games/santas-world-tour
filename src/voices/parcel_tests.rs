//! Exercise the actual commentary queue against Hearken's controllable mixer.
use super::*;
use hearken::{Headless, Key::*};
use std::fs;

type Game = Headless<Ride>;

fn setup(ident: Option<Arc<[u8]>>) -> Game {
    let mut world = World::default();
    world.book.start(true);
    let mut h = Game::new(world, crate::Title::default());
    h.app.ctx.set_commentary(Box::new(Cast {
        pip: None,
        station: Production::new(ident),
        prompt: None,
        pending_pip: None,
        story_followup: None,
        performance: None,
    }));
    // A single known PCM fixture exercises the queue without a private cast.
    let fixture: Arc<[u8]> = Arc::from(&include_bytes!("../../desk/QUIP.wav")[..]);
    for take in crate::desk::takes()
        .into_iter()
        .filter(|take| take.voice == "Mora")
    {
        h.app
            .ctx
            .game
            .parts
            .insert(production::grandma_file(take.name), fixture.clone());
    }
    h.app.ctx.settings.game.quiet_pip = true;
    for k in [Return, Return] {
        h.press(k)
    }
    h.clear();
    h.press(Return);
    assert_eq!(h.phase(), Some("press"));
    h
}

fn finish(h: &mut Game, key: &str) {
    let handle = h
        .sounds
        .channel_of(key)
        .unwrap_or_else(|| panic!("expected {key}, got {:?}", h.played()));
    h.sounds.finish(handle);
    h.frame(0.03);
    h.frame(0.03);
}

const SANTA_SQUARE: &str = "Santa. I heard that. So we’re square, then?";
const LAST_CALL_TAIL: [&str; 5] = [
    "For the record, Santa did a good job tonight.",
    "Microphone off. Private line.",
    "Pip. We're off the air, Grandma. I'll tell him.",
    SANTA_SQUARE,
    "Grandma. I said you did a good job, Santa. I didn't say I'd dropped the claim.",
];

fn last_call(h: &mut Game) {
    use crate::desk::{Byline, Desk, Lead};
    h.press(F2);
    h.clear();
    let byline = Byline {
        lead: Lead::Gate,
        second: false,
        short: false,
        update: None,
    };
    h.app.ctx.game.book.run.desk = Some(Desk::LastWord(byline));
    h.app.ctx.game.parts.insert(
        production::SQUARE_FILE.into(),
        Arc::from(&include_bytes!("../../desk/QUIP.wav")[..]),
    );
}

#[test]
fn last_call_waits_for_pip_and_replays_the_interruption_once() {
    let mut h = setup(None);
    last_call(&mut h);
    assert!(script()
        .iter()
        .any(|part| part.file == production::SQUARE_FILE
            && part.speaker == "Santa"
            && SANTA_SQUARE.strip_prefix("Santa. ") == Some(part.text)));
    for interrupt in [true, false] {
        h.clear();
        h.press(V);
        for id in ["theme", "LAST", "letter", "NAME", "gate", "JOB", "off"] {
            finish(&mut h, id);
        }
        h.frame(0.4);
        assert!(h.sounds.channel_of("PRIVATE").is_some());
        assert!(h.sounds.channel_of("SQUARE").is_none());
        finish(&mut h, "PRIVATE");
        assert!(h.sounds.channel_of("SQUARE").is_some());
        assert!(h.sounds.channel_of("CLAIM").is_none());
        if interrupt {
            h.press(F2);
            h.frame(1.);
            assert!(!h.app.ctx.commentary_speaking());
            assert!(h.sounds.channel_of("CLAIM").is_none());
        } else {
            finish(&mut h, "SQUARE");
            finish(&mut h, "CLAIM");
            assert!(h.spoken().join(" ").contains("Enter continues"));
            assert!(h
                .played()
                .ends_with(&["JOB", "off", "PRIVATE", "SQUARE", "CLAIM"].map(str::to_owned)));
        }
        assert_eq!(h.played().iter().filter(|key| *key == "SQUARE").count(), 1);
    }
}

#[test]
fn last_call_attributes_text_on_every_byline_and_in_reader_replays() {
    use crate::desk::{Byline, Desk, Lead};
    let mut h = setup(None);
    last_call(&mut h);
    let tail = LAST_CALL_TAIL.join(" ");
    for lead in [Lead::Gate, Lead::Cart, Lead::Deck, Lead::Quay] {
        for second in [false, true] {
            let byline = Byline {
                lead,
                second,
                short: false,
                update: None,
            };
            let ctx = &h.app.ctx;
            let text = Desk::LastWord(byline).text(ctx);
            assert!(text.ends_with(&tail), "{text}");
            assert_eq!(text.matches(SANTA_SQUARE).count(), 1);
            assert!(!Desk::Report(byline).text(ctx).contains(SANTA_SQUARE));
            assert!(!Desk::Envelope(byline).text(ctx).contains(SANTA_SQUARE));
        }
    }
    for (mode, braille_only) in [
        (VoiceMode::ScreenReader, false),
        (VoiceMode::Off, false),
        (VoiceMode::Ai, true),
    ] {
        h.app.ctx.settings.game.voice.mode = mode;
        h.app.ctx.settings.speech.braille_only = braille_only;
        h.clear();
        h.press(V);
        assert!(h.spoken().join(" ").contains(&tail));
        assert!(!h.app.ctx.commentary_speaking());
        assert!(h.sounds.channel_of("SQUARE").is_none());
        h.press(J);
        h.clear();
        h.press(V);
        assert!(h.spoken().join(" ").contains(&tail));
        h.press(Escape);
    }
}

fn reach_news(h: &mut Game) {
    for k in [Return, Return, Return, Right, Return, Left, Return] {
        h.press(k)
    }
    h.frame(7.);
    h.press(Space);
    h.frame(8.);
    for k in [Return, Space, Return, Return] {
        h.press(k)
    }
    assert_eq!(h.phase(), Some("press"));
    finish(h, "private");
    finish(h, "GATE");
    assert!(h.spoken().join(" ").contains("Name Maia"));
    h.press(R);
    h.clear();
    h.press(Return);
    assert_eq!(h.phase(), Some("press"));
}

#[test]
fn private_call_is_interruptible_replayable_and_held_until_the_audio_finishes() {
    let mut h = setup(None);
    finish(&mut h, "private");
    h.frame(45.);
    assert!(h.spoken().is_empty());
    finish(&mut h, "QUIP");
    assert!(h.sounds.channel_of("BRAKES").is_some());
    h.press(F2);
    h.clear();
    h.frame(50.);
    assert!(!h.app.ctx.commentary_speaking());
    assert!(h.spoken().is_empty());
    assert!(!h.played().iter().any(|k| k == "NEXT"));
    h.press(V);
    finish(&mut h, "private");
    finish(&mut h, "QUIP");
    h.press(J);
    assert!(!h.app.ctx.commentary_speaking());
    let read = hearken::ControllerButton::RightTrigger;
    h.send(hearken::InputEvent::button(read));
    h.send(hearken::InputEvent::button_up(read));
    h.press(Z);
    finish(&mut h, "private");
    h.press(Escape);
    assert!(!h.app.ctx.commentary_speaking());
    h.clear();
    h.press(V);
    for id in [
        "private",
        "QUIP",
        "BRAKES",
        "NEXT",
        "ALASKA",
        "brake",
        "ROOF",
        "BUCKET",
        "DEPARTMENT",
    ] {
        assert!(h.spoken().is_empty());
        finish(&mut h, id);
    }
    assert_eq!(h.spoken().len(), 1);
    assert!(h.spoken()[0].contains("Enter continues"));
}

#[test]
fn the_engine_reader_replaces_the_whole_performance_when_silent_or_disabled() {
    for setting in 0..5 {
        let mut h = setup(None);
        h.press(F2);
        let settings = &mut h.app.ctx.settings;
        match setting {
            0 => settings.game.voice.mode = VoiceMode::ScreenReader,
            1 => settings.game.voice.mode = VoiceMode::Off,
            2 => settings.audio.set_volume(Bus::VOICE, 0),
            3 => settings.audio.set_volume(Bus::MASTER, 0),
            _ => settings.speech.braille_only = true,
        };
        h.clear();
        h.press(V);
        assert!(!h.app.ctx.commentary_speaking(), "{setting}");
        assert!(!h.played().iter().any(|k| k == "private"));
        assert!(
            h.spoken().join(" ").contains("Next question."),
            "{setting}: {:?}",
            h.spoken()
        );
    }
}

#[test]
fn recorded_scene_plays_while_pips_model_is_loading() {
    struct Loading;
    impl Commentary<Ride> for Loading {
        fn status(&self) -> Option<String> {
            Some("Pip's local model is loading".into())
        }

        fn speak(&mut self, ctx: &mut Ctx<Ride>, line: Line<NoCategory>) {
            assert_eq!(line.speaker, "santa-honolulu-porch.wav");
            ctx.transcribe(line.text);
        }
    }

    let mut h = Game::new(World::default(), crate::Title::default());
    let ctx = &mut h.app.ctx;
    ctx.set_commentary(Box::new(Loading));
    ctx.game.book.run.at = crate::City::Honolulu;
    ctx.game.book.run.page = Page::Porch;
    let part = recorded_scene(&ctx.game.book.run).unwrap();
    ctx.game.parts.insert(
        part.file,
        Arc::from(&include_bytes!("../../desk/QUIP.wav")[..]),
    );
    assert!(!ai(ctx));
    assert!(play_recorded_scene(ctx));
    ctx.settings.game.voice.mode = VoiceMode::ScreenReader;
    assert!(!play_recorded_scene(ctx));
    ctx.settings.game.voice.mode = VoiceMode::Ai;
    ctx.settings.speech.braille_only = true;
    assert!(!play_recorded_scene(ctx));
}

#[test]
fn optional_station_master_is_bounded_and_never_talked_over() {
    use production::MASTER;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(MASTER);
    fs::create_dir(path.parent().unwrap()).unwrap();
    assert!(production::master(dir.path()).is_none());
    // Synthetic stereo silence of the same duration as the owned recording.
    let mut data =
        b"RIFF....WAVEfmt \x10\0\0\0\x01\0\x02\0\x44\xac\0\0\x10\xb1\x02\0\x04\0\x10\0data...."
            .to_vec();
    data.resize(1_554_684, 0);
    data[4..8].copy_from_slice(&1_554_676_u32.to_le_bytes());
    data[40..44].copy_from_slice(&1_554_640_u32.to_le_bytes());
    fs::write(&path, &data).unwrap();
    let master = production::master(dir.path()).unwrap();
    data[22] = 1;
    for bad in [&data[..32], &data[..], &vec![0; 1_800_001]] {
        fs::write(&path, bad).unwrap();
        assert!(production::master(dir.path()).is_none());
    }
    let mut h = setup(Some(master));
    reach_news(&mut h);
    h.frame(16.);
    assert!(h.spoken().is_empty());
    assert!(!h
        .played()
        .iter()
        .any(|k| matches!(k.as_str(), "theme" | "ID" | "DESK")));
    finish(&mut h, MASTER);
    finish(&mut h, "DESK");
    h.press(V);
    assert!(h.sounds.channel_of(MASTER).is_some());
    h.press(F2);
    h.frame(16.);
    assert!(!h.app.ctx.commentary_speaking());
    h.press(V);
    h.press(Return);
    assert_eq!(h.phase(), Some("ending"));
    h.clear();
    h.frame(16.);
    assert!(!h.played().iter().any(|k| k == "DESK"));
    let mut h = setup(None);
    reach_news(&mut h);
    for key in ["theme", "ID", "DESK", "MAIA", "gate", "off", "SHORT"] {
        finish(&mut h, key)
    }
    assert!(h.spoken().join(" ").contains("Enter continues"));
}
