//! Authored Pip dialogue, separate from the main reader's interface.
use super::{ai, Cast};
use crate::{Ctx, Page, Ride};
use hearken::{Commentary, EventPriority, Line, NoCategory};

fn dialogue(page: Page, text: &str) -> Option<(&str, &str)> {
    match page {
        Page::Flight => text.strip_prefix("Pip. ").map(|words| ("", words)),
        Page::End => text
            .split_once(" Pip reporting. Every parcel accounted for,")
            .map(|(before, _)| (before, &text[before.len() + 1..])),
        _ => None,
    }
}

pub(super) type Brief = (Line<NoCategory>, String);

pub(super) fn announce(ctx: &mut Ctx<Ride>) -> bool {
    let r = &ctx.game.book.run;
    if !matches!(r.page, Page::Flight | Page::End)
        || !ai(ctx)
        || ctx.audio.backend_name() == "silent"
    {
        return false;
    }
    let message = r.message(ctx);
    let Some((before, words)) = dialogue(r.page, &message) else {
        return false;
    };
    let heading = if r.page == Page::Flight {
        r.heading(ctx)
    } else {
        String::new()
    };
    let following = [
        heading,
        r.focus(ctx),
        r.instruction(ctx),
        crate::book::save_status(ctx).unwrap_or_default(),
    ]
    .into_iter()
    .filter(|text| !text.is_empty())
    .collect::<Vec<_>>()
    .join(" ");
    if !before.is_empty() {
        ctx.say_queued(before);
    }
    ctx.game.pip_followup = Some(following);
    ctx.commentate(Line::new("pip", words).priority(EventPriority::Critical));
    true
}

impl Cast {
    // A leg can begin while the main reader is finishing a status line.
    // Wait for the reader without holding up travel or input.
    pub(super) fn speak_pending_pip(&mut self, ctx: &mut Ctx<Ride>) {
        if self.pending_pip.is_none() || ctx.speech_busy() {
            return;
        }
        if let Some((line, following)) = self.pending_pip.take() {
            self.speak(ctx, line);
            self.story_followup = Some(following);
        }
    }
}

#[cfg(all(test, feature = "kokoro"))]
mod tests {
    use super::super::*;
    #[test]
    fn pip_cache_tracks_words_voice_and_speed() {
        let script: Vec<(String, String)> =
            serde_json::from_str(include_str!("../../pip/script.json")).unwrap();
        assert_eq!(fixed_lines(), script);
        let mut voice = VoiceSettings::default();
        for (_, words) in &script {
            assert!(wav_seconds(cached(&voice, words).unwrap()).unwrap() > 0.);
        }
        let first = &script[0].1;
        assert!(!first.contains("Enter"));
        assert!(cached(&voice, &format!("{first} Enter continues.")).is_none());
        voice.rate = 1.1;
        assert!(cached(&voice, first).is_none());
        voice.rate = 1.;
        voice.speakers.insert("pip".into(), "bm_lewis".into());
        assert!(cached(&voice, first).is_none());
        voice.speakers.clear();
        voice.mode = VoiceMode::ScreenReader;
        assert!(cached(&voice, first).is_none());
    }

    #[test]
    fn prompt_follows_the_actual_voice_and_respects_rebinding_and_stop() {
        use crate::{Control, Title};
        use hearken::{Chord, Headless, Key::*};
        let mut h = Headless::<Ride>::new(World::default(), Title::default());
        h.app.ctx.set_commentary(Box::new(Cast {
            pip: None,
            station: Default::default(),
            prompt: None,
            pending_pip: None,
            story_followup: None,
            performance: None,
        }));
        h.clear();
        h.press(Return);
        let voice = h.sounds.channel_of("pip").unwrap();
        h.frame(0.03);
        assert!(h.spoken().is_empty());
        assert!(h
            .app
            .visual_scene()
            .lines
            .join(" ")
            .contains("Enter continues"));
        h.app
            .ctx
            .bindings
            .set_chord(Control::Choose, Chord::plain(N));
        h.sounds.finish(voice);
        h.frame(0.03); // audio pool reaps finished sounds
        h.frame(0.03); // commentary sees completion
        assert_eq!(h.spoken(), ["N continues."]);
        assert!(!h.speech.borrow().entries()[0].interrupt);
        h.clear();
        h.press(N);
        assert!(h.app.ctx.commentary_speaking());
        h.press(F2);
        h.frame(20.);
        assert!(!h.app.ctx.commentary_speaking());
        assert!(!h.spoken().join(" ").contains("continues"));
        h.press(R);
        assert!(h.spoken().join(" ").contains("N continues."));
    }

    #[test]
    fn a_workshop_hint_cannot_release_a_covered_intro_prompt() {
        use hearken::{Headless, Key::*};
        let mut h = Headless::<Ride>::new(World::default(), crate::Title::default());
        h.app.ctx.set_commentary(Box::new(Cast {
            pip: None,
            station: Default::default(),
            prompt: None,
            pending_pip: None,
            story_followup: None,
            performance: None,
        }));
        for k in [Return, J, Space, Space, Return] {
            h.press(k)
        }
        assert_eq!(h.phase(), Some("adventure"));
        assert_eq!(h.app.ctx.game.book.run.page, Page::Welcome);
        h.clear();
        h.press(V);
        assert!(h.app.ctx.commentary_speaking());
        let channel = h.sounds.channel_of("pip").unwrap();
        h.sounds.finish(channel);
        h.frame(0.04);
        h.frame(0.04);
        assert!(h.spoken().is_empty());
        h.press(V);
        h.press(F2);
        assert!(!h.app.ctx.commentary_speaking());
        h.press(V);
        h.press(Escape);
        assert!(!h.app.ctx.commentary_speaking());
        assert_eq!(h.phase(), Some("cities"));
    }
    #[test]
    fn southern_flight_dialogue_uses_pip_without_the_reader_instruction() {
        use crate::City::*;
        use hearken::{voice::FakeVoice, Headless};
        for (from, to) in [
            (Manila, Nairobi),
            (Nairobi, CapeTown),
            (CapeTown, Rio),
            (Rio, BuenosAires),
        ] {
            let mut h = Headless::<Ride>::new(World::default(), crate::Title::default());
            let ctx = &mut h.app.ctx;
            ctx.game.book.run.at = from;
            ctx.game.book.run.target = to;
            ctx.game.book.run.page = Page::Flight;
            ctx.settings.game.quiet_pip = true;
            let (voice, log) = FakeVoice::new();
            ctx.set_commentary(Box::new(voice));
            assert!(introduce(ctx));
            let words = to.airspace(from).strip_prefix("Pip. ").unwrap();
            assert_eq!(log.texts(), [words]);
            assert!(ctx
                .game
                .pip_followup
                .take()
                .unwrap()
                .contains("Enter skips travel"));
            assert!(ctx.game.book.run.message(ctx).starts_with("Pip. "));
        }
    }

    #[test]
    fn reader_only_and_unlabelled_text_are_not_sent_to_pip() {
        use hearken::{voice::FakeVoice, Headless};
        let mut h = Headless::<Ride>::new(World::default(), crate::Title::default());
        let ctx = &mut h.app.ctx;
        let (voice, log) = FakeVoice::new();
        ctx.set_commentary(Box::new(voice));
        ctx.game.book.run.page = Page::Flight;
        ctx.game.book.run.target = crate::City::Sydney;
        assert!(!super::announce(ctx));
        ctx.game.book.run.target = crate::City::Nairobi;
        for mode in [VoiceMode::ScreenReader, VoiceMode::Off] {
            ctx.settings.game.voice.mode = mode;
            assert!(!super::announce(ctx));
        }
        ctx.settings.game.voice.mode = VoiceMode::Ai;
        ctx.settings.speech.braille_only = true;
        assert!(!super::announce(ctx));
        assert!(log.texts().is_empty());
        assert!(ctx.game.book.run.message(ctx).starts_with("Pip. "));
    }

    #[test]
    fn the_legacy_ending_keeps_its_summary_on_the_reader() {
        use hearken::{voice::FakeVoice, Headless};
        let mut h = Headless::<Ride>::new(World::default(), crate::Title::default());
        h.clear();
        let ctx = &mut h.app.ctx;
        let (voice, log) = FakeVoice::new();
        ctx.set_commentary(Box::new(voice));
        ctx.game.book.run.page = Page::End;
        assert!(super::announce(ctx));
        assert_eq!(log.texts(), ["Pip reporting. Every parcel accounted for, and a new axle on order. Merry Christmas, Santa."]);
        assert!(h.spoken().join(" ").contains("0 deliveries, 0 kilometres."));
        assert!(!h.spoken().join(" ").contains("Pip reporting"));
    }

    #[test]
    fn a_stopped_flight_drops_its_pending_dialogue_and_controls() {
        use hearken::Headless;
        let mut h = Headless::<Ride>::new(World::default(), crate::Title::default());
        let ctx = &mut h.app.ctx;
        ctx.game.book.run.page = Page::Flight;
        ctx.game.book.run.target = crate::City::Nairobi;
        ctx.set_commentary(Box::new(Cast {
            pip: None,
            station: Default::default(),
            prompt: None,
            pending_pip: None,
            story_followup: None,
            performance: None,
        }));
        ctx.stop_speech();
        assert!(super::announce(ctx));
        assert!(ctx.commentary_speaking());
        ctx.pause_event_speech();
        ctx.resume_event_speech();
        assert!(!ctx.commentary_speaking());
        h.clear();
        h.frame(10.);
        assert!(h.spoken().is_empty());
        assert!(super::announce(&mut h.app.ctx));
        h.frame(0.03);
        assert!(h.spoken().join(" ").contains("West past the Indian Ocean"));
        assert!(h.spoken().join(" ").contains("Enter skips travel"));
    }
}
