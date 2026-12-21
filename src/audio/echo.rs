//! The same short, named samples at the scene, in the journal and on tape.
//! Schedule on Hearken's audio clock. The story never waits for a sample.
use super::{one, Mix};
use crate::{
    crossing::{Activity, Echo, Site, Tone},
    Page, Ride, Run,
};
use hearken::{audio::Start, Audio, Bus, Ctx, Sound};

impl Tone {
    pub(super) fn sample(self) -> (&'static str, f32) {
        use Tone::*;
        match self {
            Knock => ("knock", 0.38),
            Whistle => ("whistle", 0.205),
            Horse => ("trot", 0.32),
            Bird => ("lark", 0.225),
            Hearth => ("bowl", 0.257),
            Harbour => ("mallet", 0.32),
            Rails => ("rhythm", 0.32),
            Fiddle => ("fiddle", 0.21),
            Bell => ("doorbell", 0.25),
            MessBell => ("polar_bell", 0.32),
            Parka => ("polar_zip", 0.25),
            Water => ("wash", 0.32),
        }
    }
}

#[derive(Default)]
pub(crate) struct Playback(pub(super) Vec<Sound>);
impl Playback {
    pub fn stop(&mut self, a: &mut Audio) {
        for id in self.0.drain(..) {
            a.stop(id, 100);
        }
    }
    pub fn play(&mut self, ctx: &mut Ctx<Ride>, echo: Echo) {
        match echo {
            Echo::Song(notes) => self.notes(ctx, &notes),
            // Fran always gets a duet. Save the leading instrument on its
            // own for Kai, who can sample it in a different arrangement.
            Echo::Sound(Tone::Rails) => self.sequence(ctx, &[Tone::Rails, Tone::Fiddle], 0.41),
            Echo::Sound(Tone::Fiddle) => self.sequence(ctx, &[Tone::Fiddle, Tone::Rails], 0.41),
            Echo::Sound(sound) => self.notes(ctx, &[sound]),
        }
    }
    fn notes(&mut self, ctx: &mut Ctx<Ride>, tones: &[Tone]) {
        self.sequence(ctx, tones, 1.04);
    }
    fn sequence(&mut self, ctx: &mut Ctx<Ride>, tones: &[Tone], gap: f64) {
        let a = &mut ctx.audio;
        self.stop(a);
        let now = a.clock_s();
        for (i, &tone) in tones.iter().enumerate() {
            let (key, volume) = tone.sample();
            let pan = if ctx.settings.game.centred_cues {
                0.
            } else {
                (i as f32 - (tones.len() - 1) as f32 * 0.5) * 0.21
            };
            let at_s = (i > 0).then_some(now + gap * i as f64);
            self.0.push(a.start_with(
                key,
                Bus::EFFECTS,
                Start {
                    pan,
                    volume,
                    at_s,
                    ..Start::ONCE
                },
            ));
        }
    }
}

impl Mix {
    pub fn answer_bell(&mut self, ctx: &mut Ctx<Ride>) {
        let a = &mut ctx.audio;
        self.playback.stop(a);
        self.playback.0.push(one(a, "doorbell", Bus::EFFECTS, 0.24, 1., 0.));
        self.playback.0.push(a.start_with("doorbell", Bus::EFFECTS, Start {
            at_s: Some(a.clock_s() + 1.34), pitch: 0.76, volume: 0.12, pan: 0.,
            ..Start::ONCE
        }));
    }

    pub fn preview(&mut self, ctx: &mut Ctx<Ride>) {
        if ctx.game.book.run.at_desk() {
            self.post_preview(ctx);
            return;
        }
        let r = &ctx.game.book.run;
        let t = match r.page {
            Page::Runway => match r.chosen_site() {
                Some(Site::Lagoon) => Tone::Knock,
                Some(Site::Theatre) => Tone::Horse,
                Some(Site::Windows) => Tone::Hearth,
                Some(Site::Station) => Tone::Fiddle,
                Some(Site::Polar) => Tone::MessBell,
                Some(Site::Studio) => r.samples()[0],
                None => {
                    self.playback.stop(&mut ctx.audio);
                    return;
                }
            },
            Page::Encounter if matches!(r.chart.activity, Some(Activity::Tape { .. })) => {
                let Some(t) = r
                    .chart
                    .activity
                    .as_ref()
                    .unwrap()
                    .sound(r.cursor, &r.samples())
                else {
                    self.playback.stop(&mut ctx.audio);
                    return;
                };
                t
            }
            Page::Encounter if matches!(r.chart.activity, Some(Activity::Dial { .. })) => {
                let tone = r
                    .chart
                    .activity
                    .as_ref()
                    .unwrap()
                    .sound(r.cursor, &r.samples());
                if let Some(tone) = tone {
                    tone
                } else {
                    self.playback.stop(&mut ctx.audio);
                    self.playback.0.push(one(
                        &mut ctx.audio,
                        "tunein",
                        Bus::EFFECTS,
                        0.17,
                        0.9,
                        0.,
                    ));
                    return;
                }
            }
            _ => return,
        };
        self.playback.notes(ctx, &[t]);
    }
    pub fn audition(&mut self, ctx: &mut Ctx<Ride>, tape: Echo) {
        self.playback.play(ctx, tape);
        ctx.say(tape.name(ctx));
    }
    pub fn action(&mut self, ctx: &mut Ctx<Ride>, tone: Option<Tone>) {
        if let Some(t) = tone {
            self.playback.notes(ctx, &[t]);
        } else {
            self.playback.stop(&mut ctx.audio);
            self.playback.0.push(one(
                &mut ctx.audio,
                "chest_open",
                Bus::EFFECTS,
                0.31,
                1.35,
                0.,
            ));
        }
    }
    pub fn recall(&mut self, ctx: &mut Ctx<Ride>) {
        let r = &ctx.game.book.run;
        if r.page == Page::Home {
            if let Some(tape) = r.payoff() {
                self.playback.play(ctx, tape);
            } else {
                let signals = r
                    .echoes
                    .iter()
                    .filter_map(|e| match e {
                        Echo::Sound(t) => Some(*t),
                        Echo::Song(_) => None,
                    })
                    .collect::<Vec<_>>();
                self.playback.notes(ctx, &signals);
            }
        } else if r.page == Page::Thanks {
            if let Some(echo) = r.payoff() {
                self.playback.play(ctx, echo);
            }
        } else if r.page == Page::Souvenir {
            self.playback.play(ctx, *r.echoes.last().unwrap());
        }
    }

    pub(super) fn welcome_stop(&mut self, a: &mut Audio, r: &Run, centre: bool) {
        let pan = if centre { 0. } else { -0.32 };
        let (key, gain, speed) = match r.chart.via.unwrap() {
            Site::Lagoon => ("pier", 0.21, 1.24),
            Site::Theatre => ("chest_open", 0.45, 0.73),
            Site::Windows => ("slipstream", 0.18, 0.68),
            Site::Station => ("tunein", 0.19, 0.88),
            Site::Polar => ("wind", 0.14, 0.83),
            Site::Studio => ("wake", 0.25, 1.23),
        };
        self.effects
            .push(one(a, key, Bus::AMBIENCE, gain, speed, pan));
    }
}
