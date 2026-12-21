//! Exercise the same Hearken input, speech, mixing and graphics paths as the game.
mod support;

use santas_world_tour::{voices, Control, Ride, Title, World};
use hearken::{
    visuals::Renderer,
    Bus, Chord, Headless,
    Key::{self, *},
};

type Game = Headless<Ride>;
fn keys(h: &mut Game, keys: &[Key]) {
    for &key in keys {
        crate::support::key(h, key);
    }
}
fn game() -> Game {
    Game::new(World::default(), Title::default())
}

#[test]
fn keypad_focus_help_and_remapping() {
    let mut h = Game::new(support::legacy_chapter(World::default()), Title::default());
    keys(&mut h, &[KpEnter; 7]);
    assert_eq!(h.phase(), Some("gift"));
    h.clear();
    h.press(R);
    let said = h.spoken().join(" ");
    assert!(
        said.contains("warm") && said.contains("What would help Grandpa"),
        "{said}"
    );
    h.app.ctx.bindings.set_chord(Control::Next, Chord::plain(N));
    h.clear();
    keys(&mut h, &[F1, Right]);
    assert!(h.spoken()[0].contains("N change"), "{:?}", h.spoken());
    assert_eq!(h.app.ctx.game.book.run.cursor, 0);
    keys(&mut h, &[N, KpEnter, Left, KpEnter]);
    assert_eq!(h.phase(), Some("reunion"));
    h.frame(8.);
    h.press(Space);
    h.frame(10.);
    keys(
        &mut h,
        &[KpEnter, Space, KpEnter, KpEnter, KpEnter, KpEnter],
    );
    assert_eq!(h.phase(), Some("ending"));
}

#[test]
fn radio_queues_behind_help_and_landing_leaves_no_trailing_event() {
    let mut h = game();
    keys(
        &mut h,
        &[
            Return, Return, Return, Return, Return, Return, Return, Right, Return, Left, Return,
        ],
    );
    assert_eq!(h.phase(), Some("delivery_finish"));
    keys(&mut h, &[Return]);
    h.frame(7.);
    keys(&mut h, &[Return, Space]);
    h.frame(8.);
    assert_eq!(h.phase(), Some("flight"));
    let duration = h.app.ctx.game.book.run.duration().unwrap();
    h.frame(duration * 0.5 - 0.01);
    h.press(F1);
    h.clear();
    h.frame(0.02);
    assert_eq!(h.phase(), Some("radio"));
    {
        let speech = h.speech.borrow();
        assert_eq!(speech.stop_calls(), 0);
        let entry = &speech.entries()[0];
        assert!(
            !entry.interrupt && entry.text.contains("1 of 2"),
            "{entry:?}"
        );
    }
    keys(&mut h, &[Return, Return]);
    h.clear();
    h.frame(60.);
    assert_eq!(h.phase(), Some("approach"));
    assert!(h.speech.borrow().stop_event_calls() > 0);
    assert!(!h.speech.borrow().entries()[0].interrupt);
}

#[cfg(feature = "kokoro")]
#[test]
fn pip_obeys_interrupts_volume_and_braille_only() {
    use hearken::voice::{FakeVoice, VoiceMode};
    for i in 0..5 {
        let mut h = game();
        let (voice, log) = FakeVoice::new();
        h.app.ctx.set_commentary(Box::new(voice));
        match i {
            1 => h.app.ctx.settings.speech.braille_only = true,
            2 => h.app.ctx.settings.audio.set_volume(Bus::VOICE, 0),
            3 => h.app.ctx.settings.game.voice.mode = VoiceMode::Off,
            4 => h.app.ctx.settings.game.voice.mode = VoiceMode::ScreenReader,
            _ => {}
        }
        voices::prime(&mut h.app.ctx);
        h.clear();
        crate::support::key(&mut h, Return);
        if i == 0 {
            assert_eq!(log.primed().len(), 2);
            assert!(log.texts()[0].contains("Polar Intelligence Pilot"));
            let count = log.stops();
            keys(&mut h, &[Space, Left, Up, A]);
            assert_eq!(log.stops(), count);
            h.press(F2);
            assert!(log.stops() > count);
            assert!(h
                .app
                .visual_scene()
                .lines
                .join(" ")
                .contains("Polar Intelligence Pilot"));
            h.press(R);
        } else {
            assert!(log.texts().is_empty());
        }
        assert!(h.spoken().join(" ").contains("Polar Intelligence Pilot"));
    }
}

fn sample_wav() -> Vec<u8> {
    let n = 48000u32;
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((36 + n).to_le_bytes());
    bytes.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    bytes.extend(24000u32.to_le_bytes());
    bytes.extend(n.to_le_bytes());
    bytes.extend(b"\x02\0\x10\0data");
    bytes.extend(n.to_le_bytes());
    bytes.resize(n as usize + 44, 0);
    bytes
}

#[test]
fn local_reading_is_optional_interruptible_and_has_text_fallback() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("letter-auckland.wav");
    for valid in [false, true] {
        let mut data = sample_wav();
        if !valid {
            data.truncate(58);
        }
        std::fs::write(&path, data).unwrap();
        let mut h = Game::new(support::legacy_chapter(World::with_performances(dir.path())), Title::default());
        keys(
            &mut h,
            &[Return, Return, Return, Return, Return, Return],
        );
        h.clear();
        h.press(V);
        assert!(h.app.visual_scene().caption.contains("back garden"));
        assert_eq!(h.app.ctx.commentary_speaking(), valid);
        if !valid {
            assert!(h.spoken().join(" ").contains("back garden"));
        }
        h.press(F2);
        assert!(!h.app.ctx.commentary_speaking());
        #[cfg(feature = "kokoro")]
        if valid {
            use hearken::voice::VoiceMode;
            for mode in [VoiceMode::ScreenReader, VoiceMode::Off] {
                h.app.ctx.settings.game.voice.mode = mode;
                h.clear();
                h.press(V);
                assert!(!h.app.ctx.commentary_speaking());
                assert!(h.spoken().join(" ").contains("back garden"));
            }
            h.app.ctx.settings.game.voice.mode = VoiceMode::Ai;
        }
        h.app.ctx.settings.audio.set_volume(Bus::MASTER, 0);
        h.clear();
        h.press(V);
        assert!(h.spoken().join(" ").contains("back garden"));
    }
    let parts = voices::script();
    let files = parts
        .iter()
        .map(|p| &p.file)
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(files.len(), parts.len());
    assert!(files
        .iter()
        .any(|name| name.as_str() == "santa-honolulu-porch.wav"));
}

#[test]
fn braille_output_is_selectable_and_saved_from_the_speech_menu() {
    use hearken::speech::{
        fakes::{FakeRegistry, FakeVoice},
        Speech, VoiceFeatures,
    };
    let mut h = game();
    let reader = FakeVoice::new("NVDA", 103, VoiceFeatures::BRAILLING);
    let registry = FakeRegistry::new(vec![reader.clone()]);
    h.app.ctx.speech = Box::new(Speech::with_registry(Box::new(registry), None));
    h.app.ctx.apply_speech_settings();
    keys(&mut h, &[Down, Down, Return, Down, Down, Return, Up]);
    assert!(
        reader
            .spoken()
            .last()
            .unwrap()
            .0
            .contains("speech and braille"),
        "{:?}",
        h.app.top_lines()
    );
    let spoken = reader.spoken().len();
    crate::support::key(&mut h, Return);
    assert!(h.app.ctx.settings.speech.braille_only);
    assert!(reader.brailled().last().unwrap().contains("braille only"));
    assert_eq!(reader.spoken().len(), spoken);
    let bytes = std::fs::read(h.app.ctx.paths.settings_file()).unwrap();
    let saved: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(saved["speech"]["braille_only"], true);
    h.press(Left);
    assert!(!h.app.ctx.settings.speech.braille_only);
    assert!(reader.spoken().len() > spoken);
}

#[test]
fn journal_resets_scroll_and_resizes_without_side_effects() {
    let mut h = Game::new(support::legacy_chapter(World::default()), Title::default());
    keys(&mut h, &[Return, Return, Return, Return, Return, J]);
    let mut screen = Renderer::default();
    let mut scene = h.app.visual_scene();
    scene.text_percent = 200;
    scene.high_contrast = true;
    let size = (960, 540);
    screen.build(&scene, size, true);
    screen.scroll(19, false);
    screen.build(&scene, size, true);
    h.press(Right);
    let mut next = h.app.visual_scene();
    next.text_percent = 200;
    next.high_contrast = true;
    assert!(next.lines[0].starts_with("> "));
    assert_ne!(scene.lines[0], next.lines[0]);
    let before = h.app.ctx.game.book.clone();
    screen.build(&next, size, true);
    let mut clean = Renderer::default();
    clean.build(&next, size, true);
    let counts = |s: &Renderer| s.painter.batches.each_ref().map(|b| b.vertices.len());
    assert_eq!(counts(&screen), counts(&clean));
    for size in [(640, 480), (1920, 1080), (800, 1080), (1280, 720)] {
        assert!(screen.build(&next, size, false));
        assert!(!screen.build(&next, size, false));
        for batch in &screen.painter.batches {
            assert!(batch
                .vertices
                .iter()
                .all(|v| v.position.x.is_finite() && v.position.y.is_finite()));
        }
    }
    assert_eq!(before, h.app.ctx.game.book);
}

#[test]
fn journal_letter_cannot_reveal_the_reward() {
    let mut h = Game::new(support::legacy_chapter(World::default()), Title::default());
    keys(&mut h, &[Return, Return, Return, Return, Return]);
    let letter = h.app.visual_scene().shapes;
    keys(&mut h, &[Return, J]);
    assert_eq!(h.app.visual_scene().shapes, letter);
    keys(&mut h, &[Escape, Right, Return, Left, Return]);
    h.frame(8.);
    keys(&mut h, &[J, Right]);
    assert_ne!(h.app.visual_scene().shapes, letter);
}

#[test]
fn translated_templates_reorder_fields_in_speech_and_graphics() {
    let mut h = Game::new(support::legacy_chapter(World::default()), Title::default());
    let dir = h.app.ctx.paths.data_dir.join("lang");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("es.po"),
        r#"msgid ""
msgstr ""
"Language: es\n"
"X-Language-Name: Spanish\n"
"X-Language-Autonym: Español\n"

msgid "Choose a gift"
msgstr "Elige un regalo"

msgid "{city}. {goal}."
msgstr "{goal} en {city}."

msgid "A woollen scarf"
msgstr "Una bufanda de lana"
"#,
    )
    .unwrap();
    h.app.ctx.set_language("es");
    keys(
        &mut h,
        &[Return, Return, Return, Return, Return, Return],
    );
    for text in [h.spoken().join(" "), h.app.visual_scene().lines.join(" ")] {
        assert!(text.contains("Elige un regalo en Auckland."), "{text}");
        assert!(text.contains("Una bufanda de lana"), "{text}");
    }
}
