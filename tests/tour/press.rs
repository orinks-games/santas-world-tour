//! No detours or recorder required. Follow every lead through the player's
//! actual controls, including a chapter which becomes a tour.
use super::*;
use santas_world_tour::{
    desk::{Byline, Desk, Lead, Update},
    Control,
};
use hearken::{Bus, Chord, ControllerButton as Pad, InputEvent, Key};

fn keys(h: &mut Game, seq: &[Key]) {
    for k in seq {
        crate::support::key(h, *k);
    }
}
fn pad(h: &mut Game, b: Pad) {
    crate::support::button(h, b);
    h.send(InputEvent::button_up(b));
}
fn text(h: &Game) -> String {
    h.app.top_lines().join(" ")
}

fn start(chapter: bool) -> Game {
    let world = if chapter {
        crate::support::legacy_chapter(World::default())
    } else {
        World::default()
    };
    let mut h = Game::new(world, Title::default());
    keys(&mut h, &[Return, Return, Return]);
    assert_eq!(h.phase(), Some("press"));
    assert!(text(&h).contains("Because it's got brakes. Next question."));
    assert!(text(&h).contains("Alaska") && text(&h).contains("reindeer"));
    h
}

fn play(lead: Lead, second: bool, chapter: bool) -> Vec<String> {
    use Page::*;
    let mut h = if lead == Lead::Cart {
        let mut h = Game::new(World::default(), Title::default());
        tour(&mut h, &CITIES, false);
        keys(&mut h, &[Return, Return, Return]);
        h
    } else {
        start(chapter)
    };
    let b = Byline {
        lead,
        second,
        short: chapter,
        update: None,
    };
    let mut scenes = vec![];
    let mut visited = vec![];
    let mut continued = false;
    for _ in 0..190 {
        let r = h.app.ctx.game.book.run.clone();
        match r.page {
            Press => {
                assert_eq!(h.phase(), Some("press"));
                let d = r.desk.unwrap();
                let transcript = text(&h);
                assert_eq!(
                    transcript.contains("On air."),
                    matches!(d, Desk::Report(_) | Desk::Update(_) | Desk::LastWord(_))
                );
                assert!(!transcript.contains("Grandma. Grandma's Parcel Desk"));
                assert!(h.app.visual_scene().shapes.len() > 150);
                visited.push(d);
                scenes.push(transcript.clone());
                if let Desk::Credit(src) = d {
                    assert_eq!(src, lead);
                    if second {
                        h.press(Right)
                    }
                }
                let before = h.app.ctx.game.book.clone();
                h.frame(600.);
                keys(&mut h, &[F2, F1, S, R, V, J]);
                assert!(text(&h).contains("Grandma's Parcel Desk"));
                if let Desk::Report(_) = d {
                    assert!(text(&h).contains("87.7 FM"));
                    h.press(Left);
                    assert!(text(&h).contains(lead.options()[usize::from(second)]));
                    h.press(Right);
                }
                keys(&mut h, &[V, F2, Escape]);
                assert_eq!(h.app.ctx.game.book, before);
                reload(&mut h);
                assert_eq!(h.app.ctx.game.book, before);
                crate::support::key(&mut h, Return);
                assert_eq!(h.app.ctx.game.book.run.utc, r.utc);
            }
            End if r.chapter => {
                assert!(!continued);
                assert_eq!(visited, [Desk::Brakes, Desk::Credit(lead), Desk::Report(b)]);
                assert!(scenes[2].contains("Best press"));
                let old = h.app.ctx.game.book.chapters;
                h.press(Space);
                continued = true;
                reload(&mut h);
                assert_eq!(h.app.ctx.game.book.chapters, old);
                assert_eq!(h.app.ctx.game.book.run.desk, Some(Desk::Report(b)));
            }
            End => {
                assert_eq!(continued, chapter);
                let update = if lead == Lead::Cart { Update::ModelFerry } else { Update::Ferry };
                let updated = Byline { update: Some(update), ..b };
                assert_eq!(
                    visited,
                    [
                        Desk::Brakes,
                        Desk::Credit(lead),
                        Desk::Report(b),
                        Desk::Update(updated),
                        Desk::Envelope(updated),
                        Desk::LastWord(updated)
                    ]
                );
                assert!(r.echoes.is_empty());
                let expected_update = if lead == Lead::Cart {
                    "a little ferry in a biscuit tin"
                } else {
                    "biscuits made it across Istanbul"
                };
                assert!(scenes[3].contains(expected_update));
                assert!(scenes[5].contains("dropped the claim"));
                assert!(scenes[5].contains("Microphone off. Private line."));
                assert!(scenes[4].contains("London"));
                assert_eq!(
                    r.delivered.iter().filter(|&&c| c == City::Sydney).count(),
                    1
                );
                return scenes;
            }
            Gift => choose(&mut h, 1),
            Place => choose(&mut h, 2),
            DeliveryFinish => {
                let option = usize::from(matches!(r.at, City::Istanbul | City::Nairobi));
                choose(&mut h, option);
            }
            Reunion | Lift => h.frame(8.),
            Delivery => solve(&mut h, false),
            Approach if r.target == City::Sydney => {
                match lead {
                    Lead::Deck => keys(
                        &mut h,
                        &[Return, Return, Right, Up, Return, Left, Return, Return],
                    ),
                    Lead::Quay => keys(
                        &mut h,
                        &[
                            Return, Left, Return, Left, Return, Left, Return, Left, Return, Return,
                        ],
                    ),
                    _ => {}
                }
                h.press(Space);
            }
            Runway | Approach => h.press(Space),
            Flight if second => {
                // Skip immediately before each automatic travel event.
                let remaining = r.duration().unwrap() * r.next_fraction() - r.elapsed;
                if remaining > 0.04 {
                    h.frame((remaining - 0.03) / r.rate());
                }
                assert_eq!(h.phase(), Some("flight"));
                crate::support::key(&mut h, Return)
            }
            _ => crate::support::key(&mut h, Return),
        }
    }
    panic!("stalled: {}", text(&h))
}

#[test]
fn every_headline_changes_the_broadcast_the_private_letter_and_the_signoff() {
    use Lead::*;
    let mut reports = std::collections::HashSet::new();
    for (lead, expected) in [
        (Gate, ["Maia of Auckland", "A family in Auckland"]),
        (Cart, ["post office on wheels", "Three Auckland streets"]),
        (Deck, ["June flew out", "deck crew cleared"]),
        (Quay, ["singers on Circular Quay", "ferry crew heard"]),
    ] {
        let a = play(lead, false, false);
        let b = play(lead, true, false);
        assert_eq!(a[3], b[3], "the brief news respects either Sydney credit choice");
        for i in [2, 4, 5] {
            assert_ne!(a[i], b[i]);
        }
        for (n, scenes) in [a, b].into_iter().enumerate() {
            assert!(scenes[2].contains(expected[n]), "{}", scenes[2]);
            assert!(reports.insert(scenes[2].clone()));
        }
    }
}

#[test]
fn chapter_signs_off_then_carries_the_credit_once_with_no_second_broadcast() {
    for lead in [Lead::Gate, Lead::Deck, Lead::Quay] {
        for second in [true, false] {
            play(lead, second, true);
        }
    }
}

#[test]
fn quiet_muted_remapping_braille_and_reader_failure_keep_the_story_and_choice() {
    use hearken::speech::{
        fakes::{FakeRegistry, FakeVoice},
        Speech, VoiceFeatures,
    };
    let mut h = start(true);
    let reader = FakeVoice::new("NVDA", 103, VoiceFeatures::BRAILLING);
    let event = FakeVoice::new("SAPI", 97, VoiceFeatures::ADJUSTABLE);
    let ctx = &mut h.app.ctx;
    ctx.speech = Box::new(Speech::with_registry(
        Box::new(FakeRegistry::new(vec![reader.clone(), event.clone()])),
        None,
    ));
    ctx.settings.speech.braille_only = true;
    ctx.apply_speech_settings();
    ctx.settings.game.quiet_pip = true;
    ctx.settings.audio.set_volume(Bus::MASTER, 0);
    ctx.settings.display.reduced_motion = true;
    ctx.settings.display.text_percent = 200;
    ctx.bindings.set_chord(Control::Choose, Chord::plain(G));
    ctx.bindings.set_chord(Control::Read, Chord::plain(P));
    keys(&mut h, &[R, P, G, G, G, Right, G, Left, G]);
    h.frame(8.);
    h.press(Space);
    h.frame(8.);
    keys(&mut h, &[G, Space, G, G]);
    assert!(text(&h).contains("G confirms") && text(&h).contains("P replays"));
    h.connect_pad();
    pad(&mut h, Pad::DPadRight);
    pad(&mut h, Pad::A);
    assert_eq!(h.phase(), Some("press"));
    let still = h.app.visual_scene().shapes;
    h.frame(30.);
    assert_eq!(h.app.visual_scene().shapes, still);
    keys(&mut h, &[P, J, P, F2, Escape]);
    let cells = reader.brailled().join(" ");
    for word in [
        "Next question.",
        "Alaska",
        "What goes to air",
        "No names",
        "On air.",
        "87.7 FM",
        "Microphone off",
        "Best press",
    ] {
        assert!(cells.contains(word), "{word}");
    }
    assert!(reader.spoken().is_empty() && event.spoken().is_empty());
    reader.set_fail_braille(true);
    h.press(R);
    assert!(reader
        .spoken()
        .iter()
        .any(|(words, _)| words.contains("getting home")));
}

#[test]
fn previous_trip_and_invalid_bulletin_are_never_silently_rewritten() {
    let mut h = start(true);
    keys(
        &mut h,
        &[Return, Return, Return, Right, Return, Left, Return],
    );
    h.frame(7.);
    h.press(Space);
    h.frame(8.);
    crate::support::key(&mut h, Return);
    assert_eq!(h.phase(), Some("approach"));
    let mut old = h.app.ctx.game.book.clone();
    old.run.desk = None;
    let bytes = serde_json::to_vec(&old).unwrap();
    let mut old_player = Game::new(World::default(), Install(bytes.clone()));
    old_player.frame(0.);
    crate::support::key(&mut old_player, Return);
    assert_eq!(
        old_player
            .app
            .ctx
            .vault
            .read("ride.json")
            .trusted()
            .unwrap(),
        bytes
    );
    keys(&mut old_player, &[Space, Return, Return]);
    assert_eq!(old_player.phase(), Some("ending"));
    keys(&mut h, &[Space, Return, Return, Return]);
    let mut invalid = h.app.ctx.game.book.clone();
    invalid.run.desk = Some(Desk::Report(Byline {
        lead: Lead::Deck,
        short: true,
        second: false,
        update: None,
    }));
    let original = serde_json::to_vec(&invalid).unwrap();
    let mut damaged = Game::new(World::default(), Install(original.clone()));
    damaged.frame(0.);
    assert!(damaged.app.ctx.game.save_failed);
    assert_eq!(
        damaged.app.ctx.vault.read("ride.json").trusted().unwrap(),
        original
    );
}
