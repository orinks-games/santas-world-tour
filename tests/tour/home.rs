use super::*;
use santas_world_tour::{
    crossing::{Echo, Tone},
    home::Opening,
    progress::Ending,
    radio::Call,
    Control,
};
use hearken::{Bus, Chord, ControllerButton as Pad, InputEvent, Key};

fn before_gate(aerial: bool, second: bool, sea: bool) -> Game {
    use Page::*;
    let mut h = Game::new(World::default(), Title::default());
    crate::support::key(&mut h, Return);
    for _ in 0..180 {
        let r = &h.app.ctx.game.book.run;
        match r.page {
            Home => return h,
            Pack => choose(&mut h, aerial as usize),
            Gift => choose(&mut h, 1),
            Place => choose(&mut h, 2),
            DeliveryFinish => {
                let option = usize::from(matches!(r.at, City::Istanbul | City::Nairobi));
                choose(&mut h, option);
            }
            Reunion | Lift => h.frame(9.),
            Route => {
                let index = r
                    .routes()
                    .iter()
                    .position(|c| *c == CITIES[r.visited.len()])
                    .unwrap();
                choose(&mut h, index);
            }
            Radio => {
                let call = r.call.unwrap();
                h.clear();
                choose(&mut h, second as usize);
                if call == Call::Tracker {
                    let tone = if second { "lesson" } else { "bell" };
                    assert!(h.played().iter().any(|k| k == tone));
                }
            }
            Runway => {
                if sea && r.offered().is_some() {
                    h.press(Right)
                }
                h.press(Space)
            }
            Encounter => explore(&mut h, false, second),
            Approach => h.press(Space),
            Delivery => solve(&mut h, false),
            _ => crate::support::key(&mut h, Return),
        }
    }
    panic!("The gate did not appear");
}

fn pad(h: &mut Game, key: Pad) {
    crate::support::button(h, key);
    h.send(InputEvent::button_up(key));
}

#[test]
fn hush_radio_and_tape_are_personal_on_all_three_returns() {
    for (aerial, second, ending, score, phrase) in [
        (
            false,
            false,
            Ending::Choir,
            "home_choir",
            "secret call sign",
        ),
        (false, true, Ending::Keeper, "home_keeper", "foghorn"),
        (true, false, Ending::Maker, "home_maker", "map on the lid"),
        (true, true, Ending::Maker, "home_maker", "Paid in full"),
    ] {
        let sea = aerial || second;
        let mut h = before_gate(aerial, second, sea);
        let file = h.app.ctx.vault.read("ride.json").trusted().unwrap();
        let n = if sea { 3 } else { 2 };
        assert_eq!(h.app.ctx.game.book.run.options().len(), n);
        let before = h.app.ctx.game.book.clone();
        for i in 0..n {
            let mut h = Game::new(World::default(), Install(file.clone()));
            h.frame(0.);
            crate::support::key(&mut h, Return);
            assert_eq!(h.app.ctx.game.book, before);
            let start = h.app.visual_scene().shapes;
            h.connect_pad();
            for _ in 0..i {
                pad(&mut h, Pad::DPadRight);
            }
            if i != 0 {
                assert_ne!(h.app.visual_scene().shapes, start)
            }
            h.app.ctx.settings.game.quiet_pip = true;
            #[cfg(feature = "kokoro")]
            {
                h.app.ctx.settings.game.voice.mode = hearken::voice::VoiceMode::Off;
            }
            let choice = h.app.ctx.game.book.clone();
            for key in [F1, V, S, R, F2, J, Escape, Escape, Escape] {
                crate::support::key(&mut h, key)
            }
            assert_eq!(choice, h.app.ctx.game.book);
            assert_eq!(h.phase(), Some("home"));
            reload(&mut h);
            h.app.ctx.settings.game.quiet_pip = true;
            h.connect_pad();
            h.clear();
            pad(&mut h, Pad::A);
            assert_eq!(h.phase(), Some("ending"));
            assert!(
                h.played().iter().any(|key| key == score),
                "{:?}",
                h.played()
            );
            let b = &h.app.ctx.game.book;
            let song = b.album.christmas.unwrap();
            assert_eq!(b.album.tours, 1);
            assert_eq!(song.ending, ending);
            assert_eq!(b.run.ending, Some(ending));
            assert_eq!(b.run.delivered, before.run.delivered);
            assert_eq!(b.album.echoes, before.album.echoes);
            let words = h.spoken().join(" ");
            assert!(words.contains("12 deliveries") && words.contains("Merry Christmas"));
            match i {
                0 => {
                    assert!(matches!(song.opening, Opening::Gate(_)));
                    assert!(words.contains("You ring"));
                }
                1 => {
                    assert!(matches!(song.opening, Opening::Radio(_)));
                    assert!(words.contains(phrase), "{words}");
                }
                _ => {
                    assert_eq!(
                        song.opening,
                        Opening::Parcel(*before.run.echoes.last().unwrap())
                    );
                    assert!(words.contains("empty beat"));
                }
            }
            let answer = h.app.top_lines()[1].clone();
            reload(&mut h);
            assert_eq!(answer, h.app.top_lines()[1]);
            let final_book = h.app.ctx.game.book.clone();
            h.clear();
            h.press(V);
            assert!(h.played().iter().any(|k| k == score));
            let handle = h.sounds.channel_of(score).unwrap();
            h.press(R);
            assert_eq!(final_book, h.app.ctx.game.book);
            crate::support::key(&mut h, Return);
            assert!(!h.sounds.is_playing(handle));
            let settled = h.app.ctx.game.book.clone();
            for k in [Up, Up, Return, Up, Up, Up, Return] {
                crate::support::key(&mut h, k)
            }
            assert_eq!(h.app.top_name(), "christmas_ride_workshop");
            assert!(h.app.top_lines().join(" ").contains(phrase) || i != 1);
            h.clear();
            h.press(V);
            assert!(h.played().iter().any(|key| key == score));
            assert!(h.spoken().is_empty());
            h.press(Escape);
            assert_eq!(settled, h.app.ctx.game.book);
            crate::support::key(&mut h, Return);
            assert_eq!(h.app.ctx.game.book.album.christmas, Some(song));
        }
    }
}

#[test]
fn each_souvenir_can_close_the_show_muted_and_remapped() {
    use Tone::*;
    let mut h = before_gate(false, false, false);
    for (tone, clue) in [
        (Knock, "twins"),
        (Whistle, "boat"),
        (Horse, "apple"),
        (Bird, "blackbird"),
        (Hearth, "recipe"),
        (Harbour, "letters"),
        (Fiddle, "dance"),
        (Rails, "lunch tins"),
    ] {
        let mut b = h.app.ctx.game.book.clone();
        let sound = Echo::Sound(tone);
        b.run.echoes.push(sound);
        b.album.keep(sound);
        let mut p = Game::new(World::default(), Install(serde_json::to_vec(&b).unwrap()));
        p.frame(0.);
        crate::support::key(&mut p, Return);
        p.app.ctx.audio.set_bus_volume(Bus::MASTER, 0.);
        p.app.ctx.settings.audio.set_volume(Bus::MASTER, 0);
        p.app.ctx.settings.display.reduced_motion = true;
        p.app
            .ctx
            .bindings
            .set_chord(Control::Read, Chord::plain(Key::P));
        p.app
            .ctx
            .bindings
            .set_chord(Control::Choose, Chord::plain(Key::C));
        assert!(p.app.top_lines().join(" ").contains("P previews. C starts"));
        p.press(Left);
        p.press(Key::P);
        assert!(p.spoken().join(" ").contains(tone.name()));
        crate::support::key(&mut p, Key::C);
        assert_eq!(p.phase(), Some("ending"));
        assert!(p.app.top_lines().join(" ").contains(clue));
        p.press(R);
        assert!(p.app.visual_scene().caption.contains(clue));
        reload(&mut p);
        assert_eq!(
            p.app.ctx.game.book.album.christmas.unwrap().opening,
            Opening::Parcel(sound)
        );
    }
    // The visits above used separate temporary saves.
    h.press(R);
    assert_eq!(h.phase(), Some("home"));
}

#[test]
fn first_flight_can_be_skipped_on_a_later_trip() {
    let mut h = Game::new(World::default(), Title::default());
    tour(&mut h, &CITIES, false);
    h.app.ctx.game.book.start(true);
    h.app.ctx.reset_to(Title::default());
    h.frame(0.);
    for k in [
        Return, Return, Return, Return, Return, Return, Right, Return, Left, Return,
    ] {
        crate::support::key(&mut h, k);
    }
    assert_eq!(h.phase(), Some("reunion"));
    assert!(h.app.top_lines().join(" ").contains("skips the reunion"));
    crate::support::key(&mut h, Return);
    h.press(Space);
    assert_eq!(h.phase(), Some("lift"));
    crate::support::key(&mut h, Return);
    assert_eq!(h.phase(), Some("flight"));
    reload(&mut h);
    assert_eq!(h.app.ctx.game.book.album.tours, 1);
}

#[test]
fn tactile_workshop_directions_and_the_last_tape_preserve_the_journey() {
    use santas_world_tour::progress::Lamp;
    use hearken::speech::{
        fakes::{FakeRegistry, FakeVoice},
        Speech, VoiceFeatures,
    };
    let mut h = before_gate(true, true, true);
    let nvda = FakeVoice::new("NVDA", 103, VoiceFeatures::BRAILLING);
    let events = FakeVoice::new("SAPI", 97, VoiceFeatures::ADJUSTABLE);
    h.app.ctx.speech = Box::new(Speech::with_registry(
        Box::new(FakeRegistry::new(vec![nvda.clone(), events.clone()])),
        None,
    ));
    h.app.ctx.settings.speech.braille_only = true;
    h.app.ctx.apply_speech_settings();
    h.app.ctx.settings.display.enabled = false;
    for key in [R, Left, V, Return, J, Space] {
        crate::support::key(&mut h, key)
    }
    let original = h.app.ctx.game.book.clone();
    assert_eq!(h.app.top_name(), "christmas_ride_workshop");
    assert!(!h.app.top_lines().join(" ").contains("Reykjavík"));
    crate::support::key(&mut h, Return);
    assert!(h.app.top_lines().join(" ").contains("Reykjavík"));
    for key in [
        Down, Return, J, Escape, Down, Return, Escape, Down, Return, V, Right, Return, Up, Up,
    ] {
        crate::support::key(&mut h, key)
    }
    assert_eq!(h.app.ctx.game.book, original);
    let tape = *original.run.echoes.last().unwrap();
    assert!(matches!(tape, Echo::Song(_)));
    for key in [Up, Up, Up, Left, V, Return, Escape, Escape] {
        crate::support::key(&mut h, key)
    }
    assert_eq!(h.phase(), Some("ending"));
    let mut fitted = original;
    fitted.album.lamp = Lamp::Tape;
    assert_eq!(h.app.ctx.game.book, fitted);
    assert_eq!(fitted.album.signal(), Some(tape));
    let text = nvda.brailled().join(" ");
    for phrase in [
        "Santa's workshop",
        "Lead 1 of 5",
        "Reykjavík",
        "Letter box",
        "Return visits",
        "Keepsakes",
        "Last Christmas",
        "empty beat",
        "Landing lamp",
        "Kai's tape",
        "Selected",
    ] {
        assert!(text.contains(phrase), "missing {phrase}");
    }
    assert!(nvda.spoken().is_empty() && events.spoken().is_empty());
    reload(&mut h);
    crate::support::key(&mut h, Return);
    crate::support::key(&mut h, Return);
    assert_eq!(h.app.ctx.game.book.album.signal(), Some(tape));
}

#[test]
fn damaged_or_unearned_workshop_choices_protect_the_whole_file() {
    use santas_world_tour::progress::Lamp;
    use hearken::Game as _;
    let mut h = before_gate(false, false, false);
    crate::support::key(&mut h, Return);
    let original = h.app.ctx.game.book;
    for i in 0..4 {
        let mut book = original.clone();
        let song = book.album.christmas.as_mut().unwrap();
        match i {
            0 => book.album.lamp = Lamp::Tape,
            1 => song.ending = Ending::Keeper,
            2 => song.opening = Opening::Parcel(Echo::Sound(Tone::Water)),
            _ => book.album.lamp = Lamp::Note(Tone::Fiddle),
        }
        let bytes = serde_json::to_vec(&book).unwrap();
        let mut h = Game::new(World::default(), Install(bytes.clone()));
        h.frame(0.);
        assert!(h.spoken().join(" ").contains("file is untouched"));
        for key in [Up, Up, Return, Up, Up, Right, Return, Escape, Return, Return] {
            crate::support::key(&mut h, key)
        }
        Ride::on_exit(&mut h.app.ctx);
        assert!(bytes == h.app.ctx.vault.read("ride.json").trusted().unwrap());
    }
}

#[test]
fn translated_gate_and_shelves_remain_visible_at_high_contrast() {
    use hearken::visuals::Renderer;
    let mut h = before_gate(true, false, true);
    let dir = h.app.ctx.paths.data_dir.join("lang");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("es.po"),
        r#"msgid ""
msgstr ""
"Language: es\n"
"X-Language-Name: Spanish\n"
"X-Language-Autonym: Español\n"

msgid "Santa, how shall we start the last song?"
msgstr "Papá Noel, ¿cómo empieza la última canción?"

msgid "{section}. Shelf {index} of {total}."
msgstr "{section}. Estante {index} de {total}."

msgid "The garden radio"
msgstr "La radio del jardín"
"#,
    )
    .unwrap();
    h.app.ctx.set_language("es");
    h.frame(0.);
    let mut renderer = Renderer::default();
    h.app.ctx.settings.display.reduced_motion = true;
    for (key, phrase) in [
        (R, "última canción"),
        (Right, ""),
        (Return, "La radio del jardín"),
        (J, ""),
        (Space, "Estante 1 de 6"),
        (Up, "Estante 6 de 6"),
        (Up, "Estante 5 de 6"),
        (Up, "La radio del jardín"),
        (Return, ""),
        (Up, "Estante 3 de 6"),
        (Up, "Estante 2 de 6"),
    ] {
        h.clear();
        crate::support::key(&mut h, key);
        let before = h.app.ctx.game.book.clone();
        let mut scene = h.app.visual_scene();
        assert!(scene.lines.join(" ").contains(phrase), "missing {phrase}");
        if key != Return {
            assert!(
                h.spoken().join(" ").contains(phrase),
                "did not announce {phrase}"
            );
        }
        scene.text_percent = 200;
        scene.high_contrast = true;
        for size in [(640, 480), (1920, 1080), (800, 1080)] {
            renderer.build(&scene, size, true);
            assert!(renderer
                .painter
                .batches
                .iter()
                .flat_map(|b| &b.vertices)
                .all(|v| v.position.x.is_finite() && v.position.y.is_finite()))
        }
        assert_eq!(h.app.ctx.game.book, before);
    }
}
