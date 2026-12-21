//! Local adventure sound is scoped to the open scene. An audition can be
//! interrupted without stopping the location bed or the underlying trip.
use super::{
    bed,
    post::{hit, Cue},
    Playback,
};
use crate::{
    adventure::{Adventure, Card, Model, Task},
    City, Ride,
};
use hearken::{audio::Start, Bus, Ctx, Sound};
use City::*;

#[derive(Default)]
pub(crate) struct Visit {
    room: Option<(&'static str, Sound)>,
    action: Playback,
    preview: Playback,
}

pub(super) fn model(m: Model) -> Vec<Cue> {
    match m {
        Model::Skiff => vec![
            hit("wash", 0., 0.26, -0.24, 0.84),
            hit("bell", 0.24, 0.23, 0.16, 1.22),
            hit("bell", 0.68, 0.18, 0.1, 1.21),
        ],
        Model::Crane => vec![
            hit("crank", 0., 0.081, 0.14, 1.29),
            hit("quay_winch", 0.07, 0.28, 0.18, 0.89),
            hit("mallet", 1.53, 0.205, -0.13, 0.76),
        ],
        Model::Door => vec![
            hit("hinge", 0., 0.126, -0.14, 1.28),
            hit("quay_room", 0.31, 0.248, -0.23, 1.),
            hit("bowl", 1.4, 0.117, 0.18, 1.11),
        ],
    }
}
fn notes(phrase: &[(&'static str, f64, f32)]) -> Vec<Cue> {
    phrase
        .iter()
        .enumerate()
        .map(|(i, &(key, time, pitch))| {
            hit(
                key,
                time,
                0.246,
                if i % 2 == 0 { -0.19 } else { 0.19 },
                pitch,
            )
        })
        .collect()
}
impl Playback {
    pub fn reply(&mut self, ctx: &mut Ctx<Ride>, card: Card) {
        use Card::*;
        let phrase = match card {
            SideReply(extra, second) => {
                let (first, last) = extra.sounds();
                let pitch = if second { 1.2 } else { 0.88 };
                notes(&[(first, 0., pitch), (last, 0.48, 1.)])
            }
            DoorwayStars => notes(&[("hinge", 0., 0.9), ("post_glass", 0.53, 1.25)]),
            BreakfastStars => notes(&[
                ("bowl", 0., 0.91),
                ("post_glass", 0.48, 1.25),
                ("post_glass", 0.75, 1.25),
            ]),
            Bench => notes(&[
                ("hinge", 0., 0.72),
                ("bowl", 0.44, 1.12),
                ("post_tap", 0.82, 0.8),
            ]),
            Breakfast => notes(&[
                ("chest_open", 0., 1.1),
                ("chest_open", 0.31, 1.),
                ("wash", 0.65, 1.02),
            ]),
            Stars => notes(&[
                ("post_glass", 0., 1.),
                ("post_glass", 0.4, 1.25),
                ("post_glass", 0.59, 1.5),
            ]),
            Tail => notes(&[("post_paper", 0., 0.82), ("lark", 0.59, 1.2)]),
            Solo => vec![hit("wash", 0., 0.241, -0.23, 0.94)],
            Quay => vec![
                hit("whistle", 1.78, 0.152, 0.28, 1.16),
                hit("whistle", 2.23, 0.152, 0.24, 1.16),
                hit("wash", 2.62, 0.19, 0.21, 0.91),
            ],
            Salute => notes(&[("air", 0., 0.97), ("rails", 0.59, 1.15)]),
            Platform => notes(&[
                ("air", 0., 1.2),
                ("step_stone1", 0.31, 1.1),
                ("step_stone2", 0.62, 1.3),
                ("whistle", 1., 1.32),
            ]),
            Supper => notes(&[("bowl", 0., 0.82), ("bowl", 0.37, 1.), ("bowl", 0.81, 1.22)]),
            Trolley => notes(&[
                ("post_tap", 0., 1.4),
                ("post_tap", 0.21, 1.32),
                ("chime", 0.55, 0.98),
                ("air", 0.78, 0.95),
            ]),
            Dictionary => notes(&[
                ("post_paper", 0., 0.82),
                ("post_paper", 0.4, 1.1),
                ("city_purr", 0.55, 0.98),
            ]),
            Hat => notes(&[
                ("post_tap", 0., 0.89),
                ("city_purr", 0.16, 1.13),
                ("post_tap", 0.82, 0.96),
            ]),
            Roofs => notes(&[
                ("post_paper", 0., 1.26),
                ("post_paper", 0.71, 0.75),
                ("post_glass", 1.06, 1.3),
            ]),
            Dancers => notes(&[
                ("post_cello", 0., 0.75),
                ("step_stone1", 0.21, 1.21),
                ("step_stone2", 0.46, 0.94),
                ("step_stone1", 0.71, 1.17),
            ]),
            Harbour(m) => {
                let mut cues = model(m);
                cues.extend(attic(2.4));
                cues
            }
            Socks => notes(&[
                ("step_stone1", 0., 0.67),
                ("step_stone2", 0.58, 0.72),
                ("post_strum", 1., 0.96),
            ]),
            Sketch => notes(&[
                ("post_paper", 0., 1.21),
                ("post_tap", 0.42, 1.51),
                ("post_tap", 0.64, 1.21),
            ]),
            Soup => notes(&[
                ("bowl", 0., 1.),
                ("bowl", 0.42, 1.),
                ("post_glass", 0.84, 1.25),
            ]),
            Piano => notes(&[
                ("post_glass", 0., 1.),
                ("post_glass", 0.27, 1.25),
                ("post_glass", 0.54, 1.5),
                ("post_hum", 0.93, 0.74),
            ]),
            Pennant => notes(&[
                ("rink_glide", 0., 1.06),
                ("post_paper", 0.53, 0.85),
                ("lark", 0.93, 1.11),
            ]),
            Frame => notes(&[
                ("rink_glide", 0., 0.88),
                ("post_glass", 0.61, 1.08),
                ("post_glass", 1.22, 1.44),
            ]),
            Salmon => notes(&[
                ("whistle", 0., 1.17),
                ("whistle", 0.54, 1.17),
                ("wash", 1.1, 1.33),
            ]),
            Shimmer => notes(&[
                ("wash", 0., 1.1),
                ("wash", 0.22, 0.85),
                ("post_glass", 0.66, 1.),
            ]),
            Laughter => notes(&[
                ("crank", 0., 1.38),
                ("post_tap", 0.61, 1.18),
                ("bowl", 1.02, 1.19),
            ]),
            Film => notes(&[("post_paper", 0., 0.93), ("crank", 0.41, 1.38)]),
            Sign => notes(&[("quay_winch", 0., 1.14), ("post_tap", 0.78, 0.96)]),
            Gull => notes(&[("quay_winch", 0., 1.31), ("lark", 0.79, 0.84)]),
            Palms => notes(&[
                ("block", 0., 1.0),
                ("post_tap", 0.25, 1.18),
                ("lark", 0.68, 0.91),
            ]),
            Pandeiro => notes(&[
                ("post_tap", 0., 1.3),
                ("rhythm", 0.4, 1.07),
                ("post_tap", 0.69, 1.41),
            ]),
            Scorecard => notes(&[("post_paper", 0., 0.92), ("post_glass", 0.68, 0.87)]),
            Doubles => notes(&[
                ("block", 0., 1.18),
                ("block", 0.24, 1.35),
                ("post_glass", 0.72, 0.87),
            ]),
            Passengers => notes(&[
                ("air", 0., 1.1),
                ("post_choir", 0.51, 1.),
                ("post_strum", 1., 1.),
            ]),
            Ribbon => notes(&[
                ("air", 0., 0.97),
                ("post_paper", 0.64, 1.23),
                ("post_strum", 1.29, 1.),
            ]),
        };
        self.cues(ctx, phrase, 0.);
        let (score, delay, level) = match card {
            DoorwayStars | BreakfastStars | SideReply(_, _) => return,
            Bench | Breakfast => ("reply_picnic", 0.79, 0.264),
            Stars | Tail => ("reply_kite", 1.08, 0.238),
            Solo => ("reply_june", 0.17, 0.304),
            Quay => ("reply_quay", 0., 0.313),
            Salute | Platform => ("reply_gloves", 0.98, 0.257),
            Supper | Trolley => ("reply_supper", 0.87, 0.248),
            Dictionary | Hat => ("reply_arcade", 1.44, 0.258),
            Roofs | Dancers => ("reply_sieve", 0.8, 0.247),
            Harbour(_) => ("reply_wicket", 3.92, 0.281),
            Socks | Sketch => ("reply_sill", 1.43, 0.26),
            Soup | Piano => ("reply_rooftop", 1.18, 0.248),
            Pennant | Frame => ("reply_rink", 1.28, 0.259),
            Salmon | Shimmer => ("reply_flotilla", 1.09, 0.241),
            Laughter | Film => ("reply_nairobi", 0.96, 0.19),
            Sign | Gull => ("reply_cape", 1.2, 0.17),
            Palms | Pandeiro => ("reply_rio", 1.04, 0.23),
            Scorecard | Doubles => ("reply_buenos", 0.9, 0.21),
            Passengers | Ribbon => ("reply_lei", 1.24, 0.239),
        };
        self.ending(ctx, score, delay, level);
    }
    fn ending(&mut self, ctx: &mut Ctx<Ride>, key: &'static str, delay: f64, volume: f32) {
        self.0.push(ctx.audio.start_with(
            key,
            Bus::MUSIC,
            Start {
                volume,
                at_s: (delay > 0.).then_some(ctx.audio.clock_s() + delay),
                ..Start::ONCE
            },
        ));
    }
}
fn attic(after: f64) -> [Cue; 2] {
    [
        hit("attic_step", after, 0.157, 0.31, 0.97),
        hit("post_tap", after + 0.97, 0.097, 0.27, 0.8),
    ]
}

impl Visit {
    pub fn replay(&mut self, ctx: &mut Ctx<Ride>, card: Card) {
        self.action.reply(ctx, card);
    }
    pub fn stop(&mut self, ctx: &mut Ctx<Ride>) {
        self.action.stop(&mut ctx.audio);
        self.preview.stop(&mut ctx.audio);
        if let Some((_, id)) = self.room.take() {
            ctx.audio.stop(id, 300)
        }
    }
    pub fn scene(&mut self, ctx: &mut Ctx<Ride>, a: &Adventure) {
        let c = a.city();
        let n = a.depth();
        let (key, volume) = match c {
            _ if a.side().is_some_and(|side| side.in_flight()) => ("aloft", 0.068),
            _ if a.side().is_some() => ("post_hall", 0.075),
            London if n >= 4 => ("post_hall", 0.113),
            London | Auckland | Sydney | Vancouver => ("coastline", 0.135),
            Wellington => ("aloft", 0.127),
            Tokyo => ("street", 0.128),
            Manila => ("post_hearth", 0.128),
            Istanbul => ("post_hall", 0.14),
            Vienna => ("post_works", 0.102),
            Reykjavik | Montreal => ("snow", 0.039),
            NewYork => ("street", 0.093),
            Honolulu => ("post_garden", 0.125),
            Nairobi => ("post_hall", 0.13),
            CapeTown => ("wind", 0.1),
            Rio => ("street", 0.125),
            BuenosAires => ("post_works", 0.09),
        };
        if !self.room.is_some_and(|(k, _)| k == key) {
            if let Some((_, id)) = self.room.take() {
                ctx.audio.stop(id, 470)
            }
            let id = bed(&mut ctx.audio, key, 0., Bus::AMBIENCE);
            ctx.audio.set_volume_over(id, volume, 440);
            self.room = Some((key, id));
        }
        self.preview.stop(&mut ctx.audio);
        if let Some(card) = a.scene().result() {
            // The harbour just played in the preceding scene. On the
            // actual visit leave a breath for the attic. V, the journal
            // and workshop include the complete model and its answer.
            if matches!(card, Card::Harbour(_)) {
                self.action.cues(ctx, attic(0.32).into(), 0.);
                self.action.ending(ctx, "reply_wicket", 1.93, 0.281);
                return;
            }
            return self.action.reply(ctx, card);
        }
        if a.side() == Some(crate::adventure::SideStory::SomeoneTall) {
            let cues = match n {
                0 => notes(&[("hinge", 0., 0.78), ("step_stone1", 0.4, 0.92)]),
                1 | 2 => star_taps(n, 0.),
                _ => notes(&[("post_glass", 0., 1.15), ("post_glass", 0.35, 1.43)]),
            };
            return self.action.cues(ctx, cues, 0.);
        }
        if let Some(crate::adventure::SideStory::Extra(extra)) = a.side() {
            let (first, last) = extra.sounds();
            return self.action.cues(
                ctx,
                notes(&[(if n == 0 { first } else { last }, 0., 1.)]),
                0.,
            );
        }
        let cues = match (c, n) {
            (London, 0) => notes(&[("post_paper", 0., 1.), ("wake", 0.24, 1.13)]),
            (London, 1) => {
                self.action.stop(&mut ctx.audio);
                return self.preview.cues(ctx, model(part(a.index() as u8)), 0.);
            }
            (London, 2) => notes(&[
                ("step_stone1", 0., 0.93),
                ("step_stone2", 0.29, 1.01),
                ("chest_open", 0.61, 1.17),
            ]),
            (London, 3 | 9) => model(part(a.choice(1).unwrap())),
            (London, 4) => notes(&[("hinge", 0., 1.08), ("chime", 0.5, 1.2)]),
            (London, 5) => notes(&[("post_paper", 0., 0.9), ("post_glass", 0.31, 1.4)]),
            (London, 6) => notes(&[("post_glass", 0., 1.28), ("post_glass", 0.41, 1.6)]),
            (London, 7) => vec![
                hit("post_glass", 0., 0.166, 0., 1.52),
                hit("post_tap", 0.26, 0.207, -0.33, 1.61),
                hit("post_tap", 0.45, 0.192, -0.12, 1.51),
                hit("post_tap", 0.59, 0.208, 0.18, 1.6),
                hit("city_purr", 0.65, 0.204, 0.28, 1.),
            ],
            (London, 8) => notes(&[("bowl", 0., 1.54), ("post_paper", 0.26, 1.12)]),
            (Sydney, 0) => notes(&[("whistle", 0., 1.05), ("wash", 0.42, 1.)]),
            (Sydney, 1) if a.choice(0) == Some(1) => notes(&[
                ("post_hum", 0., 0.83),
                ("post_hum", 0.53, 1.25),
                ("post_hum", 1.06, 0.83),
            ]),
            (Sydney, 2 | 3) if a.choice(0) == Some(1) => {
                notes(&[("post_hum", 0., if n == 2 { 0.83 } else { 1.25 })])
            }
            (Vancouver, 1) => notes(&[("whistle", 0., 1.17), ("whistle", 0.54, 1.17)]),
            (Honolulu, 0) => notes(&[("bus", 0., 0.9)]),
            (Wellington, 1) => notes(&[("post_paper", 0., 1.34), ("lark", 0.28, 1.)]),
            (Wellington, 2) => notes(&[("post_paper", 0., 1.1), ("post_paper", 0.32, 0.95)]),
            (Auckland, 1) => notes(&[("chest_open", 0., 1.14), ("rhythm", 0.42, 1.12)]),
            (Auckland, 2) => notes(&[("post_paper", 0., 0.75), ("wash", 0.35, 0.84)]),
            (Istanbul, 1 | 3) => notes(&[
                ("post_tap", 0., 0.83),
                (
                    "city_purr",
                    0.17,
                    if a.choice(n - 1) == Some(0) {
                        0.96
                    } else {
                        1.13
                    },
                ),
            ]),
            (Istanbul, 2) => notes(&[("step_stone1", 0., 0.73), ("step_stone2", 0.2, 0.77)]),
            (Vienna, 2) => notes(&[("quay_winch", 0., 1.46), ("post_paper", 0.64, 1.19)]),
            (Reykjavik, 1 | 3) => notes(&[("step_stone1", 0., 0.94), ("step_stone2", 0.32, 0.91)]),
            (Montreal, 2..) => vec![hit(
                "rink_glide",
                0.,
                0.22,
                0.,
                0.85 + (n % 3) as f32 * 0.14,
            )],
            (Manila, 1) => notes(&[("bowl", 0., 0.96), ("bowl", 0.3, 0.93)]),
            (Tokyo, 1) => notes(&[("rails", 0., 1.04)]),
            (NewYork, 1..) => notes(&[("chime", 0., 1.27), ("air", 0.29, 1.)]),
            (Nairobi, 0) => notes(&[("bowl", 0., 1.24), ("street", 0.28, 1.09)]),
            (Nairobi, 1 | 2) => notes(&[("post_paper", 0., 1.05), ("crank", 0.38, 1.56)]),
            (CapeTown, 0 | 1) => notes(&[("quay_winch", 0., 1.24), ("post_tap", 0.68, 0.91)]),
            (CapeTown, 2) => notes(&[("quay_winch", 0., 0.9), ("chime", 0.92, 0.82)]),
            (Rio, 0 | 1) => notes(&[("block", 0., 0.89), ("post_tap", 0.19, 1.2)]),
            (Rio, 2) => notes(&[
                ("post_tap", 0., 1.22),
                ("block", 0.22, 1.06),
                ("post_tap", 0.37, 0.95),
            ]),
            (BuenosAires, 0 | 1) => notes(&[("post_glass", 0., 1.28), ("air", 0.27, 0.87)]),
            (BuenosAires, 2) => notes(&[("hinge", 0., 0.9), ("post_glass", 0.59, 0.93)]),
            (_, 0) => notes(&[("post_paper", 0., 1.)]),
            _ => notes(&[("chest_open", 0., 1.14)]),
        };
        self.action.cues(ctx, cues, 0.);
    }
    pub fn point(&mut self, ctx: &mut Ctx<Ride>, a: &Adventure) {
        let i = a.index();
        let scene = a.scene();
        let p = if let Task::Map { across, .. } = scene.task {
            let w = usize::from(across);
            (i % w, w, 1.27 - 0.17 * (i / w) as f32)
        } else {
            (i, usize::from(scene.count()), 1.08)
        };
        let pan = if p.1 < 2 {
            0.
        } else {
            0.65 * (p.0 as f32 / (p.1 - 1) as f32 - 0.5)
        };
        if a.side() == Some(crate::adventure::SideStory::SomeoneTall) && matches!(a.depth(), 1 | 2)
        {
            let taps = 2 - i;
            self.action.stop(&mut ctx.audio);
            return self.preview.cues(ctx, star_taps(taps, pan), 0.);
        }
        let cues = match (a.city(), a.depth()) {
            (London, 1) => model(part(i as u8)),
            (Sydney, 1..) if a.choice(0) == Some(1) => {
                vec![hit("post_hum", 0., 0.198, pan, [0.83, 1., 1.25][i])]
            }
            (Vancouver, 0) if i == 1 => vec![
                hit("whistle", 0., 0.135, pan, 1.17),
                hit("whistle", 0.48, 0.135, pan, 1.17),
            ],
            (Vancouver, 0) if i == 0 || i == 2 || i == 5 => vec![hit(
                "whistle",
                0.,
                0.135,
                pan,
                if i == 0 { 0.74 } else { 1.27 },
            )],
            (Tokyo, _) => vec![hit("rhythm", 0., 0.16, pan, 1.32)],
            (NewYork, _) => vec![hit("post_glass", 0., 0.132, pan, p.2)],
            (city, 1) if city.southern_delivery() => {
                let clips = match city {
                    Nairobi => ["post_paper", "post_tap"],
                    CapeTown => ["quay_winch", "post_tap"],
                    Rio => ["block", "post_paper"],
                    BuenosAires => ["post_glass", "air"],
                    _ => unreachable!("southern adventure cue"),
                };
                vec![hit(
                    clips[i],
                    0.,
                    0.16,
                    pan,
                    0.9 + 0.22 * a.setting(i) as f32,
                )]
            }
            _ if matches!(scene.task, Task::Rig(_)) => vec![hit(
                "block",
                0.,
                0.124,
                pan,
                0.85 + 0.22 * a.setting(i) as f32,
            )],
            _ => vec![hit("post_tap", 0., 0.207, pan, p.2)],
        };
        self.preview.cues(ctx, cues, 0.)
    }
    pub fn objection(&mut self, ctx: &mut Ctx<Ride>, _: &Adventure) {
        self.preview
            .cues(ctx, vec![hit("post_tap", 0., 0.18, 0., 0.69)], 0.)
    }
}
fn star_taps(taps: usize, pan: f32) -> Vec<Cue> {
    (0..taps)
        .map(|i| hit("post_tap", 0.4 * i as f64, 0.31, pan, 1.38))
        .collect()
}

fn part(i: u8) -> Model {
    match i {
        0 => Model::Skiff,
        1 => Model::Crane,
        _ => Model::Door,
    }
}
