//! Walk every legal move in the authored stories, including *every* rig
//! setting. No knowledge of the correct solution is needed to run this test.
use santas_world_tour::{
    adventure::{Adventure, Card, Direction, Task},
    geography::WEATHER_CITIES,
    City,
};
use std::collections::HashSet;
use Direction::*;

fn checkpoint(a: &Adventure) {
    let saved = serde_json::to_vec(a).unwrap();
    let copy: Adventure = serde_json::from_slice(&saved).unwrap();
    assert_eq!(*a, copy);
    assert!(copy.valid(), "{copy:?}");
    assert_eq!(a.scene().title, copy.scene().title);
    assert_eq!(a.feedback(), copy.feedback());
}

// Enumerate physically reachable settings and positions without using a
// solution table. Reused below to drive the controls on an actual game.
fn positions(start: &Adventure) -> Vec<(Adventure, Vec<Direction>)> {
    let mut seen = HashSet::new();
    let key = |a: &Adventure| (a.index(), a.setting(0), a.setting(1), a.setting(2));
    seen.insert(key(start));
    let mut queue = vec![(start.clone(), vec![])];
    let mut i = 0;
    while i < queue.len() {
        let (state, dirs) = queue[i].clone();
        i += 1;
        for d in [Left, Right, Up, Down] {
            let mut a = state.clone();
            if a.steer(d) && seen.insert(key(&a)) {
                let mut path = dirs.clone();
                path.push(d);
                queue.push((a, path));
            }
        }
    }
    queue
}
type Path = Vec<Vec<Direction>>;
fn visit(a: Adventure, path: &mut Path, out: &mut Vec<(Card, Path)>, errors: &mut usize) {
    checkpoint(&a);
    let s = a.scene();
    assert!(!s.title.is_empty() && !s.story.is_empty());
    if let Some(card) = s.result() {
        assert_eq!(a.city(), card.city());
        assert!(!card.reply().is_empty());
        assert!(a.depth() >= 3);
        out.push((card, path.clone()));
        return;
    }
    assert!(!s.pip.is_empty());
    let moves = positions(&a);
    let expected = match &s.task {
        Task::Rig(d) => d.len() * d.iter().map(|v| v.settings.len()).product::<usize>(),
        _ => usize::from(s.count()),
    };
    assert_eq!(moves.len(), expected);
    let mut advanced = 0;
    for (mut p, keys) in moves {
        checkpoint(&p);
        let prev = p.clone();
        if p.act() {
            let mut undo = p.clone();
            assert!(undo.undo());
            assert_eq!(undo, prev);
            assert!(p.feedback().is_none());
            advanced += 1;
            if advanced == 1 || !matches!(s.task, Task::Rig(_)) {
                path.push(keys);
                visit(p, path, out, errors);
                path.pop();
            }
        } else {
            assert!(p.feedback().is_some_and(|t| !t.is_empty()));
            assert_eq!(p.depth(), prev.depth());
            let same = p.clone();
            assert!(!p.act());
            assert_eq!(p, same);
            *errors += 1;
            checkpoint(&p);
        }
    }
    assert!(advanced > 0, "dead end at {a:?}");
}
fn paths(city: City) -> Vec<(Card, Path)> {
    let mut out = vec![];
    let mut errors = 0;
    visit(Adventure::new(city), &mut vec![], &mut out, &mut errors);
    assert!(errors > 0, "nothing to solve in {city:?}");
    out
}
#[test]
fn all_tasks_have_a_way_forward_and_distinct_replies() {
    let mut all = vec![];
    for city in WEATHER_CITIES {
        let routes = paths(city);
        assert_eq!(
            routes.len(),
            if city == City::London { 3 } else { 2 },
            "{city:?}"
        );
        for (card, _) in routes {
            assert!(!all.iter().any(|c: &Card| c.city() == card.city()
                && (c.name() == card.name()
                    || c.reply() == card.reply()
                    || c.scene() == card.scene())));
            all.push(card);
        }
    }
    assert_eq!(all.len(), 35);
}

#[test]
fn reject_impossible_histories_before_reconstructing_the_scene() {
    use serde_json::{from_value, json, to_value};
    let a = Adventure::new(City::London);
    let mut value = to_value(a).unwrap();
    for wrong in [
        json!({"at":9,"settings":[0,0,0]}),
        json!({"at":0,"settings":[0,2,0]}),
    ] {
        value["trail"] = json!([wrong]);
        assert!(!from_value::<Adventure>(value.clone()).unwrap().valid());
    }
    // The first piece has a single working fitting. An invalid accepted
    // answer must not skip to the empty tower.
    value["trail"] = json!(vec![value["hands"].clone(); 3]);
    assert!(!from_value::<Adventure>(value.clone()).unwrap().valid());
    value["trail"] = json!([]);
    value["tried"] = json!(true);
    assert!(!from_value::<Adventure>(value).unwrap().valid());
}

use super::{choose, explore, reload, solve, Game, Install};
use santas_world_tour::{
    geography::CITIES, home::Opening, progress::Ending, Book, Control, Page, Title, World,
};
use hearken::{Bus, Chord, ControllerButton as Pad, InputEvent, Key};
use City::*;

fn play_keys(h: &mut Game, seq: &[Key]) {
    for &k in seq {
        crate::support::key(h, k)
    }
}
fn tap(h: &mut Game, p: Pad) {
    crate::support::button(h, p);
    h.send(InputEvent::button_up(p));
}
fn words(h: &Game) -> String {
    h.app.top_lines().join(" ")
}
fn data(h: &mut Game) -> Vec<u8> {
    h.app.ctx.vault.read("ride.json").trusted().unwrap()
}
fn fresh(data: Vec<u8>) -> Game {
    let mut h = Game::new(World::default(), Install(data));
    h.frame(0.);
    h
}
fn approach(city: City) -> Game {
    let mut b = Book::default();
    b.start(false);
    b.run.target = city;
    b.run.change(Page::Approach);
    let mut h = fresh(serde_json::to_vec(&b).unwrap());
    crate::support::key(&mut h, Key::Return);
    assert_eq!(h.phase(), Some("approach"));
    h
}
fn step(h: &mut Game, dirs: &[Direction]) {
    for d in dirs {
        h.press(match d {
            Left => Key::Left,
            Right => Key::Right,
            Up => Key::Up,
            Down => Key::Down,
        })
    }
    crate::support::key(h, Key::Return);
}
fn walk_in_game(h: &mut Game, city: City, choice: usize, restore: bool) -> Card {
    let (card, path) = &paths(city)[choice];
    let run = h.app.ctx.game.book.run.clone();
    let album = h.app.ctx.game.book.album.clone();
    assert_eq!(h.phase(), Some("adventure"));
    for dirs in path {
        let s = words(h);
        assert!(s.contains("Enter"), "{s}");
        assert!(h.app.visual_scene().shapes.len() > 40);
        if restore {
            h.frame(120.);
            reload(h);
            assert_eq!(s, words(h));
            assert_eq!(h.phase(), Some("adventure"));
            assert_eq!(h.app.ctx.game.book.run, run);
        }
        step(h, dirs);
    }
    assert_eq!(h.phase(), Some("receipt"), "{city:?}: {}", words(h));
    assert!(words(h).contains(card.scene()));
    if restore {
        reload(h);
        assert_eq!(h.phase(), Some("receipt"));
    }
    h.clear();
    h.press(Key::V);
    assert!(h.spoken().join(" ").contains(card.scene()));
    assert!(!h.played().is_empty());
    crate::support::key(h, Key::Return);
    let mut expected = run;
    expected.replies.retain(|c| c.city() != city);
    expected.replies.push(*card);
    assert_eq!(h.app.ctx.game.book.run, expected);
    assert_eq!(h.app.ctx.game.book.album, album);
    assert_eq!(h.app.ctx.game.book.errands.pending(city), None);
    *card
}

fn ride(full: bool, scenic: bool, second: bool, kit: usize) -> Book {
    use Page::*;
    let mut h = Game::new(World::default(), Title::default());
    crate::support::key(&mut h, Key::Return);
    for _ in 0..200 {
        let run = h.app.ctx.game.book.run.clone();
        match run.page {
            End => {
                reload(&mut h);
                let book = &h.app.ctx.game.book;
                assert_eq!(book.run.delivered, CITIES);
                assert_eq!(book.run.echoes.is_empty(), !scenic);
                if full {
                    assert_eq!(book.run.replies.len(), 12);
                    assert_eq!(book.errands.cards.len(), 13);
                    assert!(matches!(
                        book.album.christmas.unwrap().opening,
                        Opening::Harbour(_)
                    ));
                    assert!(book.errands.first_pending().is_none())
                } else {
                    assert!(book.errands.is_empty());
                }
                return book.clone();
            }
            Pack => choose(&mut h, kit),
            Gift => choose(&mut h, 1),
            Place => choose(&mut h, 2),
            DeliveryFinish => {
                let option = usize::from(matches!(run.at, City::Istanbul | City::Nairobi));
                choose(&mut h, option);
            }
            Reunion | Lift => h.frame(9.),
            Route => {
                let next = CITIES[run.visited.len()];
                let i = run.routes().iter().position(|&c| c == next).unwrap();
                choose(&mut h, i)
            }
            Radio => choose(&mut h, usize::from(second)),
            Delivery => solve(&mut h, false),
            Encounter => explore(&mut h, false, second),
            Runway | Approach => {
                if run.page == Runway && run.at == Vancouver {
                    let text = words(&h);
                    for s in ["Hilo", "Honolulu"] {
                        assert!(text.contains(s), "{text}")
                    }
                    assert!(!text.contains("Kai has brought") && !text.contains("Grandpa is back in Auckland"));
                }
                if run.page == Runway && scenic && run.offered().is_some() {
                    h.press(Key::Right)
                }
                if let Some(city) = run.offer() {
                    let text = words(&h);
                    assert!(text.contains("Space") && text.contains("Enter"), "{text}");
                    if full {
                        crate::support::key(&mut h, Key::Return);
                        let slot = if run.at == Honolulu {
                            1
                        } else if city == London {
                            kit + usize::from(second)
                        } else {
                            0
                        };
                        walk_in_game(&mut h, city, slot, !scenic);
                        reload(&mut h);
                        assert!(words(&h).contains("revisits"));
                    }
                }
                h.press(Key::Space)
            }
            Postcard => {
                if full {
                    assert!(words(&h).contains(run.reply(run.at).unwrap().reply()))
                }
                crate::support::key(&mut h, Key::Return)
            }
            Home => {
                assert_eq!(
                    run.options().len(),
                    2 + usize::from(scenic) + usize::from(full)
                );
                if full {
                    assert!(words(&h).contains(run.reply(Auckland).unwrap().reply()));
                    assert!(words(&h).contains("Wicket"));
                    h.press(Key::Left);
                    h.press(Key::V);
                    reload(&mut h);
                    crate::support::key(&mut h, Key::Return)
                } else {
                    crate::support::key(&mut h, Key::Return)
                }
            }
            _ => crate::support::key(&mut h, Key::Return),
        }
    }
    panic!("Did not get home")
}
#[test]
fn city_visits_keep_every_tour_decision_direct_or_scenic() {
    for (scenic, second, kit, ending) in [
        (false, false, 0, Ending::Choir),
        (true, true, 0, Ending::Keeper),
        (true, true, 1, Ending::Maker),
    ] {
        let base = ride(false, scenic, second, kit);
        let mut all = ride(true, scenic, second, kit);
        assert_eq!(all.run.ending, Some(ending));
        // Compare *everything* the original run knew, including weather
        // reports, UTC, route, tape, stamps, random seed and achievements.
        all.errands = Default::default();
        all.run.replies.clear();
        // The news follows the Sydney solution, unlike route and rewards.
        assert_ne!(all.run.desk, base.run.desk);
        all.run.desk = base.run.desk;
        all.album.christmas = base.album.christmas;
        assert_eq!(base, all);
    }
}

#[test]
fn player_guide_shortcut_opens_greywater_from_a_fresh_title() {
    use Key::*;
    let mut h = Game::new(World::default(), Title::default());
    play_keys(
        &mut h,
        &[Up, Up, Return, Space, Down, Down, Right, Right, Return],
    );
    assert_eq!(h.phase(), Some("adventure"));
    assert!(words(&h).contains("Greywater Quay"));
}

#[test]
fn workshop_can_finish_and_replay_every_branch_on_a_controller() {
    let mut h = Game::new(World::default(), Title::default());
    h.connect_pad();
    for p in [Pad::DPadUp, Pad::DPadUp, Pad::A, Pad::X] {
        tap(&mut h, p)
    }
    assert_eq!(h.phase(), Some("cities"));
    let original = h.app.ctx.game.book.clone();
    for pass in 0..2 {
        for city in [
            Auckland,
            Wellington,
            Sydney,
            Tokyo,
            Manila,
            Istanbul,
            Vienna,
            London,
            Reykjavik,
            NewYork,
            Montreal,
            Vancouver,
            Honolulu,
            Nairobi,
            CapeTown,
            Rio,
            BuenosAires,
        ] {
            assert!(words(&h).contains(city.adventure()));
            for (card, path) in paths(city) {
                tap(&mut h, Pad::A);
                assert_eq!(h.phase(), Some("adventure"));
                for dirs in path {
                    for dir in dirs {
                        tap(
                            &mut h,
                            match dir {
                                Up => Pad::DPadUp,
                                Down => Pad::DPadDown,
                                Right => Pad::DPadRight,
                                Left => Pad::DPadLeft,
                            },
                        )
                    }
                    tap(&mut h, Pad::A);
                }
                assert_eq!(h.phase(), Some("receipt"), "{city:?}: {}", words(&h));
                assert!(words(&h).contains(card.scene()));
                tap(&mut h, Pad::A);
                assert!(h.app.ctx.game.book.errands.cards.contains(&card));
                assert_eq!(h.phase(), Some("cities"));
            }
            assert!(words(&h).contains("again"));
            tap(&mut h, Pad::RightTrigger);
            assert!(!words(&h).contains(city.errand()));
            tap(&mut h, Pad::DPadRight);
        }
        let b = &h.app.ctx.game.book;
        assert_eq!(b.errands.cards.len(), 35, "{pass}");
        assert_eq!(b.run, original.run);
        assert_eq!(b.album, original.album);
        assert_eq!(b.cards, original.cards);
    }
    let save = data(&mut h);
    let mut h = fresh(save);
    assert_eq!(h.app.ctx.game.book.errands.cards.len(), 35);
    assert!(!words(&h).contains("Continue"));
    play_keys(&mut h, &[Key::Down, Key::Return, Key::Up]);
    for card in h.app.ctx.game.book.errands.cards.clone() {
        assert!(words(&h).contains(card.name()), "{}", words(&h));
        h.clear();
        h.press(Key::V);
        assert!(h.spoken().join(" ").contains(card.scene()));
        assert!(!h.played().is_empty());
        h.press(Key::Right)
    }
}

#[test]
fn both_chapter_invitations_work_and_follow_santa_to_the_tour() {
    use Key::*;
    let mut h = Game::new(crate::support::legacy_chapter(World::default()), Title::default());
    play_keys(
        &mut h,
        &[
            Return, Return, Return, Return, Return, Return, Right, Return, Left, Return,
        ],
    );
    h.frame(7.);
    assert_eq!(h.phase(), Some("runway"));
    crate::support::key(&mut h, KpEnter);
    let a = walk_in_game(&mut h, Auckland, 1, true);
    h.press(Space);
    h.frame(10.);
    crate::support::key(&mut h, Return);
    assert_eq!(h.phase(), Some("approach"));
    crate::support::key(&mut h, Return);
    let b = walk_in_game(&mut h, Sydney, 0, true);
    play_keys(&mut h, &[Space, Return, Return, Return, Return, Space]);
    reload(&mut h);
    let run = &h.app.ctx.game.book.run;
    assert_eq!(run.page, Page::Pack);
    assert_eq!(run.at, Sydney);
    assert_eq!(run.replies, [a, b]);
    assert!(run.echoes.is_empty());
    assert_eq!(run.delivered, [Auckland]);
}

#[test]
fn an_interruption_keeps_the_tool_wrong_fit_and_help_in_sync() {
    use Key::*;
    let mut h = approach(London);
    let before = h.app.ctx.game.book.clone();
    play_keys(&mut h, &[Return, Escape]);
    assert_eq!(h.app.ctx.game.book, before);
    play_keys(&mut h, &[Return, Return, Right, Return, Return]);
    assert!(words(&h).contains("rope still"));
    let rejected = words(&h);
    reload(&mut h);
    assert_eq!(words(&h), rejected);
    play_keys(&mut h, &[Space]);
    assert!(words(&h).contains("> The shipyard"));
    play_keys(
        &mut h,
        &[Return, Left, Return, Return, Return, Return, Up, Right],
    );
    let tray = words(&h);
    assert!(
        tray.contains("Facing up") && tray.contains("> Tower"),
        "{tray}"
    );
    reload(&mut h);
    assert_eq!(words(&h), tray);
    h.connect_pad();
    tap(&mut h, Pad::B);
    assert_eq!(h.phase(), Some("approach"));
    assert!(words(&h).contains("resumes"));
    assert_eq!(h.app.ctx.game.book.run, before.run);
    reload(&mut h);
    crate::support::key(&mut h, Return);
    assert_eq!(words(&h), tray);
    // Skip the remaining errand, land and return through the journal. The
    // workshop can finish the gift without replacing a later tour save.
    play_keys(&mut h, &[Escape, Space, Return]);
    assert_eq!(h.phase(), Some("postcard"));
    let run = h.app.ctx.game.book.run.clone();
    play_keys(&mut h, &[J, Space, Space, Return]);
    assert_eq!(words(&h), tray);
    h.press(Down);
    let file = data(&mut h);
    h = fresh(file);
    play_keys(&mut h, &[Up, Up, Return, Space, Return]);
    assert!(words(&h).contains("Sea steps"));
    play_keys(&mut h, &[Return, Left, Return, Return, Return]);
    assert_eq!(h.phase(), Some("receipt"));
    let c = Card::Harbour(santas_world_tour::adventure::Model::Crane);
    assert!(words(&h).contains(c.scene()));
    play_keys(&mut h, &[Return, Escape, Escape, Down, Down, Return]);
    assert_eq!(h.phase(), Some("postcard"));
    assert_eq!(h.app.ctx.game.book.run, run);
    assert_eq!(h.app.ctx.game.book.errands.cards, [c]);
    play_keys(&mut h, &[J, Up, V]);
    assert!(
        words(&h).contains(c.reply()),
        "{} / {}",
        h.app.top_name(),
        words(&h)
    );
    assert!(h.spoken().join(" ").contains(c.scene()));
}

#[test]
fn every_city_can_be_played_muted_with_remapped_actions_and_still_large_type() {
    use hearken::visuals::Renderer;
    use Key::*;
    let mut renderer = Renderer::default();
    for city in WEATHER_CITIES {
        let mut h = approach(city);
        h.app.ctx.settings.audio.set_volume(Bus::MASTER, 0);
        h.app.ctx.audio.set_bus_volume(Bus::MASTER, 0.);
        h.app.ctx.settings.game.quiet_pip = true;
        h.app.ctx.settings.display.text_percent = 200;
        h.app.ctx.settings.display.high_contrast = true;
        h.app.ctx.settings.display.reduced_motion = true;
        h.app
            .ctx
            .bindings
            .set_chord(Control::Choose, Chord::plain(F));
        h.app.ctx.bindings.set_chord(Control::Read, Chord::plain(P));
        h.app.ctx.bindings.set_chord(Control::Fly, Chord::plain(G));
        assert!(words(&h).contains("F for") && words(&h).contains("G lands"));
        h.press(F);
        for (card, path) in paths(city) {
            for dirs in path {
                let s = h.app.ctx.game.book.errands.pending(city).unwrap().scene();
                let before = h.app.ctx.game.book.clone();
                h.clear();
                h.press(F1);
                assert!(h.spoken().join(" ").contains("G goes back"));
                h.press(P);
                assert!(h.spoken().join(" ").contains(s.pip));
                assert!(words(&h).contains(s.pip));
                play_keys(&mut h, &[F2, R, J, S]);
                assert!(h.spoken().join(" ").contains(city.errand()));
                let frame = h.app.visual_scene();
                assert!(frame.high_contrast && frame.text_percent == 200);
                h.frame(30.);
                assert_eq!(frame.shapes, h.app.visual_scene().shapes);
                if city == London || s.count() > 2 {
                    for size in [(640, 480), (800, 1080), (1920, 1080)] {
                        renderer.build(&frame, size, true);
                        assert!(renderer.painter.batches.iter().all(|b| b
                            .vertices
                            .iter()
                            .all(|p| p.position.x.is_finite() && p.position.y.is_finite())));
                    }
                }
                assert_eq!(before, h.app.ctx.game.book);
                for d in dirs {
                    h.press(match d {
                        Direction::Left => Left,
                        Direction::Right => Right,
                        Direction::Up => Up,
                        Direction::Down => Down,
                    })
                }
                h.press(F);
            }
            assert_eq!(h.phase(), Some("receipt"));
            assert!(words(&h).contains(card.scene()));
            h.press(G);
        }
        h.press(Escape);
        assert_eq!(h.phase(), Some("approach"));
    }
}

#[test]
fn braille_alone_gets_the_clues_and_the_whole_ending() {
    use hearken::speech::{
        fakes::{FakeRegistry, FakeVoice},
        Speech, VoiceFeatures,
    };
    use Key::*;
    let mut h = approach(London);
    let nvda = FakeVoice::new("NVDA", 103, VoiceFeatures::BRAILLING);
    let events = FakeVoice::new("SAPI", 97, VoiceFeatures::ADJUSTABLE);
    h.app.ctx.speech = Box::new(Speech::with_registry(
        Box::new(FakeRegistry::new(vec![nvda.clone(), events.clone()])),
        None,
    ));
    h.app.ctx.settings.speech.braille_only = true;
    h.app.ctx.apply_speech_settings();
    h.app.ctx.settings.display.enabled = false;
    let (card, path) = paths(London).pop().unwrap();
    play_keys(&mut h, &[R, Return]);
    for dirs in path {
        let scene = h.app.ctx.game.book.errands.pending(London).unwrap().scene();
        play_keys(&mut h, &[V, F1, R, S, J]);
        let cell = nvda.brailled().join(" ");
        for expected in [scene.story, scene.pip, "Escape leaves", "Greywater Quay"] {
            assert!(cell.contains(expected), "missing {expected}")
        }
        step(&mut h, &dirs)
    }
    for k in [V, Return, J, Up, R, V, Space, Space, Right] {
        crate::support::key(&mut h, k)
    }
    let cells = nvda.brailled().join(" ");
    for text in [
        card.name(),
        card.reply(),
        card.scene(),
        "City adventures",
        "The Echo in the cellar",
    ] {
        assert!(cells.contains(text), "missing {text}")
    }
    assert!(nvda.spoken().is_empty() && events.spoken().is_empty());
    nvda.set_fail_braille(true);
    h.press(R);
    assert!(!nvda.spoken().is_empty());
}

#[test]
fn a_workshop_visit_from_an_old_ending_neither_reopens_nor_overwrites_it() {
    use Key::*;
    let old: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/f9ccbf8.json")).unwrap();
    for name in ["end", "parked", "garden", "book"] {
        let raw = serde_json::to_vec(&old[name]).unwrap();
        let mut h = fresh(raw.clone());
        let original = h.app.ctx.game.book.clone();
        play_keys(&mut h, &[Up, Up, Return, Space, Down, Down, Right, Right]);
        assert_eq!(data(&mut h), raw);
        assert!(words(&h).contains("Greywater Quay"));
        crate::support::key(&mut h, Return);
        let (card, path) = &paths(London)[0];
        for directions in path {
            step(&mut h, directions)
        }
        assert_eq!(h.phase(), Some("receipt"));
        play_keys(&mut h, &[Return, Escape, Escape]);
        let mut loaded = fresh(data(&mut h));
        assert!(!loaded.app.ctx.game.save_failed);
        assert_eq!(loaded.app.ctx.game.book.errands.cards, [*card]);
        if original.run.active() {
            crate::support::key(&mut loaded, Return)
        }
        let mut compare = loaded.app.ctx.game.book.clone();
        compare.errands = Default::default();
        assert_eq!(compare, original)
    }
}

#[test]
fn wrong_town_duplicate_reply_and_malformed_undo_history_are_protected() {
    use Key::*;
    let mut h = approach(Montreal);
    play_keys(&mut h, &[Return, Return, Up]);
    let b: serde_json::Value = serde_json::from_slice(&data(&mut h)).unwrap();
    for case in 0..5 {
        let mut file = b.clone();
        match case {
            0 => file["errands"]["open"] = serde_json::json!("London"),
            1 => file["errands"]["cards"] = serde_json::json!(["Hat", "Hat"]),
            2 => file["errands"]["pending"][0]["trail"][0]["at"] = serde_json::json!(13),
            3 => file["run"]["replies"] = serde_json::json!(["Pennant"]),
            _ => file["errands"]["pending"][0]["hands"]["at"] = serde_json::json!(6),
        }
        let raw = serde_json::to_vec(&file).unwrap();
        let mut h = fresh(raw.clone());
        assert!(h.app.ctx.game.save_failed, "case {case}");
        play_keys(
            &mut h,
            &[Up, Up, Return, Space, Return, Right, Return, Escape],
        );
        assert_eq!(data(&mut h), raw);
    }
}

#[test]
fn real_london_offer_survives_aurora_runners_tape_and_a_second_visit() {
    use Key::*;
    let mut h = Game::new(World::default(), Title::default());
    super::tour(&mut h, &CITIES, false);
    let mut cities = CITIES.to_vec();
    cities.insert(8, Reykjavik);
    crate::support::key(&mut h, Return);
    for _ in 0..210 {
        let r = h.app.ctx.game.book.run.clone();
        match r.page {
            Page::End => break,
            Page::Pack | Page::Radio => choose(&mut h, 1),
            Page::Reunion | Page::Lift => h.frame(10.),
            Page::Route => {
                let i = r
                    .routes()
                    .iter()
                    .position(|&c| c == cities[r.visited.len()])
                    .unwrap();
                choose(&mut h, i)
            }
            Page::Runway => {
                if r.offered().is_some() {
                    h.press(Right)
                }
                h.press(Space);
            }
            Page::Encounter => explore(&mut h, false, true),
            Page::Delivery => solve(&mut h, false),
            Page::Approach => {
                if [London, Reykjavik].contains(&r.target) {
                    for choice in [0, 1, 0] {
                        crate::support::key(&mut h, Return);
                        walk_in_game(&mut h, r.target, choice, choice == 0);
                    }
                }
                h.press(Space);
            }
            Page::Home => {
                assert_eq!(r.options().len(), 4);
                assert!(r.options()[2].contains("tape"));
                assert!(r.options()[3].contains("Wicket"));
                choose(&mut h, 2);
            }
            _ => crate::support::key(&mut h, Return),
        }
    }
    reload(&mut h);
    let b = &h.app.ctx.game.book;
    assert_eq!(b.run.page, Page::End);
    assert_eq!(b.run.delivered, cities);
    assert_eq!(b.run.replies.len(), 2);
    assert_eq!(b.errands.cards.len(), 4);
    assert_eq!(b.run.echoes.len(), 5);
    assert_eq!(
        b.album.christmas.unwrap().opening,
        Opening::Parcel(*b.run.echoes.last().unwrap())
    );
    assert_eq!(b.album.tours, 2);
}

#[test]
fn listening_in_one_ear_and_leaving_the_score_never_leaks_a_delayed_reply() {
    use Key::*;
    for city in WEATHER_CITIES {
        for (card, path) in paths(city) {
            let mut h = approach(city);
            h.app.ctx.settings.game.centred_cues = true;
            crate::support::key(&mut h, Return);
            for dirs in path {
                h.clear();
                step(&mut h, &dirs);
                for id in h.played() {
                    if let Some(channel) = h.sounds.channel_of(&id) {
                        if let Some(mix) = h.sounds.last_mix(channel) {
                            assert_eq!(mix.pan, 0., "{city:?}: {id}");
                        }
                    }
                }
            }
            assert_eq!(h.phase(), Some("receipt"));
            let tracks = h.played();
            let tune = tracks.iter().find(|k| k.starts_with("reply_")).unwrap();
            let channel = h.sounds.channel_of(tune).unwrap();
            assert!(h.sounds.is_playing(channel));
            let end = h.app.ctx.game.book.clone();
            h.clear();
            h.press(V);
            let handle = h.sounds.channel_of(tune).unwrap();
            assert!(!h.sounds.is_playing(channel));
            assert_eq!(end, h.app.ctx.game.book);
            assert!(h.sounds.is_playing(handle));
            if matches!(card, Card::Harbour(_)) {
                assert!(h.played().iter().any(|k| k == "attic_step"))
            }
            h.press(Escape);
            assert!(!h.sounds.is_playing(handle));
            h.frame(12.);
            assert_eq!(h.app.ctx.game.book.errands.cards, [card]);
            assert!(h.app.ctx.game.book.run.echoes.is_empty());
        }
    }
}

#[test]
fn sydney_side_story_resumes_with_controller_and_keeps_the_original_visit() {
    use Key::*;
    let mut h = approach(Sydney);
    h.connect_pad();
    let run = h.app.ctx.game.book.run.clone();
    assert!(words(&h).contains("Someone tall"));
    tap(&mut h, Pad::LeftStick);
    assert!(words(&h).contains("Finally! You're late."));
    tap(&mut h, Pad::A);
    tap(&mut h, Pad::A);
    assert!(words(&h).contains("Try its neighbour"));
    tap(&mut h, Pad::DPadRight);
    let mut h = fresh(data(&mut h));
    play_keys(&mut h, &[Return]);
    assert!(words(&h).contains("> Star with one tap"));
    h.connect_pad();
    tap(&mut h, Pad::A);
    tap(&mut h, Pad::A);
    assert!(words(&h).contains("A surprise for Mum"));
    tap(&mut h, Pad::X);
    assert_eq!(h.phase(), Some("approach"));
    assert!(words(&h).contains("resumes Someone tall"));
    play_keys(&mut h, &[A, Right, Return]);
    assert_eq!(h.phase(), Some("receipt"));
    assert!(words(&h).contains("Stars over breakfast"));
    play_keys(&mut h, &[Return, J]);
    assert!(words(&h).contains("Side stories") || h.app.ctx.top_screen() == "christmas_ride_journal");
    play_keys(&mut h, &[Escape, Return]);
    assert!(words(&h).contains("One singer short"));
    play_keys(&mut h, &[Escape]);
    assert_eq!(h.app.ctx.game.book.run, run);
    assert!(h.app.ctx.game.book.errands.cards.is_empty());
}

#[test]
fn remapped_level_climbs_in_flight_and_opens_the_side_story_on_approach() {
    use hearken::PadChord;
    use Key::*;

    let configured = |page| {
        let mut book = Book::default();
        book.start(false);
        book.run.at = London;
        book.run.target = NewYork;
        book.run.visited.push(London);
        book.run.aurora = true;
        book.run.change(page);
        let mut h = fresh(serde_json::to_vec(&book).unwrap());
        h.app.ctx.bindings.set_chord(Control::Level, Chord::plain(G));
        h.app.ctx.bindings.set_pad_chord(Control::Level, PadChord::plain(Pad::LeftTrigger));
        play_keys(&mut h, &[Return]);
        h
    };

    let mut flight = configured(Page::Flight);
    assert!(words(&flight).contains("G climbs above the clouds"));
    assert!(!words(&flight).contains("Third place"));
    play_keys(&mut flight, &[A]);
    assert!(!flight.app.ctx.game.book.run.high);
    play_keys(&mut flight, &[G]);
    assert!(flight.app.ctx.game.book.run.high);
    flight.connect_pad();
    tap(&mut flight, Pad::LeftTrigger);
    assert!(!flight.app.ctx.game.book.run.high);
    assert_eq!(flight.phase(), Some("flight"));

    let mut approach = configured(Page::Approach);
    assert!(words(&approach).contains("G for a side story. Third place."));
    play_keys(&mut approach, &[A]);
    assert_eq!(approach.phase(), Some("approach"));
    play_keys(&mut approach, &[G, Space]);
    approach.connect_pad();
    tap(&mut approach, Pad::LeftShoulder);
    let binding = approach.app.ctx.control_name(Control::Level);
    assert!(words(&approach).contains(&format!("{binding} resumes Third place.")));
    tap(&mut approach, Pad::LeftTrigger);
    assert_eq!(approach.phase(), Some("adventure"));
    assert!(!approach.app.ctx.game.book.run.high);
}
