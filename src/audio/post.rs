//! Small scenes driven by the same props that are described to the player.
//! Keep at most one batch of scheduled effects per toy. A page change,
//! another action or a journal page turn can always interrupt the batch.
use super::{Mix, Playback};
use crate::{
    season::{Bench::*, Guide, Stamp},
    City, Page, Ride, Run,
};
use hearken::{audio::Start, Bus, Ctx};

impl Run {
    pub(super) fn in_post_room(&self) -> bool {
        self.returning() && matches!(self.page, Page::Letter | Page::Delivery | Page::Thanks)
    }
}

impl City {
    pub(super) fn post_room(self) -> (&'static str, f32, f32) {
        use City::*;
        match self {
            Auckland => ("post_garden", 0.135, 1.13),
            Wellington => ("post_hall", 0.083, 1.22),
            Sydney => ("coastline", 0.116, 1.11),
            Tokyo => ("post_works", 0.088, 1.32),
            Manila => ("post_garden", 0.087, 0.82),
            Istanbul => ("post_hall", 0.077, 1.08),
            Vienna => ("post_works", 0.117, 0.91),
            London => ("post_hall", 0.093, 1.),
            NewYork => ("post_works", 0.096, 1.08),
            Montreal => ("post_hearth", 0.125, 1.06),
            Reykjavik => ("post_hearth", 0.108, 0.84),
            Nairobi => ("bowl", 0.14, 1.12),
            CapeTown => ("crank", 0.12, 1.03),
            Rio => ("post_choir", 0.14, 1.1),
            BuenosAires => ("doorbell", 0.11, 0.96),
            Vancouver => ("coastline", 0.137, 0.89),
            Honolulu => ("post_garden", 0.105, 0.93),
        }
    }
}

pub(super) struct Cue {
    key: &'static str,
    delay: f64,
    volume: f32,
    pan: f32,
    pitch: f32,
}

pub(super) fn hit(key: &'static str, delay: f64, volume: f32, pan: f32, pitch: f32) -> Cue {
    Cue {
        key,
        delay,
        volume,
        pan,
        pitch,
    }
}

fn taps(n: u8, part: usize, start: f64) -> Vec<Cue> {
    let (pan, pitch) = if part == 0 {
        (-0.32, 0.87)
    } else {
        (0.32, 1.17)
    };
    (0..n)
        .map(|i| hit("post_tap", start + 0.182 * f64::from(i), 0.42, pan, pitch))
        .collect()
}

fn rhythm(g: Guide) -> Vec<Cue> {
    let [a, b] = g.rhythm();
    let mut phrase = taps(a, 0, 0.);
    phrase.extend(taps(b, 1, 0.69));
    phrase
}

fn landing(n: u8) -> Vec<Cue> {
    match n {
        0 => (0..4)
            .map(|j| {
                hit(
                    "post_tap",
                    j as f64 * 0.094,
                    0.22,
                    -0.23,
                    0.72 + 0.064 * j as f32,
                )
            })
            .collect(),
        1 => (0..3)
            .map(|j| hit("post_glass", j as f64 * 0.44, 0.23, 0.13, 0.55))
            .collect(),
        2 => vec![
            hit("post_glass", 0., 0.235, -0.13, 1.36),
            hit("post_glass", 0.32, 0.195, 0.13, 1.37),
        ],
        _ => vec![hit("post_cello", 0., 0.29, 0.22, 1.)],
    }
}

fn duet(i: usize) -> Cue {
    match i {
        0 => hit("post_hum", 0., 0.193, -0.16, 1.),
        1 => hit("air", 0., 0.17, 0., 1.26),
        _ => hit("post_strum", 0., 0.382, 0.17, 1.),
    }
}

fn on_air(voice: u8) -> Vec<Cue> {
    vec![
        hit("post_hum", 0., 0.092 * f32::from(voice), -0.21, 1.),
        hit("post_choir", 0., 0.086 * f32::from(4 - voice), 0.21, 1.),
    ]
}

impl Playback {
    pub(super) fn cues(&mut self, ctx: &mut Ctx<Ride>, batch: Vec<Cue>, offset: f64) {
        let a = &mut ctx.audio;
        self.stop(a);
        let now = a.clock_s();
        for cue in batch {
            if cue.volume == 0. {
                continue;
            }
            let t = offset + cue.delay;
            self.0.push(a.start_with(
                cue.key,
                Bus::EFFECTS,
                Start {
                    volume: cue.volume,
                    pan: if ctx.settings.game.centred_cues {
                        0.
                    } else {
                        cue.pan
                    },
                    pitch: cue.pitch,
                    at_s: (t > 0.).then_some(now + t),
                    ..Start::ONCE
                },
            ));
        }
    }

    pub fn receipt(&mut self, ctx: &mut Ctx<Ride>, stamp: Stamp, offset: f64) {
        use Stamp::*;
        let phrase = match stamp {
            Courtyard => vec![
                hit("post_paper", 0., 0.23, -0.15, 0.96),
                hit("bowl", 0.4, 0.24, 0.2, 1.2),
            ],
            Carriage => vec![
                hit("crank", 0., 0.18, -0.18, 1.02),
                hit("post_tap", 0.85, 0.22, 0.18, 0.9),
            ],
            Counterpoint => vec![
                hit("post_tap", 0., 0.26, -0.33, 0.94),
                hit("post_tap", 0.34, 0.26, 0.33, 1.18),
            ],
            Ribbons => vec![
                hit("post_paper", 0., 0.26, 0., 1.07),
                hit("post_glass", 0.54, 0.2, 0.19, 0.91),
            ],
            Pony | Fantail => vec![
                hit("block", 0., 0.23, -0.21, 1.34),
                hit(
                    if stamp == Pony { "trot" } else { "lark" },
                    0.24,
                    0.29,
                    0.22,
                    1.,
                ),
                hit("post_paper", 1.22, 0.28, -0.11, 0.92),
                hit("doorbell", 1.75, 0.165, 0., 1.13),
            ],
            Hum | Strum => {
                let lead = if stamp == Hum { 0 } else { 2 };
                let mut answer = duet(2 - lead);
                answer.delay = 1.68;
                let mut repeat = duet(lead);
                repeat.delay = 1.68;
                vec![
                    duet(lead),
                    answer,
                    repeat,
                    hit("block", 3.81, 0.17, 0., 1.49),
                ]
            }
            Parcels => vec![
                hit("whistle", 0., 0.171, -0.29, 1.11),
                hit("post_paper", 0.65, 0.27, 0.13, 1.08),
                hit("post_choir", 0.95, 0.21, 0., 1.12),
            ],
            Train => vec![
                hit("rhythm", 0., 0.352, -0.19, 1.28),
                hit("post_paper", 0.82, 0.3, 0.24, 0.81),
                hit("post_glass", 1.36, 0.18, 0.23, 1.),
            ],
            Sail | Fish => vec![
                hit("post_paper", 0., 0.27, -0.19, 0.98),
                hit("wash", 0.38, 0.36, 0.24, 1.04),
                hit(
                    if stamp == Sail {
                        "whistle"
                    } else {
                        "post_glass"
                    },
                    1.,
                    0.18,
                    -0.12,
                    1.24,
                ),
            ],
            Door => vec![
                hit("hinge", 0., 0.22, -0.11, 1.46),
                hit("post_glass", 0.67, 0.225, 0.14, 1.36),
                hit("whistle", 1.14, 0.17, 0., 1.67),
            ],
            Roll(g) | Ship(g) => {
                let mut out = rhythm(g);
                let key = if matches!(stamp, Roll(_)) {
                    "block"
                } else {
                    "wash"
                };
                out.push(hit(key, 1.22, 0.301, 0., 0.87));
                out.push(hit("post_paper", 1.52, 0.267, 0.08, 1.));
                let reply = match g {
                    Guide::Pony => "trot",
                    Guide::Fantail => "lark",
                    Guide::Bell => "doorbell",
                };
                out.push(hit(reply, 2.01, 0.22, -0.15, 1.));
                out
            }
            Forest => vec![
                hit("post_paper", 0., 0.285, -0.24, 0.71),
                hit("post_paper", 0.52, 0.265, 0.24, 1.1),
                hit("lark", 1.01, 0.165, 0., 0.92),
            ],
            Ballet => vec![
                hit("step_stone1", 0., 0.34, -0.19, 1.48),
                hit("step_stone2", 0.26, 0.32, 0.19, 1.58),
                hit("step_stone1", 0.5, 0.25, -0.16, 1.67),
                hit("post_glass", 0.77, 0.16, 0., 1.),
            ],
            Puppet => vec![
                hit("chest_open", 0., 0.42, 0.19, 1.17),
                hit("trot", 0.4, 0.29, -0.2, 0.94),
                hit("post_glass", 1.12, 0.18, 0., 0.895),
            ],
            Tin | Globe => vec![
                hit("crank", 0., 0.18, 0.14, 1.57),
                hit("rhythm", 0.54, 0.32, -0.26, 0.81),
                hit(
                    if stamp == Tin { "bowl" } else { "post_glass" },
                    1.57,
                    0.21,
                    0.24,
                    1.17,
                ),
            ],
            Kitchen => vec![
                hit("post_paper", 0., 0.28, -0.22, 0.79),
                hit("bowl", 0.68, 0.23, 0.2, 1.15),
            ],
            Attic => vec![
                hit("post_paper", 0., 0.28, 0.22, 0.83),
                hit("wash", 0.58, 0.34, -0.24, 0.91),
            ],
            Breakfast => vec![
                hit("tunein", 0., 0.147, 0., 1.09),
                hit("post_hum", 0.27, 0.197, -0.12, 0.75),
                hit("post_glass", 1.78, 0.124, 0.27, 1.32),
            ],
            Chorus => vec![
                hit("tunein", 0., 0.137, 0., 1.08),
                hit("post_choir", 0.31, 0.285, -0.14, 1.),
                hit("post_strum", 0.31, 0.196, 0.22, 1.),
            ],
        };
        self.cues(ctx, phrase, offset)
    }
}

impl Mix {
    pub fn post_receipt(&mut self, ctx: &mut Ctx<Ride>) {
        let r = &ctx.game.book.run;
        if let Some(s) = r.round.stamp(r.at) {
            self.post.receipt(ctx, s, 0.);
        }
    }

    pub(super) fn delivery_followthrough(&mut self, ctx: &mut Ctx<Ride>) {
        use crate::delivery_story::Handoff;
        let r = &ctx.game.book.run;
        let Some(story) = r.delivery_story else {
            return;
        };
        let cue = match (r.page, r.at, story.handoff) {
            (Page::Reunion, City::Auckland, _) => story
                .low_pull()
                .map(|low| hit("post_paper", 0., 0.17, 0., if low { 1.12 } else { 0.88 })),
            (Page::Thanks, City::Istanbul, Some(Handoff::Ferry)) => {
                Some(hit("post_tap", 0., 0.2, 0., 0.9))
            }
            (Page::Thanks, City::Nairobi, Some(Handoff::Roof)) => {
                Some(hit("bowl", 0., 0.24, 0., 1.13))
            }
            (Page::Thanks, City::Honolulu, _) if story.kai_first() => {
                Some(hit("tunein", 0., 0.16, 0., 1.))
            }
            _ => None,
        };
        if let Some(cue) = cue {
            self.post.cues(ctx, vec![cue], 0.);
        }
    }

    pub(super) fn post_arrival(&mut self, ctx: &mut Ctx<Ride>) {
        let r = &ctx.game.book.run;
        if r.at_receipt() {
            let pause = if r.payoff().is_some() { 1.74 } else { 0. };
            self.post.receipt(ctx, r.round.stamp(r.at).unwrap(), pause);
        } else if r.at_desk() {
            if let Some(cue) = match r.at {
                City::Istanbul => Some(landing(0)),
                City::Vienna | City::Vancouver => Some(rhythm(r.round.guide())),
                City::Wellington => Some(vec![duet(r.cursor)]),
                City::Honolulu if r.round.stamp(City::Honolulu).is_none() => Some(on_air(0)),
                _ => None,
            } {
                self.post.cues(ctx, cue, 0.11);
            }
        } else if r.at_letters() {
            self.post.cues(
                ctx,
                vec![hit(
                    "post_paper",
                    0.,
                    0.178,
                    0.,
                    if r.returning() { 1.14 } else { 0.91 },
                )],
                0.,
            );
        }
    }

    pub(super) fn post_preview(&mut self, ctx: &mut Ctx<Ride>) {
        let r = &ctx.game.book.run;
        let i = r.cursor;
        let cue = match r.round.job.as_ref().unwrap().bench {
            Duet { .. } => duet(i),
            Cart { fitted: true } => hit(if i == 0 { "trot" } else { "lark" }, 0., 0.199, 0., 1.),
            Counter { parcel: None, sent } if sent & (1 << i) == 0 => hit(
                ["whistle", "post_paper", "chest_open"][i],
                0.,
                0.14,
                0.,
                1.2,
            ),
            Mixer { ready: true, .. } => hit(
                if i == 0 { "post_hum" } else { "post_choir" },
                0.,
                0.204,
                0.,
                1.,
            ),
            _ => return,
        };
        self.post.cues(ctx, vec![cue], 0.);
    }

    pub fn manipulate(&mut self, ctx: &mut Ctx<Ride>, pressed: usize) {
        let r = &ctx.game.book.run;
        let job = r.round.job.as_ref().unwrap();
        let wood = |pan, pitch| hit("block", 0., 0.265, pan, pitch);
        let paper = |pitch| hit("post_paper", 0., 0.249, 0., pitch);
        let cues = match job.bench {
            Southern { step, .. } => {
                vec![hit("post_tap", 0., 0.17, 0., 0.94 + 0.13 * f32::from(step))]
            }
            Cart { fitted: false } => vec![wood(-0.15, 0.71)],
            Cart { .. } => vec![wood(0.14, 1.25), hit("post_tap", 0.24, 0.36, -0.14, 1.24)],
            Duet { .. } => vec![duet(pressed)],
            Counter { parcel: None, .. } => {
                vec![paper(1.29), hit("post_tap", 0.35, 0.33, 0.17, 1.08)]
            }
            Counter { .. } => vec![paper(0.96)],
            Railway { .. } if pressed == 2 => vec![wood(0., 0.78)],
            Railway { .. } => {
                let x = if pressed == 0 { -0.26 } else { 0.24 };
                vec![
                    wood(x, 1.04),
                    hit("rhythm", 0.07, 0.24, x, 1.41),
                    hit("block", 0.48, 0.225, -x, 1.24),
                ]
            }
            Lantern { .. } | Comic { .. } => vec![paper(0.85 + 0.14 * pressed as f32)],
            Landing { door } => landing(door),
            Drums { beats } if pressed < 2 => {
                let n = beats[pressed];
                if n == 0 {
                    vec![wood(0., 0.76)]
                } else {
                    taps(n, pressed, 0.)
                }
            }
            Drums { beats } => {
                let mut sounded = taps(beats[0], 0, 0.);
                sounded.extend(taps(beats[1], 1, 0.69));
                sounded.push(hit("block", 1.07, 0.24, 0., 0.76));
                sounded
            }
            Lift { floor, .. } if pressed == 2 => {
                vec![hit("chest_open", 0., 0.32, 0., 0.89 + floor as f32 * 0.11)]
            }
            Lift { floor, .. } => vec![
                wood(0., 0.83),
                hit(
                    "post_glass",
                    0.18,
                    0.201,
                    0.,
                    [0.45, 0.504, 0.566, 0.599, 0.672][floor as usize],
                ),
            ],
            Sled { left } if pressed < 4 => {
                let x = if left & (1 << pressed) != 0 {
                    -0.33
                } else {
                    0.33
                };
                vec![
                    hit("post_paper", 0., 0.172, -x, 1.18),
                    hit("post_tap", 0.26, 0.38, x, 1.51 - 0.22 * pressed as f32),
                ]
            }
            Sled { .. } => vec![wood(0., 0.68)],
            Book { room } => vec![
                paper(1.07),
                hit(
                    ["hinge", "bowl", "wash"][room as usize],
                    0.38,
                    0.193,
                    0.,
                    1.25,
                ),
            ],
            Fleet { boat: Some(b) } => rhythm(crate::season::SIGNALS[b as usize]),
            Fleet { boat: None } => rhythm(r.round.guide()),
            Mixer { voice, .. } => on_air(voice),
        };
        self.post.cues(ctx, cues, 0.);
    }
}
