//! The scene clock is authoritative. Position and pitch follow it, never the
//! other way around. A missing output device cannot stall a trip.
mod drive;
mod echo;
mod home;
pub(crate) use echo::Playback;
mod landmarks;
pub(crate) mod music;
mod post;
mod visit;
pub(crate) use visit::Visit;

use crate::{
    travel::{
        ramp, CONTACT, EXTEND_LEFT, EXTEND_RIGHT, LOCK, RETRACT_LEFT, RETRACT_RIGHT, WHEELS_DOWN,
    },
    weather::{Sky, Weather},
    City, Page, Ride,
};
#[cfg(not(any(feature = "packed-audio", feature = "stub-audio", ride_packed_audio)))]
use hearken::MemoryClips;
use hearken::{audio::Start, Audio, Bus, ClipSource, Ctx, Sound, Vec3};

pub const BIKE: Bus = Bus("motorbike");

#[cfg(not(any(feature = "packed-audio", feature = "stub-audio", ride_packed_audio)))]
pub fn clips() -> Box<dyn ClipSource> {
    macro_rules! bank {
        ($($name:literal),*) => {
            MemoryClips::default()$(.with($name, &include_bytes!(concat!("../sounds/", $name, ".ogg"))[..]))*
        }
    }
    let clips = bank!(
        "motor",
        "lesson",
        "rain",
        "road",
        "aloft",
        "coastline",
        "pier",
        "wake",
        "rails",
        "express",
        "tunein",
        "crank",
        "street",
        "bell",
        "step_stone1",
        "step_stone2",
        "chest_open",
        "spike_up",
        "block",
        "air",
        "chime",
        "family",
        "hinge",
        "snow",
        "ferry",
        "waltz",
        "first_street",
        "first_tasman",
        "first_north",
        "first_south",
        "first_ice",
        "first_parcels",
        "first_home",
        "passage",
        "market",
        "north",
        "ascent",
        "descent",
        "carousel",
        "parcel",
        "arrival",
        "find",
        "taxi",
        "slipstream",
        "song",
        "strings",
        "brass",
        "coach",
        "bus",
        "knock",
        "mallet",
        "trot",
        "fiddle",
        "lark",
        "bowl",
        "rhythm",
        "whistle",
        "wash",
        "doorbell",
        "contact",
        "post_garden",
        "post_hall",
        "post_works",
        "post_hearth",
        "post_tap",
        "post_paper",
        "post_glass",
        "post_cello",
        "post_strum",
        "post_hum",
        "post_choir",
        "tune_cart",
        "tune_duet",
        "tune_quay",
        "tune_library",
        "tune_parol",
        "tune_tea",
        "tune_press",
        "tune_boots",
        "tune_puppet",
        "tune_sled",
        "tune_pages",
        "tune_nairobi",
        "tune_cape",
        "tune_rio",
        "tune_buenos",
        "wind",
        "santa_claw",
        "santa_mic",
        "santa_dice",
        "santa_paper",
        "santa_rink",
        "polar_bell",
        "polar_zip",
        "tune_ships",
        "tune_radio",
        "home_choir",
        "home_keeper",
        "home_maker",
        "attic_step",
        "city_purr",
        "quay_winch",
        "quay_room",
        "rink_glide",
        "reply_picnic",
        "reply_kite",
        "reply_june",
        "reply_quay",
        "reply_gloves",
        "reply_supper",
        "reply_arcade",
        "reply_sieve",
        "reply_wicket",
        "reply_sill",
        "reply_rooftop",
        "reply_rink",
        "reply_flotilla",
        "reply_lei",
        "reply_nairobi",
        "reply_cape",
        "reply_rio",
        "reply_buenos"
    );
    #[cfg(feature = "recorded-motor")]
    let clips = clips
        .with("bike", &include_bytes!("../sounds/bike.ogg")[..])
        .with("pull", &include_bytes!("../sounds/pull.ogg")[..])
        .with("coast", &include_bytes!("../sounds/coast.ogg")[..]);
    #[cfg(feature = "recorded-landmarks")]
    let clips = clips
        .with("peal", &include_bytes!("../sounds/peal.ogg")[..])
        .with("jet", &include_bytes!("../sounds/jet.ogg")[..])
        .with("cicadas", &include_bytes!("../sounds/cicadas.ogg")[..]);
    Box::new(clips)
}

#[cfg(all(
    feature = "stub-audio",
    not(any(feature = "packed-audio", ride_packed_audio))
))]
pub fn clips() -> Box<dyn ClipSource> {
    use hearken::audio::LooseClips;
    let dir = std::path::Path::new("sounds");
    if dir.is_dir() {
        Box::new(LooseClips::at(dir))
    } else {
        Box::new(LooseClips::none())
    }
}

#[cfg(any(feature = "packed-audio", ride_packed_audio))]
pub fn clips() -> Box<dyn ClipSource> {
    use hearken::audio::{game_dirs, LooseClips};
    let dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(game_dirs))
        .and_then(|dirs| {
            dirs.into_iter()
                .map(|dir| dir.join("open-audio"))
                .find(|dir| dir.is_dir())
        });
    match dir {
        Some(dir) => Box::new(LooseClips::at(dir)),
        None => Box::new(LooseClips::none()),
    }
}

fn one(a: &mut Audio, key: &str, bus: Bus, volume: f32, pitch: f32, pan: f32) -> Sound {
    a.start_with(
        key,
        bus,
        Start {
            volume,
            pitch,
            pan,
            ..Start::ONCE
        },
    )
}

pub fn theme(a: &mut Audio) -> Sound {
    bed(a, "waltz", 0.45, Bus::MUSIC)
}

fn bed(a: &mut Audio, key: &str, volume: f32, bus: Bus) -> Sound {
    a.start_with(
        key,
        bus,
        Start {
            volume,
            looping: true,
            ..Start::ONCE
        },
    )
}

fn spot(a: &mut Audio, key: &str, x: f32, y: f32, gain: f32, pitch: f32) -> Sound {
    a.start_at_with(
        key,
        Some(Vec3::new(x, y, 0.)),
        Bus::EFFECTS,
        Start {
            volume: gain,
            pitch,
            ..Start::ONCE
        },
    )
}

#[derive(Default)]
pub struct Mix {
    phase: Page,
    drive: drive::Drive,
    score: music::Score,
    passing: landmarks::Passing,
    effects: Vec<Sound>,
    playback: Playback,
    post: Playback,
    wind: Option<Sound>,
    surf: Option<Sound>,
    street: Option<Sound>,
    room: Option<Sound>,
    rain: Option<Sound>,
    snow: Option<Sound>,
}

fn layer(slot: &mut Option<Sound>, a: &mut Audio, on: bool, key: &str, bus: Bus, vol: f32) {
    if on && slot.is_none() {
        let id = bed(a, key, 0., bus);
        a.set_volume_over(id, vol, 395);
        *slot = Some(id);
    } else if !on {
        if let Some(id) = slot.take() {
            a.stop(id, 480);
        }
    }
}

impl Mix {
    fn snow_volume(run: &crate::Run) -> f32 {
        if run.in_post_room() { 0.028 } else if run.exposed() { 0.055 } else { 0.077 }
    }

    // The network worker may finish during a drive, or the player may
    // change weather in the pause menu. Update only the changing layers.
    pub fn weather(&mut self, ctx: &mut Ctx<Ride>) {
        use Page::*;
        let r = &ctx.game.book.run;
        let airborne = r.exposed();
        let outside =
            airborne || !matches!(r.page, Flight | Radio | Reply | Encounter | Souvenir | End);
        let sky = Weather::reading(ctx, r.location()).0.sky;
        let under_cover = r.in_post_room();
        let a = &mut ctx.audio;
        layer(
            &mut self.rain,
            a,
            matches!(sky, Sky::Rain | Sky::Storm) && outside,
            "rain",
            Bus::AMBIENCE,
            if under_cover {
                0.052
            } else if airborne {
                0.132
            } else {
                0.21
            },
        );
        layer(
            &mut self.snow,
            a,
            sky == Sky::Snow && outside,
            "snow",
            Bus::AMBIENCE,
            Self::snow_volume(r),
        );
    }

    fn clear_cues(&mut self, a: &mut Audio) {
        self.passing.stop(a);
        self.playback.stop(a);
        self.post.stop(a);
        for id in self.effects.drain(..) {
            a.stop(id, 140);
        }
    }
    pub fn stop(&mut self, ctx: &mut Ctx<Ride>) {
        let a = &mut ctx.audio;
        self.clear_cues(a);
        self.drive.stop(a, 180);
        self.score.stop(a);
        for id in [
            self.rain.take(),
            self.snow.take(),
            self.wind.take(),
            self.surf.take(),
            self.street.take(),
            self.room.take(),
        ]
        .into_iter()
        .flatten()
        {
            a.stop(id, 220);
        }
    }

    pub fn new_sound(&mut self, ctx: &mut Ctx<Ride>) {
        if let Some(crate::crossing::Echo::Sound(t)) = ctx.game.book.run.echoes.last() {
            let duet = matches!(
                t,
                crate::crossing::Tone::Rails | crate::crossing::Tone::Fiddle
            );
            self.score
                .souvenir(&mut ctx.audio, if duet { 1.32 } else { 0.77 });
        }
    }

    pub fn discovery(&mut self, ctx: &mut Ctx<Ride>) {
        self.score.discovery(&mut ctx.audio);
    }

    pub fn enter(&mut self, ctx: &mut Ctx<Ride>) {
        use Page::*;
        self.weather(ctx);
        let r = &ctx.game.book.run;
        let a = &mut ctx.audio;
        let p = r.page;
        if let Some(id) = self.snow {
            a.set_volume_over(id, Self::snow_volume(r), 435);
        }
        if r.in_post_room() {
            if let Some(id) = self.rain {
                a.set_volume_over(id, 0.052, 435);
            }
        } else if matches!(self.phase, Letter | Delivery | Thanks) {
            if let Some(id) = self.rain {
                a.set_volume_over(id, 0.21, 435);
            }
        }
        if p == Approach {
            if let Some(id) = self.rain {
                a.set_volume_over(id, 0.21, 650);
            }
        }
        self.clear_cues(a);
        self.drive.enter(a, r, self.phase);
        let ending = ctx
            .game
            .book
            .album
            .christmas
            .filter(|_| p == End && !r.chapter);
        if ending.is_some() {
            self.score.stop(a);
        } else {
            self.score.enter(a, r, self.phase);
        }
        let coastal = r.location().coastal();
        layer(
            &mut self.wind,
            a,
            matches!(
                p,
                Road | Lift | Flight | Radio | Reply | Encounter | Souvenir | Approach | Landing
            ),
            "aloft",
            Bus::AMBIENCE,
            0.,
        );
        let water = match p {
            Flight | Radio | Reply => r.sea_leg(),
            Encounter | Souvenir => r.chart.via != Some(crate::crossing::Site::Theatre),
            Road | Runway | Approach | Landing | Postcard | Lift => coastal,
            _ => false,
        };
        layer(&mut self.surf, a, water, "coastline", Bus::AMBIENCE, 0.);
        let (room, gain, pitch) = r.at.post_room();
        layer(
            &mut self.room,
            a,
            r.in_post_room(),
            room,
            Bus::AMBIENCE,
            gain,
        );
        if let Some(id) = self.room {
            a.set_pitch_over(id, pitch, 155);
        }
        layer(
            &mut self.street,
            a,
            !r.in_post_room()
                && !matches!(
                    p,
                    Flight
                        | Radio
                        | Reply
                        | Encounter
                        | Souvenir
                        | Lift
                        | End
                        | Landing
                        | Approach
                        | Press
                        | Porch
                        | Promise
                ),
            "street",
            Bus::AMBIENCE,
            if p == Road { 0.24 } else { 0.17 },
        );
        if let Some(id) = self.street {
            let gain = if p == Road { 0.24 } else { 0.17 };
            a.set_volume_over(id, gain, 300);
        }
        let entering = self.phase != Parked;
        if entering {
            let centre = ctx.settings.game.centred_cues;
            match p {
                Lift => self.effects.push(spot(a, "air", 0., -1., 0.20, 1.1)),
                Landing => self
                    .effects
                    .push(one(a, "slipstream", Bus::AMBIENCE, 0.172, 1.29, 0.)),
                Radio => self
                    .effects
                    .push(one(a, "tunein", Bus::EFFECTS, 0.198, 1., 0.)),
                Reply => self.effects.extend(landmarks::answer(a, r, centre)),
                SantaMoment => {
                    let key = match r.at {
                        City::Tokyo => "santa_claw",
                        City::Manila => "santa_mic",
                        City::Istanbul => "santa_dice",
                        City::Vienna => "santa_paper",
                        City::Montreal => "santa_rink",
                        _ => unreachable!("Santa moment city"),
                    };
                    self.effects.push(one(a, key, Bus::EFFECTS, 0.28, 1., 0.));
                }
                Encounter => self.welcome_stop(a, r, centre),
                Postcard | Home => self.effects.push(spot(a, "chime", 0., 1., 0.32, 1.)),
                _ => {}
            }
            self.post_arrival(ctx);
            self.delivery_followthrough(ctx);
        }
        self.phase = p;
        if let Some(night) = ending {
            self.at_home(ctx, night, false);
        }
        if p == Approach && entering {
            if let Some(signal) = ctx.game.book.album.signal() {
                self.playback.play(ctx, signal)
            }
        }
        self.air(&mut ctx.audio, &ctx.game.book.run, 1., 0);
        if matches!(p, Souvenir | Home | Thanks) && (entering || !ctx.game.book.run.at_receipt()) {
            self.recall(ctx);
        }
    }

    pub fn shift(&mut self, ctx: &mut Ctx<Ride>, old: u8) {
        let r = &ctx.game.book.run;
        self.drive.shift(&mut ctx.audio, r, old);
        self.motion(ctx, 0.);
    }
    pub fn level(&mut self, ctx: &mut Ctx<Ride>) {
        let up = ctx.game.book.run.high;
        self.effects.retain(|&h| ctx.audio.is_playing(h));
        // One short shimmer, even when the player changes level repeatedly.
        if self.effects.is_empty() {
            self.effects.push(one(
                &mut ctx.audio,
                "slipstream",
                Bus::AMBIENCE,
                0.22,
                if up { 1.28 } else { 0.9 },
                0.,
            ));
        }
        self.motion(ctx, 0.);
    }

    pub fn resume_approach(&mut self, ctx: &mut Ctx<Ride>) {
        let r = &ctx.game.book.run;
        if r.page == Page::Approach {
            for id in [self.wind, self.surf].into_iter().flatten() {
                ctx.audio.set_volume_over(id, 0., 0);
            }
            self.air(&mut ctx.audio, r, 1., 680);
            self.score.ease_in(&mut ctx.audio);
        }
    }

    fn air(&self, a: &mut Audio, r: &crate::Run, space: f32, fade: u32) {
        use Page::*;
        let h = r.altitude();
        let speed = r.speed as f32 / 4.;
        let talk = if matches!(r.page, Radio | Reply) {
            0.41
        } else {
            1.
        };
        if let Some(wind) = self.wind {
            let gust = (r.elapsed as f32 * 0.38).sin() * 0.018
                + r.gust() * (0.065 + 0.024 * (r.elapsed as f32 * 1.7).sin());
            let gain = match r.page {
                Road => {
                    let roll =
                        ramp(r.elapsed, 0., 2.3) * ramp(r.duration().unwrap() - r.elapsed, 0., 2.4);
                    (0.087 + speed * 0.084) * roll
                }
                Encounter | Souvenir => 0.066,
                Approach => 0.083 + gust * 0.32,
                Landing => 0.04 + 0.16 * ramp(CONTACT - r.elapsed, 0., CONTACT),
                Lift => 0.071 + 0.3 * ramp(r.elapsed, 0., 3.) - h * 0.124,
                _ => 0.126 + 0.086 * h + 0.061 * speed + gust,
            };
            let room = match r.page {
                Road => 0.86,
                Flight | Radio | Reply => 0.69,
                _ => 1.,
            };
            a.set_volume_over(wind, gain * talk * space * room, fade.max(186));
            a.set_pitch_over(wind, 0.7 + speed * 0.38 + h * 0.23, 178);
        }
        if let Some(water) = self.surf {
            let gain = match r.page {
                Lift => 0.258 - 0.205 * h,
                Landing => 0.167 + 0.14 * ramp(r.elapsed, 0., CONTACT),
                Approach => 0.158,
                Postcard | Runway => 0.238,
                Road => 0.137,
                Encounter | Souvenir => 0.16,
                _ => (0.108 - 0.053 * h).max(0.018),
            };
            a.set_volume_over(water, gain * talk, fade.max(250));
            a.set_pitch_over(water, 1.01 - 0.26 * h, 240);
        }
    }

    fn motion(&mut self, ctx: &mut Ctx<Ride>, dt: f64) {
        let r = &ctx.game.book.run;
        let gap = landmarks::Passing::space(r);
        self.drive.update(&mut ctx.audio, r, dt, gap);
        self.air(&mut ctx.audio, r, gap, 0);
        self.score_balance(ctx);
    }

    pub fn score_balance(&mut self, ctx: &mut Ctx<Ride>) {
        let score = if ctx.commentary_speaking() || ctx.speech_busy() {
            0.62
        } else {
            1.
        };
        self.score.make_room(&mut ctx.audio, score);
    }

    pub fn music_time(&mut self, dt: f64) {
        self.score.tick(dt);
    }

    pub fn interact(ctx: &mut Ctx<Ride>) {
        let r = &ctx.game.book.run;
        if matches!(r.page, Page::Gift | Page::Place) {
            let key = if r.page == Page::Gift {
                ["post_paper", "doorbell", "wash"][r.cursor]
            } else {
                ["post_tap", "mallet", "knock"][r.cursor]
            };
            one(&mut ctx.audio, key, Bus::EFFECTS, 0.205, 1., 0.);
            return;
        }
        if r.page != Page::Delivery || r.returning() {
            return;
        }
        let (key, pitch) = match r.at {
            City::Vienna => ("chime", [0.66, 0.83, 1.][r.cursor]),
            City::Honolulu => (["bell", "step_stone1", "chest_open"][r.cursor], 1.),
            City::Tokyo | City::NewYork | City::Manila => {
                ("chest_open", 0.94 + r.cursor as f32 * 0.09)
            }
            _ => ("block", 0.82 + r.cursor as f32 * 0.12),
        };
        let side = if ctx.settings.game.centred_cues {
            0.
        } else {
            r.cursor as f32 - 1.
        };
        spot(&mut ctx.audio, key, side, 1., 0.43, pitch);
    }

    pub fn tick(&mut self, ctx: &mut Ctx<Ride>, before: f64, dt: f64) {
        let r = &ctx.game.book.run;
        let a = &mut ctx.audio;
        let centred = ctx.settings.game.centred_cues;
        self.passing.update(a, r, before, dt, centred);
        if r.tasman_signal() && before < 4. && r.elapsed >= 4. {
            one(a, "doorbell", Bus::EFFECTS, 0.115, 0.76, 0.);
        }
        let cues: &[(f64, &str, f32, f32, f32, f32)] = match r.page {
            Page::Reunion => &[
                (0.18, "step_stone1", -3., 3., 0.62, 1.06),
                (0.51, "step_stone2", -2., 2., 0.65, 0.98),
                (0.89, "step_stone1", -1., 1., 0.7, 1.02),
                (1.35, "chest_open", -0.6, 1., 0.85, 0.8),
                (1.46, "hinge", 0., 1., 0.48, 0.92),
                (1.94, "bell", 0.5, 1., 0.36, 1.),
                (3.23, "block", 3., 4., 0.34, 1.2),
                (3.68, "step_stone2", 3., 3., 0.6, 0.74),
                (4.17, "step_stone1", 2., 2., 0.66, 0.81),
                (4.64, "step_stone2", 1., 1., 0.7, 0.73),
            ],
            Page::Lift => &[
                (EXTEND_LEFT, "spike_up", -1.8, -0.6, 0.54, 0.73),
                (EXTEND_RIGHT, "spike_up", 1.8, -0.6, 0.54, 0.79),
                (LOCK, "block", 0., -0.4, 0.54, 0.95),
            ],
            Page::Landing => &[
                (RETRACT_RIGHT, "spike_up", 1.45, 0.8, 0.32, 1.12),
                (RETRACT_LEFT, "spike_up", -1.45, 0.8, 0.32, 1.06),
                (WHEELS_DOWN, "block", 0., -0.45, 0.47, 0.82),
            ],
            _ => &[],
        };
        if r.page == Page::Road && before < 1.58 && r.elapsed >= 1.58 {
            let layer = match r.at {
                City::Vienna => Some(("coach", 0.24)),
                City::London => Some(("bus", 0.265)),
                _ => None,
            };
            if let Some((key, volume)) = layer {
                self.effects
                    .push(one(a, key, Bus::AMBIENCE, volume, 1., 0.));
            }
        }
        if r.page == Page::Lift && before < LOCK && r.elapsed >= LOCK {
            self.effects
                .push(one(a, "slipstream", Bus::AMBIENCE, 0.21, 1., 0.));
        }
        if r.page == Page::Landing && before < CONTACT && r.elapsed >= CONTACT {
            self.effects.push(one(a, "contact", BIKE, 0.37, 1., 0.));
            self.effects.push(one(a, "block", BIKE, 0.105, 0.68, 0.));
        }
        if r.page == Page::Reunion && before < 4.85 && r.elapsed >= 4.85 {
            let family = a.start_with(
                "family",
                Bus::MUSIC,
                Start {
                    volume: 0.43,
                    ..Start::ONCE
                },
            );
            if ctx.game.touring.is_some() {
                self.effects.push(family);
            }
        }
        for &(time, key, x, y, gain, pitch) in cues {
            if before < time && r.elapsed >= time {
                let id = spot(a, key, if centred { 0. } else { x }, y, gain, pitch);
                if r.page != Page::Reunion || ctx.game.touring.is_some() {
                    self.effects.push(id);
                }
            }
        }
        self.motion(ctx, dt);
    }
}

pub fn orientation_setting() -> hearken::screens::SettingsRow<Ride> {
    use hearken::{
        menu::{Label, Menu, MenuItem},
        screens::{SettingsRow, SettingsScreen},
    };
    type Screen = SettingsScreen<Ride>;
    fn toggle(ctx: &mut Ctx<Ride>) {
        ctx.settings.game.centred_cues = !ctx.settings.game.centred_cues;
        ctx.save_settings();
    }
    SettingsRow::new("centred_cues", MenuItem::new(
        Label::dynamic(|_: &Screen, ctx: &Ctx<Ride>| ctx.tr(if ctx.settings.game.centred_cues {
            "Direction cues, centred"
        } else {"Direction cues, stereo"})),
        |s: &mut Screen, c: &mut Ctx<Ride>| { toggle(c); s.refresh(c,true); s.speak_current(c); }
    ).adjustable(|_,c,_| toggle(c)).help("Centre passing sounds, runners and delivery effects for one ear. Status gives the direction in words."))
}
