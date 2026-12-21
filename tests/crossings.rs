//! End-to-end inputs including real pre-chart snapshots captured at ac7c447.
mod support;

use santas_world_tour::{
    crossing::{Echo, Site, Tone},
    geography::{clock, date},
    Book, City, Control, Page, Ride, Title, World,
};
use hearken::{
    Bus, Chord, ControllerButton as Pad, Ctx, Headless, InputEvent,
    Key::{self, *},
    PadChord, State,
};

type Game = Headless<Ride>;
struct Install(Vec<u8>);
impl State<Ride> for Install {
    fn name(&self) -> &'static str {
        "fixture"
    }
    fn help(&self, _: &Ctx<Ride>) -> String {
        String::new()
    }
    fn enter(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.vault.write("ride.json", &self.0).unwrap();
        ctx.reset_to(Title::default());
    }
}
fn load(data: Vec<u8>) -> Game {
    let mut h = Game::new(World::default(), Install(data));
    h.frame(0.);
    crate::support::key(&mut h, Return);
    h
}
fn keys(h: &mut Game, steps: &[Key]) {
    for &k in steps {
        crate::support::key(h, k);
    }
}
fn pad(h: &mut Game, steps: &[Pad]) {
    for &button in steps {
        crate::support::button(h, button);
        h.send(InputEvent::button_up(button));
    }
}
fn run(h: &Game) -> &santas_world_tour::Run {
    &h.app.ctx.game.book.run
}

fn runway() -> Game {
    let mut h = Game::new(World::default(), Title::default());
    keys(
        &mut h,
        &[
            Return, Return, Return, Return, Right, Return, Return, Return, Right, Return, Left,
            Return,
        ],
    );
    assert_eq!(h.phase(), Some("delivery_finish"));
    keys(&mut h, &[Return]);
    h.frame(7.);
    assert_eq!(h.phase(), Some("route"));
    h.clear();
    h.press(S);
    let status = h.spoken().join(" ");
    crate::support::key(&mut h, Return);
    assert_eq!(h.phase(), Some("runway"));
    let plan = run(&h).plan(City::Sydney, None);
    assert!(status.contains(&format!("{} kilometres", plan.km)));
    assert!(status.contains(&clock(City::Sydney.local(run(&h).utc + plan.minutes))));
    h
}

#[test]
fn old_saves_keep_existing_airborne_schedule_and_can_opt_in_before_takeoff() {
    let samples: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/ac7c447.json")).unwrap();
    assert_eq!(samples.len(), 8);
    for sample in samples {
        let mut h = load(serde_json::to_vec(&sample).unwrap());
        assert!(!h.app.ctx.game.save_failed);
        let before = run(&h).page;
        let offered = matches!(before, Page::Route | Page::Runway);
        if before == Page::Route {
            crate::support::key(&mut h, Return);
        }
        let (km, when) = if offered {
            assert!(run(&h).chart.report(City::Sydney).is_some());
            h.press(Right);
            (
                run(&h).flight_km(),
                run(&h).utc + run(&h).flight_minutes(City::Sydney),
            )
        } else {
            assert!(run(&h).chart.report(City::Sydney).is_none());
            (
                City::Auckland.km(City::Sydney),
                468 + City::Auckland.minutes_to(City::Sydney),
            )
        };
        let mut visited = false;
        for _ in 0..18 {
            match run(&h).page {
                Page::Runway | Page::Approach => h.press(Space),
                Page::Encounter => {
                    visited = true;
                    h.press(Space);
                }
                Page::Lift | Page::Landing => h.frame(12.),
                Page::Postcard => break,
                _ => crate::support::key(&mut h, Return),
            }
        }
        assert_eq!(h.phase(), Some("postcard"), "{before:?}");
        assert_eq!(visited, offered);
        assert!(run(&h).echoes.is_empty());
        assert_eq!(run(&h).utc, when);
        assert_eq!(run(&h).kilometres, km);
        assert_eq!(run(&h).calls.len(), 1);
    }
}

#[test]
fn preview_skip_auto_and_reloads_agree_and_hold_the_clock() {
    let mut results = vec![];
    for timed in [false, true] {
        let mut h = runway();
        let direct = run(&h).flight_km();
        h.press(Right);
        let plan = run(&h).plan(City::Sydney, Some(Site::Lagoon));
        assert!(plan.km > direct);
        let eta = run(&h).utc + plan.minutes;
        let local = City::Sydney.local(eta);
        let forecast = run(&h).chart.report(City::Sydney);
        let preview = run(&h).focus(&h.app.ctx);
        assert!(
            preview.contains("Lord Howe")
                && preview.contains(&clock(local))
                && preview.contains(&date(local).to_string())
        );
        h.frame(300.);
        let data = h.app.ctx.vault.read("ride.json").trusted().unwrap();
        h = load(data);
        assert_eq!(run(&h).focus(&h.app.ctx), preview);
        h.press(Space);
        h.frame(8.);
        for next in ["radio", "encounter"] {
            if timed {
                h.frame(92.);
            } else {
                crate::support::key(&mut h, Return);
            }
            assert_eq!(h.phase(), Some(next));
            if next == "radio" {
                keys(&mut h, &[Return, Return]);
            }
        }
        let then = run(&h).time();
        assert!(preview.contains(&clock(Site::Lagoon.local(then))));
        crate::support::key(&mut h, Return);
        let saved = h.app.ctx.game.book.clone();
        keys(&mut h, &[R, F1, F2, S, J, Down, Escape, Escape]);
        h.frame(48.);
        assert_eq!(saved, h.app.ctx.game.book);
        let data = h.app.ctx.vault.read("ride.json").trusted().unwrap();
        h = load(data);
        assert_eq!(saved, h.app.ctx.game.book);
        crate::support::key(&mut h, Return);
        assert!(h.app.top_lines().join(" ").contains("Answer twice"));
        keys(&mut h, &[Right, Return]);
        assert_eq!(h.phase(), Some("souvenir"));
        assert_eq!(run(&h).echoes, [Echo::Sound(Tone::Knock)]);
        h.frame(120.);
        assert_eq!(run(&h).time(), then);
        crate::support::key(&mut h, Return);
        assert_eq!(run(&h).time(), then);
        if timed {
            h.frame(100.);
        } else {
            crate::support::key(&mut h, Return);
        }
        assert_eq!(run(&h).time(), eta);
        h.press(Space);
        if timed {
            h.frame(8.);
        } else {
            crate::support::key(&mut h, Return);
        }
        assert_eq!(h.phase(), Some("postcard"));
        assert_eq!(run(&h).chart.report(City::Sydney), forecast);
        assert_eq!(run(&h).kilometres, plan.km);
        assert!(run(&h).local_text(&h.app.ctx).contains(&clock(local)));
        results.push(h.app.ctx.game.book.clone());
    }
    assert_eq!(results[0], results[1]);
}

#[test]
fn remapped_pad_and_keyboard_can_fly_solve_and_leave_while_muted() {
    let mut h = runway();
    h.app.ctx.audio.set_bus_volume(Bus::MASTER, 0.);
    h.app.ctx.settings.audio.set_volume(Bus::MASTER, 0);
    h.app.ctx.settings.display.reduced_motion = true;
    h.app.ctx.bindings.set_chord(Control::Next, Chord::plain(N));
    h.app.ctx.bindings.set_chord(Control::Fly, Chord::plain(F));
    keys(&mut h, &[Right, Space]);
    assert_eq!(h.phase(), Some("runway"));
    assert_eq!(run(&h).cursor, 0);
    h.press(N);
    let text = h.app.top_lines().join(" ");
    assert!(
        text.contains("F takes off") && text.contains("N compare"),
        "{text}"
    );
    h.connect_pad();
    h.app
        .ctx
        .bindings
        .set_pad_chord(Control::Fly, PadChord::plain(Pad::LeftTrigger));
    assert_eq!(
        h.app.ctx.bindings.pad_action_for(Pad::LeftTrigger, false),
        Some(Control::Fly)
    );
    pad(&mut h, &[Pad::X]);
    assert_eq!(h.phase(), Some("runway"));
    pad(&mut h, &[Pad::LeftTrigger]);
    h.frame(8.);
    pad(&mut h, &[Pad::A, Pad::A, Pad::A, Pad::A]);
    assert_eq!(h.phase(), Some("encounter"));
    let frozen = h.app.visual_scene().shapes;
    h.frame(46.);
    assert_eq!(frozen, h.app.visual_scene().shapes);
    let data = h.app.ctx.vault.read("ride.json").trusted().unwrap();
    pad(&mut h, &[Pad::DPadRight, Pad::A]);
    assert!(h.app.top_lines().join(" ").contains("One long whistle"));
    h.clear();
    pad(&mut h, &[Pad::RightTrigger]);
    assert!(h.spoken().join(" ").contains("One long whistle"));
    pad(&mut h, &[Pad::A]);
    assert_eq!(h.phase(), Some("souvenir"));
    assert_eq!(run(&h).echoes, [Echo::Sound(Tone::Whistle)]);
    let mut leave = load(data);
    leave
        .app
        .ctx
        .bindings
        .set_chord(Control::Fly, Chord::plain(F));
    keys(&mut leave, &[Return, F, Return]);
    assert_eq!(leave.phase(), Some("approach"));
    assert!(leave.app.ctx.game.book.album.echoes.is_empty());
}

#[test]
fn mismatched_scene_never_overwrites_a_save() {
    let mut h = runway();
    keys(&mut h, &[Right, Space]);
    h.frame(8.);
    keys(&mut h, &[Return, Return, Return, Return]);
    let mut book: Book = h.app.ctx.game.book.clone();
    book.run.chart.activity = Some(santas_world_tour::crossing::Activity::Tape { notes: vec![] });
    let data = serde_json::to_vec(&book).unwrap();
    let mut h = load(data.clone());
    assert!(h.app.ctx.game.save_failed);
    assert_eq!(data, h.app.ctx.vault.read("ride.json").trusted().unwrap());
}
#[test]
fn detours_translate_the_place_action_and_reordered_fields() {
    let mut h = runway();
    let dir = h.app.ctx.paths.data_dir.join("lang");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("es.po"),
        r#"msgid ""
msgstr ""
"Language: es\n"
"X-Language-Name: Spanish\n"
"X-Language-Autonym: Español\n"

msgid "Lord Howe Island"
msgstr "Isla de Lord Howe"

msgid "{left} and {right} compare direct and via {site}. {fly} takes off."
msgstr "{fly} despega. Compara el vuelo directo y el desvío por {site} con {left} y {right}."

msgid "Tap the rail"
msgstr "Golpea la barandilla"

msgid "Two deck knocks"
msgstr "Dos golpes en cubierta"

msgid "{reply} In the journal. {sound}."
msgstr "En el diario. {sound}. {reply}"
"#,
    )
    .unwrap();
    h.app.ctx.set_language("es");
    h.frame(0.);
    h.clear();
    h.press(R);
    for text in [h.spoken().join(" "), h.app.visual_scene().lines.join(" ")] {
        assert!(text.contains("desvío por Isla de Lord Howe con"), "{text}");
    }
    keys(&mut h, &[Right, Space]);
    h.frame(8.);
    keys(&mut h, &[Return, Return, Return, Return]);
    assert!(h.spoken().join(" ").contains("Golpea la barandilla"));
    keys(&mut h, &[Return, Right, Return]);
    for text in [h.spoken().join(" "), h.app.visual_scene().lines.join(" ")] {
        assert!(
            text.contains("En el diario. Dos golpes en cubierta."),
            "{text}"
        );
    }
}

#[test]
fn memories_follow_the_choice_and_replay_without_repeating_the_reward() {
    for (signal, count, key, words) in [
        (0, 1, "knock", "Two knocks"),
        (1, 0, "whistle", "One long whistle"),
    ] {
        let mut h = runway();
        keys(&mut h, &[Right, Space]);
        h.frame(8.);
        keys(&mut h, &[Return, Right, Return, Return, Return]);
        if signal > 0 {
            h.press(Right);
        }
        h.clear();
        keys(&mut h, &[Return, V]);
        assert!(h.spoken().join(" ").contains(words));
        assert!(h.played().iter().any(|id| id == key));
        h.press(F2);
        if count > 0 {
            h.press(Right);
        }
        h.clear();
        crate::support::key(&mut h, Return);
        assert_eq!(h.played().iter().filter(|id| *id == key).count(), 1);
        assert!(h.played().iter().any(|id| id == "find"));
        let before = h.app.ctx.game.book.clone();
        h.clear();
        keys(&mut h, &[V, J, V, R, Escape, R]);
        assert_eq!(h.played().iter().filter(|id| *id == key).count(), 2);
        assert!(!h.played().iter().any(|id| id == "find"));
        assert_eq!(h.app.ctx.game.book, before);
    }
}
#[test]
fn night_current_shelter_and_high_flight_follow_the_saved_sky() {
    use santas_world_tour::{crossing::Chart, radio::Kit, weather::Sky};
    let mut h = Game::new(World::default(), Title::default());
    h.frame(0.);
    let ctx = &mut h.app.ctx;
    ctx.game.book.start(false);
    let r = &mut ctx.game.book.run;
    r.change(Page::Runway);
    r.utc = 468;
    r.kit = Kit::Aerial;
    r.seed = 3;
    Chart::prepare(ctx);
    let r = &mut ctx.game.book.run;
    let city = City::Sydney;
    let side = Some(Site::Lagoon);
    let base = r.at.minutes_to(city);
    assert_eq!(r.chart.report(city).unwrap().conditions.sky, Sky::Clear);
    assert_eq!(r.plan(city, None).minutes, base - 10);
    r.utc = 23 * 60; // local noon in Auckland on the next day
    assert_eq!(r.plan(city, None).minutes, base - 4);
    assert!(r.plan(city, side).minutes > r.plan(city, None).minutes);
    r.seed = 2;
    r.aurora = true;
    r.chart = Chart::default();
    Chart::prepare(ctx);
    let r = &ctx.game.book.run;
    assert_eq!(r.chart.report(city).unwrap().conditions.sky, Sky::Rain);
    assert!(r.plan(city, side).minutes < r.plan(city, None).minutes);
    let raw = serde_json::to_vec(&ctx.game.book).unwrap();
    for sheltered in [false, true] {
        let mut g = load(raw.clone());
        if sheltered {
            g.press(Right);
        }
        g.press(Space);
        g.frame(8.);
        keys(&mut g, &[Return, Return, Return]);
        g.frame(0.3);
        assert_eq!(g.phase(), Some("flight"));
        let raining = |h: &Game| {
            h.sounds
                .channel_of("rain")
                .is_some_and(|id| h.sounds.is_playing(id))
        };
        assert_eq!(raining(&g), !sheltered);
        let forecast = run(&g).flight_minutes(city);
        g.press(A);
        g.frame(0.2);
        assert!(!raining(&g));
        assert_eq!(run(&g).flight_minutes(city), forecast);
    }
}

#[test]
fn each_real_waypoint_is_beyond_the_call_and_has_a_local_clock() {
    use santas_world_tour::geography::WEATHER_CITIES;
    assert_eq!(clock(Site::Station.local(24 * 60)), "20:30");
    assert_eq!(date(Site::Station.local(24 * 60)), 24);
    assert_eq!(clock(Site::Lagoon.local(24 * 60)), "11:00");
    assert_eq!(date(Site::Lagoon.local(24 * 60)), 25);
    let mut count = 0;
    for a in WEATHER_CITIES {
        for b in WEATHER_CITIES {
            let Some(site) = Site::between(a, b) else {
                continue;
            };
            let (first, last) = site.legs(a, b);
            assert!(
                first > 0 && last > 0 && first + last >= a.km(b),
                "{a:?} via {site:?} to {b:?}"
            );
            let utc_noon = 720 - site.position().2;
            assert!(site.daylit(utc_noon));
            if site == Site::Polar {
                assert!(first < last);
                assert!((0..1440).all(|minute| site.daylit(minute)));
            } else {
                assert!(first > last);
                assert!(!site.daylit(utc_noon + 720));
            }
            count += 1;
        }
    }
    assert_eq!(count, 11);
}
