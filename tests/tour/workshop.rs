//! Exercise the actual screen stack. Replaying a delivery must never
//! replace an unfinished one, even when the program closes on the toy.
use super::*;
use santas_world_tour::{
    crossing::{Echo, Site, Tone},
    progress::Lamp,
    Control,
};
use hearken::{Chord, ControllerButton as Pad, Game as _, InputEvent, Key};
use City::*;

fn keys(h: &mut Game, seq: &[Key]) {
    for &k in seq {
        crate::support::key(h, k);
    }
}
fn tap(h: &mut Game, p: Pad) {
    crate::support::button(h, p);
    h.send(InputEvent::button_up(p));
}
fn saved(h: &mut Game) -> Vec<u8> {
    h.app.ctx.vault.read("ride.json").trusted().unwrap()
}
fn workshop(h: &Game) {
    assert_eq!(h.app.top_name(), "christmas_ride_workshop");
}
fn chapter_end(h: &mut Game) {
    *h = Game::new(crate::support::legacy_chapter(World::default()), Title::default());
    keys(
        h,
        &[
            Return, Return, Return, Return, Return, Return, Right, Return, Left, Return,
        ],
    );
    h.frame(7.);
    h.press(Space);
    h.frame(8.);
    keys(h, &[Return, Space, Return, Return, Return, Return]);
    assert_eq!(h.phase(), Some("ending"));
}

#[test]
fn from_sydney_to_auckland_without_repeating_the_tutorial() {
    use Page::*;
    let mut h = Game::new(World::default(), Title::default());
    chapter_end(&mut h);
    let old = h.app.ctx.game.book.clone();
    assert!(h
        .app
        .top_lines()
        .join(" ")
        .contains("starts the world tour here in Sydney"));
    h.app.ctx.bindings.set_chord(Control::Fly, Chord::plain(F));
    keys(&mut h, &[Space, R]);
    assert_eq!(h.phase(), Some("ending"));
    assert!(h.spoken().join(" ").contains("F starts the world tour"));
    h.press(F);
    let b = &h.app.ctx.game.book;
    assert_eq!(b.run.at, Sydney);
    assert_eq!(b.run.page, Pack);
    assert_eq!(b.run.kilometres, old.run.kilometres);
    assert_eq!(b.run.utc, old.run.utc);
    assert_eq!(b.run.delivered, [Auckland]);
    assert_eq!(b.run.visited, [Auckland, Sydney]);
    assert!(!b.run.round.offered(Sydney));
    assert!(b.album.glass && !b.run.chapter);
    assert_eq!(b.album.tours, 0);
    reload(&mut h);
    for _ in 0..190 {
        let r = &h.app.ctx.game.book.run;
        match r.page {
            End => break,
            Welcome | Bike | Gift | Place | Reunion | Parked => panic!("restarted the chapter"),
            Lift => h.frame(9.),
            Approach | Runway => h.press(Space),
            Delivery => solve(&mut h, false),
            DeliveryFinish => {
                let option = usize::from(matches!(r.at, Istanbul | Nairobi));
                choose(&mut h, option);
            }
            _ => crate::support::key(&mut h, Return),
        }
        reload(&mut h);
    }
    assert_eq!(h.phase(), Some("ending"));
    let b = &h.app.ctx.game.book;
    assert_eq!((b.chapters, b.album.tours), (2, 1));
    assert_eq!(&b.run.delivered[..2], [Auckland, Sydney]);
    assert!(b.album.compass && b.album.runners);
    assert_eq!(b.run.delivered.len(), b.cards.len());
}

#[test]
fn replay_all_earned_letters_and_all_five_stops_without_touching_the_vault() {
    let mut h = Game::new(World::default(), Title::default());
    tour(&mut h, &CITIES, false);
    let mut route = CITIES.to_vec();
    route.insert(8, Reykjavik);
    itinerary(&mut h, &route, false, 1, 0, true);
    itinerary(&mut h, &route, false, 1, 1, true);
    let before = h.app.ctx.game.book.clone();
    let file = saved(&mut h);
    let mail = before.album.archive.as_ref().unwrap();
    keys(&mut h, &[Up, Up, Return, Down]);
    workshop(&h);
    let mut visits = 0;
    for &city in &mail.served {
        for face in 0..=mail.stamps.iter().filter(|s| s.city() == city).count() {
            if face != 0 {
                h.press(V);
            }
            assert!(h.app.top_lines().join(" ").contains(city.name()));
            crate::support::key(&mut h, Return);
            assert_eq!(h.phase(), Some("letter"));
            assert_eq!(h.app.ctx.game.book.run.at, city);
            assert_eq!(h.app.ctx.game.book.run.returning(), face != 0);
            keys(&mut h, &[F1, R, J, Return]);
            if face == 0 && city == Auckland {
                keys(&mut h, &[Right, Return, Left, Return]);
                h.frame(8.);
                assert_eq!(h.phase(), Some("reunion"));
            } else {
                solve(&mut h, false);
            }
            Ride::on_exit(&mut h.app.ctx);
            assert_eq!(saved(&mut h), file);
            crate::support::key(&mut h, Return);
            workshop(&h);
            assert_eq!(h.app.ctx.game.book, before);
            visits += 1;
        }
        h.press(Right);
    }
    assert_eq!(visits, 13 + mail.stamps.len());
    h.press(Down);
    for site in [
        Site::Lagoon,
        Site::Theatre,
        Site::Windows,
        Site::Station,
        Site::Studio,
    ] {
        crate::support::key(&mut h, Return);
        assert_eq!(h.phase(), Some("encounter"));
        assert_eq!(h.app.ctx.game.book.run.chart.via, Some(site));
        keys(&mut h, &[F1, R, V, Space]);
        workshop(&h);
        crate::support::key(&mut h, Return);
        explore(&mut h, false, false);
        keys(&mut h, &[V, Return]);
        workshop(&h);
        assert_eq!(h.app.ctx.game.book, before);
        assert_eq!(saved(&mut h), file);
        h.press(Right);
    }
    h.press(Down);
    assert!(h.app.top_lines().join(" ").contains("Last Christmas"));
    h.press(Right);
    assert!(h.app.top_lines().join(" ").contains("Kai's tape"));
    h.clear();
    crate::support::key(&mut h, Return);
    assert!(!h.played().is_empty());
    h.press(Escape);
    assert_eq!(h.app.depth(), 1);
    assert_eq!(saved(&mut h), file);
}

fn previous(name: &str) -> Game {
    let old: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/f9ccbf8.json")).unwrap();
    let expected: Book = serde_json::from_value(old[name].clone()).unwrap();
    let mut h = Game::new(
        World::default(),
        Install(serde_json::to_vec(&old[name]).unwrap()),
    );
    h.frame(0.);
    assert!(!h.app.ctx.game.save_failed);
    if expected.run.active() {
        crate::support::key(&mut h, Return);
    }
    assert_eq!(expected, h.app.ctx.game.book);
    h
}
#[test]
fn old_returns_survive_workshop_back_replays_and_shutting_down() {
    for name in ["book", "bakery", "garden", "end", "parked"] {
        let mut h = previous(name);
        let before = h.app.ctx.game.book.clone();
        let parked = !before.run.active();
        if parked {
            keys(&mut h, &[Up, Up, Return]);
        } else {
            keys(&mut h, &[J, Space]);
        }
        workshop(&h);
        let bytes = saved(&mut h);
        keys(&mut h, &[F1, R, Return, Right, Down]);
        h.connect_pad();
        for (n, seq) in [
            [Pad::A, Pad::A, Pad::A],
            [Pad::RightTrigger, Pad::A, Pad::A],
        ]
        .iter()
        .enumerate()
        {
            for &key in seq {
                tap(&mut h, key);
                Ride::on_exit(&mut h.app.ctx);
                assert!(
                    saved(&mut h) == bytes,
                    "save changed while revisiting {name}"
                );
            }
            assert_eq!(h.phase(), Some(if n == 0 { "gift" } else { "delivery" }));
            h.frame(120.);
            tap(&mut h, Pad::B);
            workshop(&h);
            assert_eq!(h.app.ctx.game.book, before);
        }
        tap(&mut h, Pad::B);
        if !parked {
            assert_eq!(h.app.top_name(), "christmas_ride_journal");
            tap(&mut h, Pad::B);
            reload(&mut h);
        }
        assert_eq!(h.app.ctx.game.book, before);
    }
}

#[test]
fn lamp_is_opt_in_remappable_persistent_and_uses_real_clearance() {
    let mut h = Game::new(crate::support::legacy_chapter(World::default()), Title::default());
    keys(&mut h, &[Return, J, Space, Up, Up, Return]);
    assert!(h.app.top_lines().join(" ").contains("unlock a lamp"));
    keys(
        &mut h,
        &[
            Escape, Escape, Return, Return, Return, Return, Return, Right, Return, Left, Return,
        ],
    );
    h.frame(7.);
    assert_eq!(h.phase(), Some("runway"));
    let r = h.app.ctx.game.book.run.clone();
    let plain = h.app.visual_scene().shapes;
    h.app.ctx.bindings.set_chord(Control::Fly, Chord::plain(F));
    h.app.ctx.bindings.set_chord(Control::Next, Chord::plain(N));
    keys(&mut h, &[J, Space]);
    assert_eq!(h.app.top_name(), "christmas_ride_journal");
    assert!(h.app.top_lines().join(" ").contains("F opens the workshop"));
    keys(&mut h, &[F, Up, Up, N, V]);
    workshop(&h);
    assert_eq!(h.app.ctx.game.book.album.lamp, Lamp::Off);
    keys(&mut h, &[Return, Escape, Escape]);
    assert_eq!(h.app.ctx.game.book.run, r);
    let lit = h.app.visual_scene().shapes;
    assert_ne!(lit, plain);
    reload(&mut h);
    assert_eq!(
        h.app.ctx.game.book.album.signal(),
        Some(Echo::Sound(Tone::Bell))
    );
    h.press(Space);
    h.frame(8.);
    h.clear();
    crate::support::key(&mut h, Return);
    assert_eq!(h.phase(), Some("approach"));
    assert!(h
        .spoken()
        .join(" ")
        .contains("Landing lamp. Maia's gate bell"));
    assert!(h
        .app
        .top_lines()
        .join(" ")
        .contains("Landing lamp. Maia's gate bell"));
    h.press(V);
    assert_eq!(
        h.played()
            .iter()
            .filter(|k| k.as_str() == "doorbell")
            .count(),
        2
    );
    reload(&mut h);
    keys(&mut h, &[J, Space, Up, Up, Left, Return, Escape, Escape]);
    assert!(h.app.ctx.game.book.album.signal().is_none());
    h.press(Space);
    assert_eq!(h.phase(), Some("landing"));
}
