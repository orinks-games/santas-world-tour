//! Check the same keyboard, mixer and save paths used by the playable game.
mod support;

use santas_world_tour::{geography::WEATHER_CITIES, Book, City, Page, Ride, Title, World};
use hearken::{
    Bus, Headless,
    Key::{self, *},
};

type Game = Headless<Ride>;

fn press(h: &mut Game, sequence: &[Key]) {
    for &key in sequence {
        crate::support::key(h, key);
    }
}

fn road() -> Game {
    let mut h = Game::new(support::legacy_chapter(World::default()), Title::default());
    press(&mut h, &[Return; 4]);
    assert_eq!(h.phase(), Some("road"));
    h
}

fn count(h: &Game, key: &str) -> usize {
    h.played().iter().filter(|id| *id == key).count()
}

fn flight() -> Game {
    let mut h = road();
    press(&mut h, &[Return, Return, Right, Return, Left, Return]);
    h.frame(7.);
    h.press(Space);
    h.frame(1.54);
    assert!(h.app.top_lines().join(" ").contains("left then right"));
    let [left, right] = h.app.ctx.game.book.run.runners();
    assert!(left > 0. && right == 0.);
    crate::support::key(&mut h, Return);
    assert_eq!(h.phase(), Some("lift"));
    h.frame(6.);
    assert_eq!(h.phase(), Some("flight"));
    h
}

#[test]
fn throttle_coast_and_pass_are_separate_and_skips_fade_the_motor() {
    let mut h = road();
    assert_eq!(count(&h, "crank"), 1);
    let engine = h.sounds.channel_of("motor").unwrap();
    let mix = |h: &Game| h.sounds.last_mix(engine).unwrap();
    let start = mix(&h);
    h.frame(3.);
    let rolling = mix(&h);
    assert!(rolling.pitch > start.pitch && rolling.gain > start.gain);
    press(&mut h, &[Up, Up, Up]);
    assert!(mix(&h).pitch > rolling.pitch);
    #[cfg(feature = "recorded-motor")]
    assert_eq!(count(&h, "pull"), 1);
    h.frame(0.52);
    h.press(Down);
    assert!(mix(&h).gain < rolling.gain);
    #[cfg(feature = "recorded-motor")]
    assert_eq!(count(&h, "coast"), 1);
    h.press(Down);
    h.frame(7.4);
    assert_eq!(count(&h, "ferry"), 1);
    assert!(mix(&h).gain < rolling.gain * 0.75);
    let horn = h.sounds.channel_of("ferry").unwrap();
    crate::support::key(&mut h, Return);
    assert_eq!(h.phase(), Some("letter"));
    assert!(!h.sounds.is_playing(engine) && !h.sounds.is_playing(horn));
}

#[test]
fn centred_setting_is_saved_and_directions_are_also_available_in_words() {
    let mut h = Game::new(support::legacy_chapter(World::default()), Title::default());
    press(
        &mut h,
        &[Down, Down, Down, Return, Down, Down, Down, Return, Up],
    );
    assert!(
        h.spoken().join(" ").contains("Direction cues, stereo"),
        "{:?}",
        h.app.top_lines()
    );
    crate::support::key(&mut h, Return);
    assert!(h.app.ctx.settings.game.centred_cues);
    let saved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(h.app.ctx.paths.settings_file()).unwrap()).unwrap();
    assert_eq!(saved["game"]["centred_cues"], true);
    press(
        &mut h,
        &[Escape, Escape, Up, Up, Up, Return, Return, Return, Return],
    );
    assert_eq!(h.phase(), Some("road"));
    h.frame(11.09);
    let horn = h.sounds.channel_of("ferry").unwrap();
    assert_eq!(h.sounds.last_mix(horn).unwrap().pan, 0.);
    assert!(h
        .app
        .top_lines()
        .join(" ")
        .contains("Two low ferry whistles"));
    h.frame(6.);
    h.clear();
    h.press(S);
    assert!(h.spoken().join(" ").contains("left of the quay"));
}

#[test]
fn radio_free_flight_landing_pause_restore_and_skip_have_the_same_result() {
    let mut h = flight();
    h.frame(13.1);
    let horn = h.sounds.channel_of("ferry").unwrap();
    assert!(h.sounds.last_mix(horn).unwrap().pan > 0.);
    crate::support::key(&mut h, Return);
    assert!(!h.sounds.is_playing(horn));
    let saved_time = h.app.ctx.game.book.run.time();
    h.app.ctx.audio.set_bus_volume(Bus::MUSIC, 0.);
    h.press(Space);
    let descent = h.sounds.channel_of("descent").unwrap();
    assert_eq!(h.sounds.last_mix(descent).unwrap().gain, 0.);
    h.frame(1.53);
    assert_eq!(count(&h, "spike_up"), 3);
    assert!(h.app.top_lines().join(" ").contains("right then left"));
    let [left, right] = h.app.ctx.game.book.run.runners();
    assert!(left == 1. && right < 1.);
    let before = h.app.ctx.game.book.clone();
    h.press(Escape);
    h.frame(10.);
    assert_eq!(before, h.app.ctx.game.book);
    press(&mut h, &[Down, Down, Down, Return, Return]);
    assert_eq!(before, h.app.ctx.game.book);
    h.clear();
    h.frame(0.8);
    assert_eq!(count(&h, "spike_up"), 1);
    assert_eq!(h.app.ctx.game.book.run.runners(), [0., 0.]);
    assert!(h.app.top_lines().join(" ").contains("Wheels locked"));
    h.app.ctx.settings.display.reduced_motion = true;
    let frozen = h.app.visual_scene().shapes;
    h.frame(0.75);
    assert_eq!(h.app.visual_scene().shapes, frozen);
    assert_eq!(count(&h, "contact"), 1);
    assert!(h.app.top_lines().join(" ").contains("Touchdown"));
    let bytes = h.app.ctx.vault.read("ride.json").trusted().unwrap();
    assert_eq!(
        serde_json::from_slice::<Book>(&bytes).unwrap(),
        h.app.ctx.game.book
    );
    h.frame(2.);
    assert_eq!(count(&h, "arrival"), 1);
    assert_eq!(h.app.ctx.game.book.run.time(), saved_time);
    let mut skipped = flight();
    press(&mut skipped, &[Return, Space, Return]);
    assert_eq!(count(&skipped, "contact"), 0);
    assert_eq!(h.app.ctx.game.book, skipped.app.ctx.game.book);
}

#[test]
fn tasman_bell_can_be_answered_with_a_remapped_control_without_changing_the_trip() {
    use santas_world_tour::Control;
    use hearken::Chord;
    let mut h = flight();
    h.app.ctx.bindings.set_chord(Control::Fly, Chord::plain(K));
    let before = h.app.ctx.game.book.clone();
    h.press(F1);
    assert!(h.spoken().join(" ").contains("Ring back anytime with K."));
    h.clear();
    h.press(K);
    assert_eq!(h.app.ctx.game.book, before);
    assert!(h.spoken().join(" ").contains("A softer bell answers"));
    assert!(h.played().iter().any(|cue| cue == "doorbell"));
    press(&mut h, &[Return]);
    assert_eq!(h.phase(), Some("approach"));
}

#[test]
fn every_road_and_destination_has_a_directional_cue_with_a_text_equivalent() {
    let mut h = road();
    for page in [Page::Road, Page::Flight] {
        for city in WEATHER_CITIES {
            let mut r = h.app.ctx.game.book.run.clone();
            r.change(page);
            r.at = if page == Page::Road {
                city
            } else {
                City::London
            };
            r.target = city;
            r.elapsed = r.pass_time();
            let mark = r.landmark().unwrap();
            let words = mark.description();
            assert_eq!(r.cue_caption(), Some(words));
            assert!(
                words.contains(if mark.side() < 0. { "left" } else { "right" }),
                "{city:?} {words}"
            );
            h.app.ctx.game.book.run = r;
            h.clear();
            h.press(S);
            assert!(h.spoken().join(" ").contains(words));
        }
    }
}

#[cfg(feature = "kokoro")]
#[test]
fn automatic_arrival_waits_for_requested_pip_and_f2_releases_it() {
    use hearken::{Commentary, Ctx, Line, NoCategory};
    use std::{cell::Cell, rc::Rc};

    struct Recording(Rc<Cell<bool>>);
    impl Commentary<Ride> for Recording {
        fn speak(&mut self, _: &mut Ctx<Ride>, _: Line<NoCategory>) {
            self.0.set(true);
        }

        fn stop(&mut self, _: &mut Ctx<Ride>) {
            self.0.set(false);
        }

        fn is_speaking(&self) -> bool {
            self.0.get()
        }
    }
    for interrupt in [false, true] {
        let mut h = flight();
        let speaking = Rc::new(Cell::new(false));
        h.app
            .ctx
            .set_commentary(Box::new(Recording(speaking.clone())));
        h.app.ctx.settings.game.quiet_pip = true;
        h.press(V);
        assert!(speaking.get());
        h.frame(60.);
        assert!(speaking.get());
        assert_eq!(h.phase(), Some("flight"));
        let arrival = h.app.ctx.game.book.run.time();
        if interrupt {
            h.press(F2);
        } else {
            speaking.set(false);
        }
        h.frame(0.01);
        assert_eq!(h.phase(), Some("approach"));
        assert_eq!(h.app.ctx.game.book.run.time(), arrival);
        assert!(!speaking.get());
    }
}

#[cfg(feature = "kokoro")]
#[test]
fn explicit_pip_reading_is_repeatable_without_an_automatic_echo() {
    use hearken::voice::{FakeVoice, VoiceMode};
    let mut h = flight();
    let (voice, log) = FakeVoice::new();
    h.app.ctx.set_commentary(Box::new(voice));
    h.frame(12.);
    h.press(V);
    assert_eq!(log.texts().len(), 1);
    h.press(F2);
    h.frame(15.);
    assert_eq!(log.texts().len(), 1);
    h.app.ctx.settings.game.quiet_pip = true;
    h.press(V);
    assert_eq!(log.texts().len(), 2);
    h.app.ctx.settings.game.voice.mode = VoiceMode::Off;
    h.clear();
    h.press(V);
    assert_eq!(log.texts().len(), 2);
    assert!(h.spoken().join(" ").contains("propeller"));
}

#[cfg(feature = "kokoro")]
#[test]
fn automatic_asides_yield_to_help_and_quiet_settings() {
    use hearken::voice::{FakeVoice, VoiceMode};
    for condition in ["on", "quiet", "off", "help"] {
        let mut h = flight();
        let (voice, log) = FakeVoice::new();
        h.app.ctx.set_commentary(Box::new(voice));
        h.frame(26.);
        match condition {
            "quiet" => h.app.ctx.settings.game.quiet_pip = true,
            "off" => h.app.ctx.settings.game.voice.mode = VoiceMode::Off,
            "help" => h.press(F1),
            _ => {}
        }
        h.frame(1.);
        assert_eq!(
            log.texts().len(),
            usize::from(condition == "on"),
            "{condition}"
        );
    }
}
