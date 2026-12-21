//! One continuous, interruptible performance in play and in the workshop.
//! The first phrase follows the choice at the gate. A finite score replies.
use super::{post::hit, Mix, Playback};
use crate::{
    crossing::Echo,
    home::{Christmas, Opening},
    progress::Ending,
    radio::Call,
    Ride,
};
use hearken::{audio::Start, Bus, Ctx};

impl Playback {
    pub fn christmas(&mut self, ctx: &mut Ctx<Ride>, night: Christmas, preview: bool) {
        let mut cues = Vec::new();
        let delay = match night.opening {
            Opening::Gate(voice) => {
                cues.extend([
                    hit("hinge", 0., 0.232, -0.17, 0.98),
                    hit("bell", 0.26, 0.257, 0., 1.),
                    hit("step_stone1", 0.96, 0.28, 0.27, 0.79),
                    hit("step_stone2", 1.39, 0.33, 0.12, 0.73),
                ]);
                if !preview {
                    match voice {
                        Some(m) if m.call == Call::Whales => {
                            cues.push(hit(
                                "song",
                                1.68,
                                0.147,
                                0.19,
                                if m.second { 1.14 } else { 0.91 },
                            ));
                            if m.second {
                                cues.push(hit("song", 2.32, 0.105, -0.18, 0.86));
                            }
                        }
                        Some(_) => cues.push(hit("post_paper", 1.65, 0.227, 0.11, 0.88)),
                        None => cues.push(hit("doorbell", 1.74, 0.247, 0.23, 1.12)),
                    }
                }
                1.91
            }
            Opening::Radio(m) => {
                let second = m.is_some_and(|m| m.second);
                cues.push(hit("tunein", 0., 0.121, -0.22, 1.07));
                match (night.ending, second) {
                    (Ending::Maker, true) => cues.extend([
                        hit("crank", 0.25, 0.18, -0.13, 1.26),
                        hit("trot", 0.67, 0.27, 0.21, 0.93),
                    ]),
                    (Ending::Maker, false) => cues.extend([
                        hit("post_paper", 0.23, 0.32, -0.23, 0.94),
                        hit("post_tap", 0.94, 0.24, -0.07, 1.12),
                        hit("post_tap", 1.19, 0.24, 0.11, 0.89),
                    ]),
                    (Ending::Keeper, true) => cues.extend([
                        hit("doorbell", 0.26, 0.25, -0.09, 1.),
                        hit("ferry", 0.91, 0.148, 0.24, 0.74),
                    ]),
                    (Ending::Keeper, false) => cues.extend([
                        hit("block", 0.36, 0.19, -0.15, 1.45),
                        hit("block", 0.72, 0.19, 0.15, 1.45),
                        hit("wash", 0.95, 0.236, -0.24, 1.03),
                    ]),
                    (Ending::Choir, true) => cues.push(hit("post_hum", 0.28, 0.205, 0., 0.906)),
                    (Ending::Choir, false) => cues.push(hit("bell", 0.3, 0.273, 0., 1.)),
                }
                1.51
            }
            Opening::Harbour(m) => {
                cues.extend(super::visit::model(m));
                if !preview {
                    cues.push(hit("bell", 2.22, 0.224, 0., 1.));
                }
                2.65
            }
            Opening::Parcel(e) => {
                let mut add = |tone: crate::crossing::Tone, i: usize| {
                    let (key, gain) = tone.sample();
                    cues.push(hit(key, 1.04 * i as f64, gain, (i as f32 - 1.) * 0.19, 1.));
                };
                let answer = match e {
                    Echo::Song(tape) => {
                        for (i, tone) in tape.into_iter().enumerate() {
                            add(tone, i)
                        }
                        3.12
                    }
                    Echo::Sound(tone) => {
                        add(tone, 0);
                        1.28
                    }
                };
                if !preview {
                    cues.push(hit("bell", answer, 0.267, 0., 1.));
                }
                answer + 0.4
            }
        };
        self.cues(ctx, cues, 0.);
        if preview {
            return;
        }
        let (key, volume) = match night.ending {
            Ending::Keeper => ("home_keeper", 0.365),
            Ending::Maker => ("home_maker", 0.347),
            Ending::Choir => ("home_choir", 0.293),
        };
        self.0.push(ctx.audio.start_with(
            key,
            Bus::MUSIC,
            Start {
                at_s: Some(ctx.audio.clock_s() + delay),
                volume,
                ..Start::ONCE
            },
        ));
    }
}

impl Mix {
    pub fn at_home(&mut self, ctx: &mut Ctx<Ride>, night: Christmas, preview: bool) {
        self.playback.christmas(ctx, night, preview);
    }
}
