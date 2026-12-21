mod support;

use santas_world_tour::{geography::CITIES, Book, City, Page, Ride, Run, Title, World};
use hearken::{Ctx, Headless, Key::*, State};

type Game = Headless<Ride>;

fn paths(prefix: Vec<City>, aurora: bool, out: &mut Vec<Vec<City>>) {
    let last = prefix.last().unwrap();
    let mut run = Run::default();
    run.at = *last;
    run.aurora = aurora;
    let next = run.routes();
    if next.is_empty() {
        assert_eq!(*last, City::Honolulu);
        out.push(prefix);
        return;
    }
    for &n in next {
        assert!(!prefix.contains(&n), "route cycle");
        let mut branch = prefix.clone();
        branch.push(n);
        paths(branch, aurora, out);
    }
}

/// The new app has no reference to the previous World or screen stack.
struct Install(Vec<u8>);
impl State<Ride> for Install {
    fn name(&self) -> &'static str {
        "christmas_ride_test_install"
    }
    fn enter(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.vault.write("ride.json", &self.0).unwrap();
        ctx.reset_to(Title::default());
    }
    fn help(&self, _: &Ctx<Ride>) -> String {
        String::new()
    }
}

fn reload(h: &mut Game) {
    let before = h.app.ctx.game.book.clone();
    let bytes = h.app.ctx.vault.read("ride.json").trusted().unwrap();
    assert_eq!(serde_json::from_slice::<Book>(&bytes).unwrap(), before);
    let mut new = Game::new(World::default(), Install(bytes));
    new.frame(0.);
    assert!(
        new.app.top_lines().iter().any(|s| s.contains("Continue")),
        "{:?}",
        new.app.top_lines()
    );
    crate::support::key(&mut new, Return);
    assert_eq!(new.app.ctx.game.book, before);
    *h = new;
}

fn choose(h: &mut Game, index: usize) {
    let n = h.app.ctx.game.book.run.options().len();
    assert!(index < n, "{index} from {:?}", h.app.top_lines());
    for _ in 0..n {
        if h.app.ctx.game.book.run.cursor == index {
            break;
        }
        h.press(Right);
    }
    assert_eq!(h.app.ctx.game.book.run.cursor, index);
    assert!(h.app.top_lines().iter().any(|s| s.starts_with("> ")));
    crate::support::key(h, Return);
}

#[test]
fn nairobi_reflects_the_powered_lamp_at_night_and_by_day() {
    for (hour, minute, daylight) in [(0, 33, false), (12, 33, true)] {
        let mut book = Book::default();
        book.start(false);
        let run = &mut book.run;
        run.utc = 1440 + hour * 60 + minute - City::Nairobi.local(0);
        run.at = City::Nairobi;
        run.visited
            .extend([City::Sydney, City::Manila, City::Nairobi]);
        run.page = Page::Letter;
        assert_eq!(run.at.daylit(run.utc), daylight);
        let mut h = Game::new(
            World::default(),
            Install(serde_json::to_vec(&book).unwrap()),
        );
        h.frame(0.);
        crate::support::key(&mut h, Return);
        assert!(h
            .app
            .top_lines()
            .join(" ")
            .contains("mirror where it catches the kitchen lamp"));
        crate::support::key(&mut h, Return);
        choose(&mut h, 1);
        assert!(h
            .app
            .top_lines()
            .join(" ")
            .contains("kitchen lamp shines onto the mirror"));
        reload(&mut h);
        h.clear();
        h.press(R);
        assert!(h
            .spoken()
            .join(" ")
            .contains("kitchen lamp shines onto the mirror"));
        choose(&mut h, 0);
        assert_eq!(h.phase(), Some("delivery_finish"));
        choose(&mut h, 1);
        assert_eq!(h.phase(), Some("thanks"));
        assert!(h
            .app
            .top_lines()
            .join(" ")
            .contains("stripe of light from the kitchen lamp"));
    }
}

fn return_steps(run: &santas_world_tour::Run) -> &'static [usize] {
    use santas_world_tour::season::Guide;
    use City::*;
    let guide = run.round.guide();
    let city = run.at;
    let first = run.seed.is_multiple_of(2);
    match city {
        Nairobi => &[1, 0, 2],
        CapeTown => &[2, 0, 1],
        Rio => &[1, 2, 0],
        BuenosAires => &[2, 0, 1],
        Auckland if first => &[1, 0],
        Auckland => &[1, 1],
        Wellington if first => &[0, 2],
        Wellington => &[2, 0],
        Sydney => &[0, 1, 2, 0, 1, 2],
        Tokyo => &[0, 1, 2],
        Manila if first => &[1, 0],
        Manila => &[0, 2],
        Istanbul => &[0, 0, 2],
        Vienna => match guide {
            Guide::Pony => &[0, 0, 1, 2],
            Guide::Fantail => &[0, 1, 1, 2],
            Guide::Bell => &[0, 0, 1, 1, 2],
        },
        London if first => &[0, 1],
        London => &[0, 0],
        NewYork => &[0, 2, 0, 1, 2],
        Montreal if first => &[0, 3, 4],
        Montreal => &[1, 2, 4],
        Reykjavik if first => &[0, 1],
        Reykjavik => &[1, 0],
        Vancouver => match guide {
            Guide::Pony => &[1, 0],
            Guide::Fantail => &[0, 0],
            Guide::Bell => &[2, 0],
        },
        Honolulu if first => &[0, 0, 2, 1],
        Honolulu => &[0, 0, 2, 0],
    }
}

fn solve_again(h: &mut Game, thorough: bool) {
    let run = &h.app.ctx.game.book.run;
    let city = run.at;
    let time = run.time();
    for &i in return_steps(run) {
        assert_eq!(h.phase(), Some("delivery"), "{city:?}");
        choose(h, i);
        if thorough {
            h.press(J);
            h.frame(31.);
            h.press(Escape);
            reload(h);
            assert_eq!(h.app.ctx.game.book.run.time(), time);
        }
    }
    assert_eq!(h.phase(), Some("thanks"), "{city:?}");
    assert!(h.app.ctx.game.book.run.round.stamp(city).is_some());
}

fn solve(h: &mut Game, thorough: bool) {
    if h.app.ctx.game.book.run.at_desk() {
        return solve_again(h, thorough);
    }
    use City::*;
    let (wrong, actions): (usize, &[usize]) = match h.app.ctx.game.book.run.at {
        Auckland => unreachable!(),
        Nairobi => (0, &[1, 0]),
        CapeTown => (0, &[2, 1, 0]),
        Rio => (3, &[0, 2, 3]),
        BuenosAires => (0, &[2, 0]),
        Wellington => (0, &[1, 0]),
        Sydney => (0, &[1, 2, 0]),
        Tokyo => (0, &[3, 1]),
        Manila => (3, &[0, 2, 3]),
        Istanbul => (0, &[2, 0]),
        Vienna => (0, &[2, 0, 1]),
        London => (0, &[1, 2]),
        NewYork => (3, &[1, 2, 3]),
        Montreal => (1, &[2, 0, 1]),
        Vancouver => (1, &[2, 0]),
        Honolulu => (0, &[2, 0, 1]),
        Reykjavik => (0, &[2, 1, 0]),
    };
    if thorough {
        let count = h.app.ctx.game.book.run.delivered.len();
        let question = h.app.top_lines()[1].clone();
        choose(h, wrong);
        h.clear();
        h.press(R);
        assert!(h.spoken().join(" ").contains(&question));
        assert!(h.app.ctx.game.book.run.work.missed);
        assert_eq!(count, h.app.ctx.game.book.run.delivered.len());
        h.press(J);
        h.frame(120.);
        h.press(Escape);
        reload(h);
    }
    for &i in actions {
        assert_eq!(h.phase(), Some("delivery"));
        choose(h, i);
        if thorough {
            reload(h);
        }
    }
    if h.phase() == Some("delivery_finish") {
        let site = h.app.ctx.game.book.run.at;
        let handoff = matches!(site, Istanbul | Nairobi);
        if thorough && handoff {
            choose(h, 0);
            assert!(h.app.ctx.game.book.run.hint.is_some());
            reload(h);
        }
        choose(h, usize::from(handoff || thorough));
        if thorough { reload(h); }
    }
    assert_eq!(h.phase(), Some("thanks"));
}

fn tour(h: &mut Game, route: &[City], thorough: bool) {
    trip(h, route, thorough, 0, 0)
}

fn trip(h: &mut Game, route: &[City], thorough: bool, kit: usize, response: usize) {
    itinerary(h, route, thorough, kit, response, false);
}

fn explore(h: &mut Game, thorough: bool, second: bool) {
    use santas_world_tour::crossing::Site::*;
    let site = h.app.ctx.game.book.run.chart.via.unwrap();
    let n = h.app.ctx.game.book.run.samples().len();
    let choices: &[usize] = match (site, second) {
        // Includes a wrong reply, a mixed shadow, both rooms, the weather
        // channel and undo on both an incomplete and a complete tape.
        (Lagoon, false) => &[0, 0, 1],
        (Lagoon, true) => &[1, 1, 0],
        (Theatre, false) => &[2, 1, 2],
        (Theatre, true) => &[0, 2],
        (Windows, false) => &[1, 0, 0],
        (Windows, true) => &[0, 1, 1],
        (Station, false) => &[2, 0, 0, 1],
        (Station, true) => &[1, 2, 0],
        (Polar, false) => &[0, 1, 0],
        (Polar, true) => &[2, 1, 1],
        (Studio, false) => &[0, n, 0, n - 1, 1, 2, 1, 0, 2, 0],
        (Studio, true) => &[n - 1, 0, n - 1, 2, 0],
    };
    let clock = h.app.ctx.game.book.run.time();
    for &i in choices {
        assert_eq!(h.phase(), Some("encounter"));
        if thorough {
            h.press(J);
            h.frame(130.);
            h.press(Escape);
            h.press(Escape);
            h.frame(90.);
            h.press(Escape);
            reload(h);
        }
        let preview = h
            .app
            .ctx
            .game
            .book
            .run
            .chart
            .activity
            .as_ref()
            .unwrap()
            .audition(i)
            .is_some();
        if preview {
            h.clear();
        }
        choose(h, i);
        if preview {
            if h.app.ctx.settings.speech.braille_only {
                assert!(h.spoken().is_empty());
            } else {
                assert!(h.spoken().join(" ").contains("Kai's tape"));
            }
            assert_eq!(h.phase(), Some("encounter"));
            assert!(h
                .app
                .ctx
                .game
                .book
                .run
                .echoes
                .iter()
                .all(|e| e.site() != Studio));
        }
        assert_eq!(clock, h.app.ctx.game.book.run.time());
        if thorough {
            reload(h);
        }
    }
    assert_eq!(h.phase(), Some("souvenir"));
    assert_eq!(h.app.ctx.game.book.run.echoes.last().unwrap().site(), site);
}

fn itinerary(
    h: &mut Game,
    route: &[City],
    thorough: bool,
    kit: usize,
    response: usize,
    scenic: bool,
) {
    use santas_world_tour::crossing::Site::*;
    let stops = if scenic {
        &[Lagoon, Theatre, Windows, Station, Studio][..]
    } else {
        &[]
    };
    plan_trip(h, route, thorough, kit, response, stops)
}

fn plan_trip(
    h: &mut Game,
    route: &[City],
    thorough: bool,
    kit: usize,
    response: usize,
    stops: &[santas_world_tour::crossing::Site],
) {
    use Page::*;
    let completed = h.app.ctx.game.book.chapters;
    let old = h.app.ctx.game.book.cards.clone();
    crate::support::key(h, Return);
    let mut previous = 0;
    let mut flown = 0;
    let mut arrival = None;
    let mut updates = 0;
    for _ in 0..220 {
        if thorough {
            reload(h);
            let before = h.app.ctx.game.book.clone();
            h.press(S);
            h.press(F1);
            h.press(R);
            assert_eq!(h.app.ctx.game.book, before);
            assert!(!h.app.visual_scene().shapes.is_empty());
        }
        let r = &h.app.ctx.game.book.run;
        assert!(r.time() >= previous);
        previous = r.time();
        if r.duration().is_none() {
            let t = r.time();
            h.frame(90.);
            assert_eq!(h.app.ctx.game.book.run.time(), t);
        }
        let r = &h.app.ctx.game.book.run;
        match r.page {
            Parked => panic!("unexpected return to title"),
            End => break,
            Press if matches!(r.desk, Some(santas_world_tour::desk::Desk::Update(_))) => {
                use santas_world_tour::desk::{Desk, Update};
                let Some(Desk::Update(byline)) = r.desk else { unreachable!() };
                let prior_delivery = r.round.stamp(r.at).is_some();
                let expected = match (r.at, prior_delivery) {
                    (City::Istanbul, false) => Update::Ferry,
                    (City::Istanbul, true) => Update::ModelFerry,
                    (City::Nairobi, false) => Update::Roof,
                    (City::Nairobi, true) => Update::CourtyardCard,
                    _ => panic!("unexpected Parcel Desk update in {:?}", r.at),
                };
                assert_eq!(byline.update, Some(expected));
                updates += 1;
                h.press(F2);
                crate::support::key(h, Return);
            }
            Pack => choose(h, kit),
            Radio | SantaMoment | Promise => choose(h, response),
            Flight if r.aurora && thorough => {
                let high = r.high;
                h.press(A);
                assert_ne!(high, h.app.ctx.game.book.run.high);
                reload(h);
                h.frame(160.);
            }
            Road | Flight if thorough => {
                h.frame(5.);
                reload(h);
                h.frame(140.);
            }
            Landing if thorough => {
                h.frame(1.95);
                reload(h);
                h.frame(3.);
            }
            Reunion | Lift => h.frame(10.),
            Gift => choose(h, 1),
            Place => choose(h, 2),
            DeliveryFinish => {
                let branch = matches!(r.at, City::Istanbul | City::Nairobi);
                choose(h, if branch { 1 } else { response });
                if thorough { reload(h); }
            }
            Route => {
                let next = route[r.visited.len()];
                let i = r.routes().iter().position(|&c| c == next).unwrap();
                choose(h, i);
            }
            Delivery => solve(h, thorough),
            Runway => {
                if r.offered().is_some_and(|s| stops.contains(&s)) {
                    h.press(Right);
                    assert_eq!(h.app.ctx.game.book.run.cursor, 1);
                    if thorough {
                        reload(h);
                    }
                }
                let run = &h.app.ctx.game.book.run;
                flown += run.flight_km();
                arrival = Some(run.utc + run.flight_minutes(run.target));
                h.press(Space);
            }
            Encounter => explore(h, thorough, response != 0),
            Approach => {
                assert_eq!(arrival.take(), Some(r.utc));
                assert_eq!(r.kilometres, flown);
                h.press(Space);
            }
            _ => crate::support::key(h, Return),
        }
    }
    assert_eq!(h.phase(), Some("ending"));
    let b = &h.app.ctx.game.book;
    assert_eq!(b.run.at, City::Auckland);
    assert_eq!(b.run.delivered, route);
    assert_eq!(
        updates,
        usize::from(route.iter().any(|city| matches!(city, City::Istanbul | City::Nairobi))),
    );
    assert_eq!(&b.run.visited[..route.len()], route);
    let distance: u32 = b.run.visited.windows(2).map(|leg| leg[0].km(leg[1])).sum();
    assert_eq!(flown, b.run.kilometres);
    if !stops.is_empty() {
        assert!(flown > distance);
    } else {
        assert_eq!(distance, b.run.kilometres);
    }
    assert!(distance > 35_000);
    assert_eq!(
        b.cards.len(),
        old.iter()
            .chain(route)
            .collect::<std::collections::HashSet<_>>()
            .len()
    );
    assert_eq!(b.chapters, completed + 1);
    assert_eq!(b.album.tours, completed + 1);
    assert!(b.album.glass && b.album.compass && b.album.runners);
    assert!(b.run.calls.len() >= if route.contains(&City::Nairobi) { 2 } else { 5 });
    assert!(b.run.ending.is_some());
    crate::support::key(h, Return);
    assert_eq!(h.app.depth(), 1);
}

#[test]
fn southern_returns_and_both_polar_dispatches_survive_reload() {
    use santas_world_tour::crossing::Site::Polar;
    use City::*;
    let route = [
        Auckland,
        Sydney,
        Manila,
        Nairobi,
        CapeTown,
        Rio,
        BuenosAires,
        Honolulu,
    ];
    let mut h = Game::new(World::default(), Title::default());
    h.frame(0.);
    for response in [0, 1] {
        plan_trip(&mut h, &route, true, 0, response, &[Polar]);
        assert_eq!(
            h.app
                .ctx
                .game
                .book
                .album
                .echoes
                .iter()
                .filter(|e| e.site() == Polar)
                .count(),
            response + 1
        );
    }
    let archive = h.app.ctx.game.book.album.archive.as_ref().unwrap();
    for city in [Nairobi, CapeTown, Rio, BuenosAires] {
        assert!(archive.latest(city).is_some());
    }
}

#[test]
fn southern_aerial_choice_changes_the_ending_with_or_without_a_recording() {
    use santas_world_tour::{crossing::Site::Polar, progress::Ending, radio::Call};
    use City::*;
    let route = [Auckland, Sydney, Tokyo, Nairobi, CapeTown, Rio, BuenosAires, Honolulu];
    for (answer, stops, ending) in [
        (0, &[][..], Ending::Choir),
        (1, &[][..], Ending::Maker),
        (1, &[Polar][..], Ending::Maker),
    ] {
        let mut h = Game::new(World::default(), Title::default());
        plan_trip(&mut h, &route, false, 1, answer, stops);
        let book = &h.app.ctx.game.book;
        let decision = book.run.calls.iter().find(|m| m.call == Call::SouthernGarden).unwrap();
        assert_eq!(decision.second, answer == 1);
        assert_eq!(book.album.christmas.unwrap().southern, Some(answer == 1));
        assert_eq!(book.run.ending, Some(ending));
        assert_eq!(book.run.echoes.is_empty(), stops.is_empty());
        assert!(!book.run.calls.iter().any(|m| matches!(m.call, Call::Garden | Call::Atlantic)));
    }
}

#[test]
fn itinerary_counts_include_direct_and_scenic_plans_before_and_after_unlock() {
    use santas_world_tour::crossing::Site;
    for (aurora, city_count, plan_count) in [(false, 42, 600), (true, 78, 1752)] {
        let mut routes = vec![];
        paths(vec![City::Auckland], aurora, &mut routes);
        assert_eq!(routes.len(), city_count);
        assert_eq!(
            routes.iter().filter(|r| r.contains(&City::Nairobi)).count(),
            6
        );
        assert_eq!(
            routes
                .iter()
                .filter(|r| r.contains(&City::Reykjavik))
                .count(),
            if aurora { 36 } else { 0 }
        );
        let plans: usize = routes
            .iter()
            .map(|route| {
                let optional = route
                    .windows(2)
                    .filter(|leg| Site::between(leg[0], leg[1]).is_some())
                    .count();
                1 << optional
            })
            .sum();
        assert_eq!(plans, plan_count);
    }
}

#[test]
fn every_route_by_keyboard_including_each_reconnection() {
    let mut routes = vec![];
    paths(vec![City::Auckland], false, &mut routes);
    assert_eq!(routes.len(), 42);
    for (index, itinerary) in routes.into_iter().enumerate() {
        let mut h = Game::new(World::default(), Title::default());
        eprintln!("Route {}/42, first visit: {itinerary:?}", index + 1);
        tour(&mut h, &itinerary, false);
        eprintln!("Route {}/42, return visit", index + 1);
        tour(&mut h, &itinerary, false);
        assert_eq!(h.app.ctx.game.book.run.round.signed.len(), itinerary.len());
    }
}

#[test]
fn all_stops_all_clues_and_fresh_process_resume() {
    let mut h = Game::new(World::default(), Title::default());
    tour(&mut h, &CITIES, true);
}

#[test]
fn corrupt_or_inconsistent_save_is_protected() {
    for sample in [
        b"{bad".to_vec(),
        b"{}".to_vec(),
        br#"{"run":{},"cards":[],"chapters":0}"#.to_vec(),
        br#"{"run":{"page":"Delivery","cursor":99999}}"#.to_vec(),
    ] {
        let mut h = Game::new(World::default(), Install(sample.clone()));
        h.frame(0.);
        assert!(h.app.ctx.game.save_failed);
        crate::support::key(&mut h, Return);
        assert_eq!(h.app.ctx.vault.read("ride.json").trusted().unwrap(), sample);
    }
}

#[test]
fn three_endings_unlocks_and_collections_survive_new_games() {
    use santas_world_tour::{
        progress::{Badge, Ending},
        radio::{Call, Kit},
    };
    let mut h = Game::new(World::default(), Title::default());
    tour(&mut h, &CITIES, false);
    let book = &h.app.ctx.game.book;
    assert_eq!(book.album.endings, [Ending::Choir]);
    assert!(book.run.calls.iter().any(|x| x.call == Call::Kite));
    let fast = book.run.utc;
    let mut plus = CITIES.to_vec();
    plus.insert(8, City::Reykjavik);
    trip(&mut h, &plus, true, 1, 1);
    let b = &h.app.ctx.game.book;
    assert_eq!(b.run.kit, Kit::Aerial);
    assert!(b.run.utc > fast);
    assert!(b.run.calls.iter().any(|x| x.call == Call::Whales));
    assert!(b.run.calls.iter().any(|x| x.call == Call::Garden));
    assert_eq!(b.album.endings, [Ending::Choir, Ending::Maker]);
    assert_eq!(b.cards.len(), 13);
    let bytes = h.app.ctx.vault.read("ride.json").trusted().unwrap();
    let mut fresh = Game::new(World::default(), Install(bytes));
    fresh.frame(0.);
    assert_eq!(fresh.app.ctx.game.book, h.app.ctx.game.book);
    trip(&mut fresh, &CITIES, false, 0, 1);
    let b = &fresh.app.ctx.game.book;
    assert_eq!(
        b.album.endings,
        [Ending::Choir, Ending::Maker, Ending::Keeper]
    );
    assert_eq!(b.album.badges.len(), 6);
    assert!(b.album.badges.contains(&Badge::ThreeStories));
    let before = b.album.badges.clone();
    let memories = b.album.memories.len();
    trip(&mut fresh, &CITIES, false, 0, 1);
    trip(&mut fresh, &CITIES, false, 0, 1);
    assert_eq!(fresh.app.ctx.game.book.album.badges, before);
    assert_eq!(fresh.app.ctx.game.book.album.memories.len(), memories);
}

#[test]
fn every_new_northern_route_by_keyboard() {
    let mut routes = vec![];
    paths(vec![City::Auckland], false, &mut routes);
    for mut itinerary in routes {
        let mut h = Game::new(World::default(), Title::default());
        h.app.ctx.game.book.album.runners = true;
        let Some(i) = itinerary.iter().position(|c| *c == City::London) else {
            continue;
        };
        let i = i + 1;
        itinerary.insert(i, City::Reykjavik);
        trip(&mut h, &itinerary, false, 1, 1);
        trip(&mut h, &itinerary, false, 1, 1);
        assert_eq!(h.app.ctx.game.book.run.round.signed.len(), itinerary.len());
    }
}

#[test]
fn braille_only_routes_a_whole_tour_without_spoken_leaks() {
    use hearken::speech::{
        fakes::{FakeRegistry, FakeVoice},
        Speech, VoiceFeatures,
    };
    let reader = FakeVoice::new("NVDA", 103, VoiceFeatures::BRAILLING);
    let events = FakeVoice::new("SAPI", 97, VoiceFeatures::ADJUSTABLE);
    let registry = FakeRegistry::new(vec![reader.clone(), events.clone()]);
    let mut h = Game::new(World::default(), Title::default());
    h.app.ctx.speech = Box::new(Speech::with_registry(Box::new(registry), None));
    h.app.ctx.settings.speech.braille_only = true;
    h.app.ctx.apply_speech_settings();
    h.app.ctx.settings.display.enabled = false;
    itinerary(&mut h, &CITIES, false, 1, 0, true);
    itinerary(&mut h, &CITIES, false, 1, 0, true);
    let cells = reader.brailled().join(" ");
    for expected in [
        "Polar Intelligence Pilot",
        "On the garden gate",
        "Space takes off",
        "Light both outer stars",
        "Where should the cake lift stop",
        "Nell's jetty",
        "Answer twice",
        "Dilorom's paper theatre",
        "Fran at Signal Hill",
        "Kai's tape. Two deck knocks, The station rhythm, Two deck knocks",
        "Home for Christmas",
        "World tour complete",
        "12 deliveries",
        "D-shaped hole",
        "The twins on Lord Howe have opened a cake stall",
        "Postmark. Two taps, then one",
        "Both are ready",
        "The neighbours sing Grandpa's question",
    ] {
        assert!(
            cells.contains(expected),
            "Missing braille output for {expected}"
        );
    }
    assert_eq!(reader.spoken(), vec![]);
    assert!(events.spoken().is_empty());
    reader.set_fail_braille(true);
    h.press(Down);
    assert!(
        !reader.spoken().is_empty(),
        "a failed display must fall back to speech"
    );
}

#[test]
fn all_five_stops_reload_and_the_latest_tape_replaces_the_old_one() {
    use santas_world_tour::crossing::{Echo, Tone::*};
    let mut h = Game::new(World::default(), Title::default());
    h.app.ctx.game.book.album.runners = true;
    let mut route = CITIES.to_vec();
    route.insert(8, City::Reykjavik);
    itinerary(&mut h, &route, true, 1, 0, true);
    let echoes = h.app.ctx.game.book.run.echoes.clone();
    assert_eq!(
        echoes,
        [
            Echo::Sound(Knock),
            Echo::Sound(Horse),
            Echo::Sound(Hearth),
            Echo::Sound(Rails),
            Echo::Song([Knock, Rails, Knock])
        ]
    );
    assert_eq!(h.app.ctx.game.book.album.echoes, echoes);
    // The last leaf is the player's actual recording. From the title it
    // should be possible to play it and then turn back to Fran's duet.
    for key in [Down, Return, S] {
        crate::support::key(&mut h, key);
    }
    for _ in 0..12 {
        if h.app.top_lines().join(" ").contains("Sounds to take home.") {
            break;
        }
        h.press(Down);
    }
    assert!(h.app.top_lines().join(" ").contains("Sounds to take home."));
    h.press(Return);
    for _ in 1..echoes.len() {
        h.press(Right);
    }
    assert!(h.app.top_lines().join(" ").contains("Kai's tape"));
    for (heading, keys) in [
        ("Kai's tape", &["knock", "rhythm", "knock"][..]),
        ("Signal Hill", &["rhythm", "fiddle"][..]),
    ] {
        h.clear();
        h.press(V);
        h.frame(3.4);
        let played = h.played();
        let notes: Vec<_> = played
            .iter()
            .map(String::as_str)
            .filter(|s| keys.contains(s))
            .collect();
        assert_eq!(notes, keys, "{heading}");
        h.press(Left);
    }
    h.press(Escape);
    h.press(Up);
    itinerary(&mut h, &route, false, 1, 0, true);
    assert_eq!(h.app.ctx.game.book.album.echoes, echoes);
    itinerary(&mut h, &route, false, 0, 1, true);
    let b = &h.app.ctx.game.book;
    assert_eq!(
        b.run.echoes,
        [
            Echo::Sound(Whistle),
            Echo::Sound(Bird),
            Echo::Sound(Harbour),
            Echo::Sound(Fiddle),
            Echo::Song([Fiddle, Whistle, Fiddle])
        ]
    );
    assert_eq!(b.album.echoes.len(), 9);
    assert!(!b.album.echoes.contains(&echoes[4]));
}

#[test]
fn detours_rejoin_every_route_with_correct_utc_and_distance() {
    let mut routes = vec![];
    paths(vec![City::Auckland], false, &mut routes);
    for (index, mut route) in routes.into_iter().enumerate() {
        let mut h = Game::new(World::default(), Title::default());
        if route.contains(&City::Nairobi) {
            use santas_world_tour::crossing::Site::{Lagoon, Polar};
            plan_trip(&mut h, &route, false, index % 2, 0, &[Lagoon, Polar]);
            assert_eq!(h.app.ctx.game.book.run.echoes.len(), 2);
            continue;
        }
        itinerary(&mut h, &route, false, index % 2, 0, true);
        assert_eq!(h.app.ctx.game.book.run.echoes.len(), 4);
        let i = route.iter().position(|c| *c == City::London).unwrap() + 1;
        route.insert(i, City::Reykjavik);
        itinerary(&mut h, &route, false, 1 - index % 2, 1, true);
        assert_eq!(h.app.ctx.game.book.run.echoes.len(), 5);
    }
}
#[test]
fn a_late_first_stop_still_has_real_material_to_play_with() {
    use santas_world_tour::crossing::{Echo::*, Site::*, Tone::*};
    let mut h = Game::new(World::default(), Title::default());
    plan_trip(&mut h, &CITIES, false, 1, 0, &[Studio]);
    assert_eq!(h.app.ctx.game.book.run.echoes, [Song([Bell, Water, Bell])]);
    plan_trip(&mut h, &CITIES, false, 0, 1, &[Theatre, Studio]);
    assert_eq!(
        h.app.ctx.game.book.run.echoes,
        [Sound(Bird), Song([Bell, Bird, Bell])]
    );
    plan_trip(&mut h, &CITIES, false, 1, 0, &[Theatre]);
    let r = &h.app.ctx.game.book.run;
    assert_eq!(r.echoes, [Sound(Horse)]);
    let home = r.finale(&h.app.ctx);
    assert!(home.contains("Paper hoofbeats") && !home.contains("Kai's tape"));
}
#[path = "tour/home.rs"]
mod home;
#[path = "tour/season.rs"]
mod season;
#[path = "tour/workshop.rs"]
mod workshop;

#[path = "tour/errands.rs"]
mod errands;
#[path = "tour/press.rs"]
mod press;

#[test]
fn nairobi_handoff_request_repeats_after_interrupt_and_continue() {
    let mut book = Book::default();
    book.start(false);
    book.run.at = City::Nairobi;
    book.run.target = City::Nairobi;
    book.run.visited.push(City::Nairobi);
    book.run.change(Page::DeliveryFinish);
    let mut h = Game::new(World::default(), Install(serde_json::to_vec(&book).unwrap()));
    h.frame(0.);
    crate::support::key(&mut h, Return);
    let request = "She needs somewhere dry to set the tray down";
    assert!(h.app.top_lines().join(" ").contains(request));
    choose(&mut h, 0);
    assert_eq!(h.phase(), Some("delivery_finish"));
    assert!(h.app.top_lines().join(" ").contains("The dry edge along the landing is clear"));
    h.press(F2);
    h.clear();
    h.press(R);
    assert!(h.spoken().join(" ").contains(request));
    reload(&mut h);
    h.clear();
    h.press(V);
    assert!(h.spoken().join(" ").contains(request));
    choose(&mut h, 1);
    assert_eq!(h.phase(), Some("thanks"));
    assert!(h.app.top_lines().join(" ").contains("Auntie can put both hands round the pot"));
}
