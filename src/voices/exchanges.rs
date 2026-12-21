//! Short Santa replies share the offline story-cast mixer.
use super::{story, Cast};
use crate::{City, Ctx, Page, Ride, Run};
use hearken::{
    audio::{Bus, Start},
    EventPriority, Line, Sound,
};

pub(crate) struct Exchange {
    key: &'static str,
    words: &'static str,
}

fn after_prelude(run: &Run) -> bool {
    matches!(run.page, Page::Welcome | Page::SantaMoment) || run.quay_clearance()
}

fn at(r: &Run) -> Option<Exchange> {
    use City::*;
    let (key, words) = match r.page {
        Page::Welcome if r.seed == 1 => ("opening", "Summer in my boots, snow still on my coat. Right, Pip. Show me what the elves built."),
        Page::Pack if r.at == Auckland => ("brakes", "She taught me how to use the brakes, Pip. She remembers every time I didn't."),
        Page::Road if r.chapter && r.at == Auckland && r.desk.is_some() => ("brakes", "She taught me how to use the brakes, Pip. She remembers every time I didn't."),
        Page::Runway if r.quay_clearance() && !r.returning() => ("gate", "Good bell, Maia. I was so busy listening for it, I nearly missed your grandpa laughing."),
        Page::Flight if r.at == Auckland && r.target == Sydney =>
            ("tasman", "Look at the water, Pip. All these years and I still go quiet when the wheels come up."),
        Page::Runway if matches!(r.at, Tokyo | Manila) && r.target == Istanbul =>
            ("north", "I used to wave at every lit window. Terrible habit when both hands belong on the handlebars."),
        Page::Runway if matches!(r.at, Tokyo | Manila) && r.target == Nairobi =>
            ("south", "Summer on both sides of the ocean. You might've told me to pack another shirt."),
        Page::SantaMoment if r.at == Montreal =>
            ("montreal", "Keep the hat close, Pip. A referee has to look like he knows what he's doing."),
        Page::Approach if r.target == Honolulu =>
            ("honolulu", "I used to count the stops, Pip. I'm starting to remember the people at them."),
        _ => return None,
    };
    Some(Exchange { key, words })
}

pub(crate) fn caption(ctx: &Ctx<Ride>) -> Option<String> {
    let exchange = at(&ctx.game.book.run)?;
    Some(format!("{}. {}", ctx.tr("Santa"), ctx.tr(exchange.words)))
}

fn prepare(ctx: &mut Ctx<Ride>, following: String) -> Option<(String, story::Reading)> {
    if !ctx.translator.is_english() || !super::allow_recorded_reading(ctx) {
        return None;
    }
    let exchange = at(&ctx.game.book.run)?;
    let path = format!("performances/exchanges/{}", exchange.key);
    let wave = ctx.game.story_clips.as_mut()?.load(&path)?;
    let seconds = story::valid_wave(&wave)?;
    if seconds > 12. {
        return None;
    }
    Some((
        format!("Santa. {}", exchange.words),
        story::Reading {
            file: exchange.key,
            wave,
            seconds,
            following,
        },
    ))
}

pub(super) fn begin(ctx: &mut Ctx<Ride>) -> bool {
    if !ctx.has_commentary() || after_prelude(&ctx.game.book.run) {
        return false;
    }
    let r = &ctx.game.book.run;
    let following = [
        r.heading(ctx),
        r.message(ctx),
        r.focus(ctx),
        r.instruction(ctx),
        crate::book::save_status(ctx).unwrap_or_default(),
    ]
    .join(" ");
    let Some((caption, reading)) = prepare(ctx, following) else {
        return false;
    };
    ctx.game.story_reading = Some(reading);
    ctx.commentate(Line::new(story::ROLE, caption).priority(EventPriority::Critical));
    true
}

impl Cast {
    pub(super) fn play_reading(
        &mut self,
        ctx: &mut Ctx<Ride>,
        text: String,
        reading: story::Reading,
    ) {
        use hearken::Commentary;
        self.stop(ctx);
        let sound = ctx
            .audio
            .play_clip(reading.file, reading.wave, Bus::VOICE, Start::ONCE);
        if sound == Sound::NONE {
            ctx.say([text, reading.following].join(" "));
        } else {
            ctx.hold_duck(reading.seconds);
            self.performance = Some(sound);
            self.story_followup = Some(reading.following);
            ctx.transcribe(text);
        }
    }

    pub(super) fn exchange_after(&mut self, ctx: &mut Ctx<Ride>, prompt: String) {
        if after_prelude(&ctx.game.book.run) {
            if let Some((text, reading)) = prepare(ctx, prompt.clone()) {
                self.play_reading(ctx, text, reading);
                return;
            }
        }
        ctx.say_queued(prompt);
    }
}
