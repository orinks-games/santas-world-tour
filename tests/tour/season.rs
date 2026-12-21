//! End-to-end sequel, legacy and assistive-input journeys.
use super::*;
use santas_world_tour::{
    season::{Bench, Job, Stamp},
    Control,
};
use hearken::{Bus, Chord, ControllerButton as Pad, InputEvent, Key, PadChord};
use City::*;

fn fixture(name: &str) -> Book {
    let mut data: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/6f7504f.json")).unwrap();
    serde_json::from_value(data[name].take()).unwrap()
}

fn boot(book: &Book) -> Game {
    let mut h = Game::new(World::default(), Install(serde_json::to_vec(book).unwrap()));
    h.frame(0.);
    crate::support::key(&mut h, Return);
    h
}

fn keys(h: &mut Game, keys: &[Key]) {
    for &key in keys {
        crate::support::key(h, key)
    }
}

fn letter() -> Game {
    let old = fixture("completed");
    let mut h = boot(&old);
    assert_eq!(h.app.ctx.game.book.run.round.eligible, old.run.delivered);
    keys(&mut h, &[Return, Return, Return, Return, Return]);
    assert!(h.app.ctx.game.book.run.at_letters());
    h
}

#[test]
fn legacy_bytes_preserve_the_trip_without_switching_the_story() {
    let data: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/6f7504f.json")).unwrap();
    for name in [
        "letter", "place", "pavlova", "switch", "windows", "hilo", "home",
    ] {
        let before = fixture(name);
        let mut h = Game::new(
            World::default(),
            Install(serde_json::to_vec(&data[name]).unwrap()),
        );
        h.frame(0.);
        assert!(h.app.top_lines().join(" ").contains("Continue"));
        crate::support::key(&mut h, Return);
        assert_eq!(h.app.ctx.game.book, before, "{name}");
        assert!(!h.app.ctx.game.save_failed);
        reload(&mut h);
        match name {
            "letter" => {
                keys(&mut h, &[Right, Return]);
                assert_eq!(h.phase(), Some("gift"));
            }
            "place" => {
                keys(&mut h, &[Left, Return]);
                assert_eq!(h.phase(), Some("reunion"));
            }
            "pavlova" => {
                choose(&mut h, 2);
                choose(&mut h, 0);
                assert_eq!(h.phase(), Some("thanks"));
            }
            "switch" => {
                choose(&mut h, 2);
                choose(&mut h, 3);
                assert_eq!(h.phase(), Some("thanks"));
            }
            "home" => {
                crate::support::key(&mut h, Return);
                assert_eq!(h.phase(), Some("ending"));
            }
            _ => {
                h.press(Space);
                assert_eq!(h.phase(), Some("flight"));
            }
        }
        reload(&mut h);
        assert!(h.app.ctx.game.book.run.round.eligible.is_empty());
    }
}

#[test]
fn original_letter_choice_survives_continue_and_tutorial_never_changes() {
    let mut h = letter();
    assert!(
        h.app.top_lines().join(" ").contains("wooden mail cart")
            || h.app.top_lines().join(" ").contains("The axle")
    );
    h.press(Left);
    reload(&mut h);
    assert!(h.app.top_lines().join(" ").contains("back garden"));
    keys(&mut h, &[J, Escape, Right, Left, Return]);
    assert_eq!(h.phase(), Some("gift"));
    reload(&mut h);
    keys(&mut h, &[Right, Return, Left, Return, Return]);
    h.frame(7.);
    assert_eq!(h.phase(), Some("route"));
    let mut book = h.app.ctx.game.book.clone();
    book.start(true);
    assert!(book.run.chapter && book.run.round.eligible.is_empty());
    let mut h = boot(&book);
    keys(&mut h, &[Return, Return, Return, Return, Return]);
    assert_eq!(h.phase(), Some("gift"));
}

#[test]
fn arrivals_do_not_count_and_restarted_trips_retain_finished_deliveries() {
    let mut b = Book::default();
    b.start(true);
    b.run.delivered.push(Auckland);
    b.run.visited.push(Sydney);
    b.cards = vec![Auckland, Sydney];
    b.run.at = Sydney;
    b.run.change(Page::Postcard);
    b.complete();
    b.album.archive = None; // a legacy chapter
    b.start(false);
    assert_eq!(b.run.round.eligible, [Auckland]);
    let mut h = boot(&b);
    keys(
        &mut h,
        &[
            Return, Return, Return, Return, Return, Return, Right, Return, Return, Return, Return,
            Space,
        ],
    );
    h.frame(8.);
    keys(&mut h, &[Return, Return, Return, Return, Space, Return]);
    assert_eq!(h.phase(), Some("postcard"));
    let mut restart = h.app.ctx.game.book.clone();
    restart.start(false);
    assert!(!restart.run.round.offered(Sydney));
    assert_eq!(restart.run.round.last(Auckland), Some(Stamp::Pony));
    keys(&mut h, &[Return, Return, Return, Right]);
    assert!(h.app.top_lines().join(" ").contains("meringue"));
    crate::support::key(&mut h, Return);
    solve(&mut h, true);
    h.app.ctx.game.book.start(false);
    assert!(h.app.ctx.game.book.run.round.offered(Sydney));
}

#[test]
fn muted_controls_hints_and_journal_turns_remain_available() {
    let mut h = letter();
    crate::support::key(&mut h, Return);
    h.app.ctx.audio.set_bus_volume(Bus::MASTER, 0.);
    h.app.ctx.settings.audio.set_volume(Bus::MASTER, 0);
    h.app.ctx.settings.display.reduced_motion = true;
    h.app.ctx.settings.game.quiet_pip = true;
    #[cfg(feature = "kokoro")]
    {
        h.app.ctx.settings.game.voice.mode = hearken::voice::VoiceMode::Off;
    }
    h.app.ctx.bindings.set_chord(Control::Next, Chord::plain(N));
    h.app.ctx.bindings.set_chord(Control::Read, Chord::plain(P));
    crate::support::key(&mut h, Return);
    assert!(h.app.top_lines().join(" ").contains("one straight line"));
    crate::support::key(&mut h, Return);
    assert!(h
        .app
        .top_lines()
        .join(" ")
        .contains("Try D-shaped hole next"));
    h.clear();
    h.press(P);
    assert!(h.spoken().join(" ").contains("smaller stamp"));
    h.clear();
    h.press(F1);
    let help = h.spoken().join(" ");
    assert_eq!(help.matches("journal").count(), 0);
    assert!(
        help.contains("P asks Pip") && help.contains("N choose"),
        "{help}"
    );
    h.clear();
    h.press(N);
    let brief = h.spoken().join(" ");
    assert_eq!(brief, "D-shaped hole. 2 of 3.");
    crate::support::key(&mut h, Return);
    let after = h.app.visual_scene().shapes;
    h.frame(90.);
    assert_eq!(after, h.app.visual_scene().shapes);
    h.connect_pad();
    h.app
        .ctx
        .bindings
        .set_pad_chord(Control::Choose, PadChord::plain(Pad::LeftTrigger));
    for button in [Pad::DPadRight, Pad::A, Pad::LeftTrigger] {
        crate::support::button(&mut h, button);
        h.send(InputEvent::button_up(button));
        if button == Pad::A {
            assert_eq!(h.phase(), Some("delivery"))
        }
    }
    let b = h.app.ctx.game.book.clone();
    assert_eq!(b.run.round.stamp(Auckland), Some(Stamp::Fantail));
    h.press(J);
    let lines = h.app.top_lines().join(" ");
    assert!(
        lines.contains("Picture 2 of 2") && lines.contains("P turns this card"),
        "{lines}"
    );
    h.press(P);
    assert!(h.app.top_lines().join(" ").contains("pōhutukawa"));
    keys(&mut h, &[P, R]);
    assert!(h
        .app
        .top_lines()
        .join(" ")
        .contains("letters from three streets"));
    keys(&mut h, &[N, Left]);
    assert!(h.app.top_lines().join(" ").contains("Picture 1 of 2"));
    h.press(Escape);
    reload(&mut h);
    assert_eq!(b, h.app.ctx.game.book);
}

#[test]
fn mixed_city_or_malformed_jobs_protect_the_original_bytes() {
    let mut h = letter();
    crate::support::key(&mut h, Return);
    let mut book = h.app.ctx.game.book.clone();
    for bad in [
        None,
        Some(Job::new(Sydney)),
        Some(Job {
            bench: Bench::Cart { fitted: false },
            misses: 3,
        }),
    ] {
        book.run.round.job = bad;
        let mut app = boot(&book);
        assert!(app.app.ctx.game.save_failed);
        assert_eq!(
            app.app.ctx.vault.read("ride.json").trusted().unwrap(),
            serde_json::to_vec(&book).unwrap()
        );
    }
}

#[test]
fn all_cities_return_and_never_multiply_identical_rewards() {
    let mut h = Game::new(World::default(), Title::default());
    tour(&mut h, &CITIES, false);
    let mut route = CITIES.to_vec();
    route.insert(8, Reykjavik);
    tour(&mut h, &route, false);
    assert_eq!(h.app.ctx.game.book.run.round.signed.len(), 12);
    assert!(h.app.ctx.game.book.run.round.stamp(Reykjavik).is_none());
    itinerary(&mut h, &route, true, 1, 0, true);
    let b = &h.app.ctx.game.book;
    assert_eq!(b.run.round.signed.len(), 13);
    assert!(b.run.last_page().contains("Grandpa takes notes"));
    assert_eq!(b.run.round.stamp(Auckland), Some(Stamp::Fantail));
    assert_eq!(b.run.round.stamp(Honolulu), Some(Stamp::Breakfast));
    assert_eq!(b.run.round.stamp(Reykjavik), Some(Stamp::Attic));
    tour(&mut h, &route, false);
    let b = &h.app.ctx.game.book;
    assert!(b
        .run
        .letter(&h.app.ctx, Auckland)
        .contains("cuts the toast"));
    assert_eq!(b.run.round.stamp(Reykjavik), Some(Stamp::Kitchen));
    let archive = b.album.archive.clone().unwrap();
    assert_eq!(archive.stamps.len(), 22);
    let badges = b.album.badges.clone();
    for _ in 0..2 {
        tour(&mut h, &route, false);
    }
    let b = &h.app.ctx.game.book;
    assert_eq!(b.album.archive.as_ref().unwrap(), &archive);
    assert_eq!(b.album.badges, badges);
    assert_eq!(b.cards.len(), 13);
    assert_eq!(b.album.tours, 6);
}

#[test]
fn the_post_has_a_route_when_vienna_is_skipped() {
    let mut h = Game::new(World::default(), Title::default());
    let short = [
        Auckland, Sydney, Manila, Istanbul, London, NewYork, Vancouver, Honolulu,
    ];
    for _ in 0..2 {
        tour(&mut h, &short, false);
    }
    let r = &h.app.ctx.game.book.run;
    assert!(r.letter(&h.app.ctx, London).contains("sent his stamp"));
    assert!(r.letter(&h.app.ctx, Vancouver).contains("Bea fitted"));
    assert!(r.home_post().contains("apron"));
}
#[test]
fn translated_feedback_and_card_controls_reach_both_channels() {
    let mut h = letter();
    let dir = h.app.ctx.paths.data_dir.join("lang");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("es.po"),
        r#"msgid ""
msgstr ""
"Language: es\n"
"X-Language-Name: Spanish\n"
"X-Language-Autonym: Español\n"

msgid "D-shaped hole"
msgstr "Orificio en forma de D"

msgid "Try {item} next."
msgstr "Prueba ahora con {item}."

msgid "Picture {index} of {total}. {v} turns this card."
msgstr "Pulsa {v} para girar la postal. Imagen {index} de {total}."
"#,
    )
    .unwrap();
    h.app.ctx.set_language("es");
    h.frame(0.);
    keys(&mut h, &[Return, Return, Return]);
    h.clear();
    h.press(R);
    for text in [h.spoken().join(" "), h.app.visual_scene().lines.join(" ")] {
        assert!(
            text.contains("Prueba ahora con Orificio en forma de D."),
            "{text}"
        );
    }
    keys(&mut h, &[Right, Return, Return]);
    h.clear();
    h.press(J);
    for text in [h.spoken().join(" "), h.app.visual_scene().lines.join(" ")] {
        assert!(
            text.contains("para girar la postal. Imagen 2 de 2."),
            "{text}"
        );
    }
}
#[test]
fn large_type_and_high_contrast_journal_can_turn_in_place() {
    use hearken::visuals::Renderer;
    let mut h = letter();
    let mut renderer = Renderer::default();
    h.app.ctx.settings.display.reduced_motion = true;
    let mut pictures = vec![];
    for &action in &[Return, Right, Return, Right, Return, J, V, V] {
        h.press(action);
        let before = h.app.ctx.game.book.clone();
        let mut scene = h.app.visual_scene();
        scene.text_percent = 200;
        scene.high_contrast = true;
        for size in [(640, 480), (1920, 1080), (800, 1080)] {
            renderer.build(&scene, size, true);
            for batch in &renderer.painter.batches {
                assert!(batch
                    .vertices
                    .iter()
                    .all(|v| v.position.x.is_finite() && v.position.y.is_finite()));
            }
        }
        assert_eq!(before, h.app.ctx.game.book);
        pictures.push(scene);
    }
    for pair in pictures[..5].windows(2) {
        assert_ne!(pair[0].shapes, pair[1].shapes);
    }
    assert_eq!(pictures[4].shapes, pictures[5].shapes);
    assert_ne!(pictures[5].lines[0], pictures[6].lines[0]);
    assert_ne!(pictures[5].shapes, pictures[6].shapes);
    assert_eq!(pictures[5].shapes, pictures[7].shapes);
}
#[test]
fn touring_music_and_actions_stop_when_the_player_changes_letters_or_leaves() {
    let mut h = letter();
    let music = h.sounds.channel_of("tune_cart").unwrap();
    let birds = h.sounds.channel_of("post_garden").unwrap();
    h.press(Right);
    assert!(!h.sounds.is_playing(music) && !h.sounds.is_playing(birds));
    h.clear();
    keys(&mut h, &[Left, Return, Right, Return, Right]);
    let tune = h.sounds.channel_of("tune_cart").unwrap();
    assert_eq!(h.played().iter().filter(|k| *k == "tune_cart").count(), 1);
    let tail = h.sounds.channel_of("lark").unwrap();
    assert!(h.sounds.is_playing(tail));
    h.press(Left);
    assert!(!h.sounds.is_playing(tail));
    h.clear();
    crate::support::key(&mut h, Return);
    assert!(h.sounds.is_playing(tune));
    assert_eq!(h.played().iter().filter(|k| *k == "trot").count(), 1);
    let b = h.app.ctx.game.book.clone();
    let mut after = boot(&b);
    assert!(!after.played().iter().any(|k| k == "trot"));
    after.press(V);
    assert_eq!(after.played().iter().filter(|k| *k == "trot").count(), 1);
    assert_eq!(b, after.app.ctx.game.book);
    crate::support::key(&mut h, Return);
    assert!(!h.sounds.is_playing(tune));
}

#[test]
fn audible_taps_follow_the_two_drums_and_are_safe_in_mono() {
    let mut b = letter().app.ctx.game.book.clone();
    b.run.at = Vienna;
    b.run.visited.push(Vienna);
    b.run.round.eligible.push(Vienna);
    b.album.archive.as_mut().unwrap().served.push(Vienna);
    let mut h = boot(&b);
    h.app.ctx.settings.game.centred_cues = true;
    for (actions, want) in [
        (&[Return][..], 4), // original bell on both drums
        (&[Return][..], 1),
        (&[Return][..], 2),
        (&[Right, Return][..], 1),
        (&[Right, Return][..], 3),
    ] {
        h.clear();
        keys(&mut h, actions);
        assert_eq!(h.played().iter().filter(|s| *s == "post_tap").count(), want);
        let tap = h.sounds.channel_of("post_tap").unwrap();
        assert_eq!(h.sounds.last_mix(tap).unwrap().pan, 0.);
        assert_eq!(h.phase(), Some("delivery"));
    }
    reload(&mut h);
    assert!(!h.played().iter().any(|k| k == "post_tap"));
    keys(&mut h, &[Left, Return, Right, Return]);
    assert_eq!(h.phase(), Some("thanks"));
    assert_eq!(
        h.app.ctx.game.book.run.round.stamp(Vienna),
        Some(Stamp::Roll(santas_world_tour::season::Guide::Bell))
    );
}
#[test]
fn every_alternate_keeps_both_pictures_and_one_delivery_after_continue() {
    use Stamp::*;
    type Case<'a> = (City, Stamp, &'a [usize], Stamp, &'a [usize]);
    let scenes: &[Case<'_>] = &[
        (Auckland, Pony, &[1, 0], Fantail, &[1]),
        (Wellington, Hum, &[0, 2], Strum, &[2, 0]),
        (Manila, Sail, &[0, 1], Fish, &[2]),
        (London, Forest, &[0, 0], Ballet, &[1]),
        (Montreal, Tin, &[0, 3, 4], Globe, &[1, 2, 4]),
        (Reykjavik, Kitchen, &[0, 1], Attic, &[1, 0]),
        (Honolulu, Breakfast, &[0, 0, 2, 0], Chorus, &[1]),
    ];
    for &(city, first, one, second, two) in scenes {
        let mut b = letter().app.ctx.game.book.clone();
        b.run.at = city;
        if city != Auckland {
            b.run.visited.push(city)
        }
        if !b.run.round.offered(city) {
            b.run.round.eligible.push(city);
            b.album.archive.as_mut().unwrap().served.push(city);
            b.collect(city);
        }
        let mut h = boot(&b);
        crate::support::key(&mut h, Return);
        for &i in one {
            choose(&mut h, i);
        }
        assert!(h.app.ctx.game.book.run.has_encore());
        let after = h.app.ctx.game.book.clone();
        assert_eq!(after.run.round.signed, [first]);
        h.app.ctx.bindings.set_chord(Control::Fly, Chord::plain(F));
        assert!(h
            .app
            .top_lines()
            .join(" ")
            .contains("F tries another version"));
        h.press(Space);
        assert_eq!(h.phase(), Some("thanks"));
        h.press(F);
        for &i in two {
            reload(&mut h);
            assert_eq!(h.phase(), Some("delivery"));
            assert_eq!(h.app.ctx.game.book.run.round.stamp(city), Some(first));
            choose(&mut h, i);
        }
        reload(&mut h);
        let book = &h.app.ctx.game.book;
        assert_eq!(book.run.round.signed, [second]);
        assert_eq!(book.run.delivered, [city]);
        assert_eq!(book.album.archive.as_ref().unwrap().stamps, [first, second]);
        assert_eq!(book.cards, after.cards);
        assert_eq!(book.album.badges, after.album.badges);
        assert_eq!(book.album.tours, after.album.tours);
        assert_eq!(book.run.time(), after.run.time());
        if city == Auckland {
            assert!(book
                .run
                .letter(&h.app.ctx, Vancouver)
                .contains("One tap, then two"));
        }
        if city == Honolulu {
            assert!(book.run.home_post().contains("neighbours sing"));
        }
        h.press(J);
        assert!(h.app.top_lines().join(" ").contains(second.card()));
        h.press(V);
        assert!(h.app.top_lines().join(" ").contains(first.card()));
        keys(&mut h, &[Escape, Return]);
        assert!(!h.app.ctx.game.book.run.at_desk());
    }
}

fn tap(h: &mut Game, button: Pad) {
    crate::support::button(h, button);
    h.send(InputEvent::button_up(button));
}

fn select_on_pad(h: &mut Game, index: usize) {
    for _ in h.app.ctx.game.book.run.options() {
        if h.app.ctx.game.book.run.cursor == index {
            tap(h, Pad::A);
            return;
        }
        tap(h, Pad::DPadRight);
    }
    panic!("Unreachable choice {index} in {:?}", h.app.top_lines());
}

#[test]
fn controller_only_return_includes_the_journal_and_an_encore() {
    use Page::*;
    let mut h = Game::new(World::default(), Title::default());
    tour(&mut h, &CITIES, false);
    let mut route = CITIES.to_vec();
    route.insert(8, Reykjavik);
    tour(&mut h, &route, false);

    h.connect_pad();
    tap(&mut h, Pad::A);
    let mut seen = Vec::new();
    for _ in 0..220 {
        let run = &h.app.ctx.game.book.run;
        match run.page {
            End => break,
            Route => {
                let next = route[run.visited.len()];
                let index = run.routes().iter().position(|&c| c == next).unwrap();
                select_on_pad(&mut h, index);
            }
            Runway | Approach => tap(&mut h, Pad::X),
            Reunion | Lift => h.frame(10.),
            Delivery => {
                assert!(run.at_desk());
                let steps = return_steps(run);
                tap(&mut h, Pad::LeftShoulder);
                tap(&mut h, Pad::RightTrigger);
                for &i in steps {
                    select_on_pad(&mut h, i);
                }
                assert_eq!(h.phase(), Some("thanks"));
            }
            Thanks => {
                seen.push(run.at);
                if run.at == Honolulu {
                    tap(&mut h, Pad::X);
                    assert_eq!(h.phase(), Some("delivery"));
                    select_on_pad(&mut h, 1);
                    assert_eq!(h.phase(), Some("thanks"));
                }
                tap(&mut h, Pad::RightStick);
                let picture = h.app.top_lines();
                assert!(picture.join(" ").contains("Picture"));
                tap(&mut h, Pad::RightTrigger);
                assert_ne!(h.app.top_lines(), picture);
                tap(&mut h, Pad::A);
                assert_eq!(h.phase(), Some("thanks"));
                tap(&mut h, Pad::A);
            }
            _ => tap(&mut h, Pad::A),
        }
    }
    assert_eq!(h.phase(), Some("ending"));
    let book = &h.app.ctx.game.book;
    assert_eq!(seen, route);
    assert_eq!(book.run.delivered, route);
    assert_eq!(book.run.round.signed.len(), 13);
    assert_eq!(book.run.round.stamp(Honolulu), Some(Stamp::Chorus));
    assert_eq!(book.album.tours, 3);
}
