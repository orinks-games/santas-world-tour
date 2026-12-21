use hearken::{Ctx, Opened, Phase};
use serde::{Deserialize, Serialize};

use crate::Ride;

const SLOT: &str = "ride.json";

use crate::{
    delivery::Work,
    geography::{ROAD_MINUTES, START},
    progress::{Album, Ending},
    radio::{Call, Kit, Memory},
    weather::Weather,
    City,
};
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Page {
    #[default]
    Parked,
    Welcome,
    Bike,
    Press,
    Pack,
    Radio,
    Reply,
    Encounter,
    Souvenir,
    Road,
    Letter,
    Gift,
    Place,
    Reunion,
    Route,
    Delivery,
    DeliveryFinish,
    Thanks,
    Home,
    Runway,
    Lift,
    Flight,
    Approach,
    Landing,
    Postcard,
    End,
    SantaMoment,
    SantaReply,
    Porch,
    Promise,
}

impl Phase for Page {
    fn name(self) -> &'static str {
        match self {
            Self::Parked => "parked",
            Self::Welcome => "welcome",
            Self::Pack => "pack",
            Self::Radio => "radio",
            Self::Reply => "reply",
            Self::Encounter => "encounter",
            Self::Souvenir => "souvenir",
            Self::Bike => "bike",
            Self::Press => "press",
            Self::Road => "road",
            Self::Letter => "letter",
            Self::Gift => "gift",
            Self::Place => "place",
            Self::Reunion => "reunion",
            Self::Route => "route",
            Self::Delivery => "delivery",
            Self::DeliveryFinish => "delivery_finish",
            Self::Thanks => "thanks",
            Self::Home => "home",
            Self::Runway => "runway",
            Self::Lift => "lift",
            Self::Flight => "flight",
            Self::Approach => "approach",
            Self::Landing => "landing",
            Self::Postcard => "postcard",
            Self::SantaMoment => "santa_moment",
            Self::SantaReply => "santa_reply",
            Self::Porch => "porch",
            Self::Promise => "promise",
            Self::End => "ending",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub page: Page,
    pub at: City,
    pub target: City,
    pub speed: u8,
    pub cursor: usize,
    pub hint: Option<usize>,
    /// Seconds at normal cruise for travel, real seconds for staged scenes.
    pub elapsed: f64,
    pub visited: Vec<City>,
    #[serde(default)]
    pub chapter: bool,
    #[serde(default)]
    pub work: Work,
    #[serde(default)]
    pub utc: i32,
    #[serde(default)]
    pub kilometres: u32,
    #[serde(default)]
    pub delivered: Vec<City>,
    #[serde(default)]
    pub seed: u32,
    #[serde(default)]
    pub kit: Kit,
    pub call: Option<Call>,
    #[serde(default)]
    pub calls: Vec<Memory>,
    pub ending: Option<Ending>,
    #[serde(default)]
    pub high: bool,
    #[serde(default)]
    pub aurora: bool,
    #[serde(default)]
    pub chart: crate::crossing::Chart,
    #[serde(default)]
    pub round: crate::season::Round,
    #[serde(default)]
    pub echoes: Vec<crate::crossing::Echo>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replies: Vec<crate::adventure::Card>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desk: Option<crate::desk::Desk>,
    #[serde(default)]
    pub(crate) santa: crate::santa::Story,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) delivery_story: Option<crate::delivery_story::DeliveryStory>,
}
impl Run {
    pub fn routes(&self) -> &'static [City] {
        if self.aurora && self.at == City::London {
            &[City::NewYork, City::Montreal, City::Reykjavik]
        } else {
            self.at.port().routes
        }
    }

    pub fn sea_leg(&self) -> bool {
        use City::*;
        matches!(
            self.target,
            Auckland | Sydney | Manila | Tokyo | Reykjavik | Honolulu
        ) || matches!(self.at, London | Reykjavik)
    }

    pub fn active(&self) -> bool {
        self.page != Page::Parked
    }

    pub fn moving(&self) -> bool {
        matches!(self.page, Page::Road | Page::Flight)
    }

    pub fn rate(&self) -> f64 {
        if !self.moving() {
            return 1.;
        }
        let cruise = 0.5 + 0.25 * f64::from(self.speed);
        if self.high && self.page == Page::Flight {
            1.3 * cruise
        } else {
            cruise
        }
    }

    pub fn duration(&self) -> Option<f64> {
        Some(match self.page {
            Page::Road if self.at == City::Auckland => 24.,
            Page::Road => 15.,
            Page::Lift => 7.5,
            Page::Landing => crate::travel::LANDING_SECS,
            Page::Flight => self.flight_seconds(),
            Page::Reunion => 6.8,
            _ => return None,
        })
    }

    pub fn time(&self) -> i32 {
        let minutes = match self.page {
            Page::Road => ROAD_MINUTES,
            Page::Flight | Page::Radio | Page::Reply | Page::Encounter | Page::Souvenir => {
                self.flight_minutes(self.target)
            }
            _ => 0,
        };
        // A tiny tolerance keeps a resumed waypoint on the same minute
        // even if elapsed/duration differs by one floating-point bit.
        self.utc + (self.progress() * f64::from(minutes) + 1e-9).floor() as i32
    }

    pub fn location(&self) -> City {
        if self.on_site()
            || matches!(self.page, Page::Approach | Page::Landing)
            || (matches!(self.page, Page::Flight | Page::Radio | Page::Reply)
                && self.fraction() >= 0.5)
        {
            self.target
        } else {
            self.at
        }
    }

    pub fn fraction(&self) -> f32 {
        self.progress() as f32
    }

    pub fn progress(&self) -> f64 {
        if self.on_site() {
            return self.site_fraction();
        }
        if matches!(self.page, Page::Radio | Page::Reply) {
            return 0.5;
        }
        self.duration()
            .map_or(0., |t| (self.elapsed / t).clamp(0., 1.))
    }

    pub fn change(&mut self, page: Page) {
        self.page = page;
        self.elapsed = 0.;
        self.cursor = 0;
        self.hint = None;
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Book {
    pub run: Run,
    pub cards: Vec<City>,
    pub chapters: u32,
    #[serde(default)]
    pub album: Album,
    #[serde(default, skip_serializing_if = "crate::adventure::Errands::is_empty")]
    pub errands: crate::adventure::Errands,
}

impl Book {
    pub fn start(&mut self, chapter: bool) {
        self.errands.open = None;
        self.errands.open_side = None;
        let round = self.postbag(chapter);
        self.album.started = self.album.started.wrapping_add(1);
        self.run = Run {
            round,
            seed: self.album.started,
            aurora: self.album.runners && !chapter,
            page: Page::Welcome,
            chapter,
            delivery_story: (!chapter).then(crate::delivery_story::DeliveryStory::default),
            utc: START,
            speed: 2,
            target: City::Sydney,
            visited: vec![City::Auckland],
            ..Run::default()
        };
    }

    pub fn collect(&mut self, city: City) {
        if !self.cards.contains(&city) {
            self.cards.push(city);
        }
    }

    fn valid(&self) -> bool {
        let r = &self.run;
        r.desk.map_or(r.page != Page::Press, |d| d.valid(r))
            && self.errands.valid(r, self.album.christmas)
            && r.crossing_valid()
            && r.santa.valid(r)
            && r.delivery_story.is_none_or(|story| story.valid(r))
            && (r.page != Page::DeliveryFinish
                || (r.has_delivery_finish() && !r.delivered.contains(&r.at)))
            && self.mail_valid()
            && self.album.lamp_valid()
            && self
                .album
                .christmas
                .is_none_or(|c| c.valid() && self.album.endings.contains(&c.ending))
            && crate::crossing::Echo::valid_set(&self.album.echoes, false)
            && r.speed <= 4
            && (!r.active()
                || (r.visited.first() == Some(&City::Auckland)
                    && r.visited.last() == Some(&r.at)
                    && r.utc >= START))
            && (r.at == City::Auckland
                || !matches!(r.page, Page::Gift | Page::Place | Page::Reunion))
            && self.cards.len() <= crate::geography::WEATHER_CITIES.len()
            && (0..7200).contains(&r.utc)
            && r.kilometres < 100_000
            && r.visited.len() <= crate::geography::WEATHER_CITIES.len() + 1
            && r.delivered.len() <= crate::geography::WEATHER_CITIES.len()
            && r.calls.len() <= 8
            && (!matches!(r.page, Page::Radio | Page::Reply) || r.call.is_some())
            && (r.page != Page::Reply || r.calls.last().is_some_and(|m| Some(m.call) == r.call))
            && (r.page != Page::Route || !r.routes().is_empty())
            && (r.page != Page::Delivery
                || r.at_desk()
                || r.at.task().is_some_and(|task| task.valid(r.work)))
            && r.cursor < r.options().len().max(1)
            && r.hint.is_none_or(|h| h < 3)
            && r.elapsed.is_finite()
            && r.elapsed >= 0.
            && r.elapsed <= r.duration().unwrap_or_default()
    }
}

#[derive(Default)]
pub struct World {
    pub book: Book,
    // Workshop scenes borrow the normal controls, art and sound. The tour
    // is put away here so no path, including process shutdown, saves a replay.
    pub(crate) touring: Option<Book>,
    pub(crate) journal_position: Option<(&'static str, usize)>,
    pub weather: Weather,
    pub save_failed: bool,
    pub(crate) discard_on_exit: bool,
    pub(crate) formats: crate::text::Formats,
    pub(crate) parts: std::collections::HashMap<String, std::sync::Arc<[u8]>>,
    pub(crate) story_clips: Option<Box<dyn hearken::audio::ClipSource>>,
    pub(crate) story_reading: Option<crate::voices::story::Reading>,
    pub(crate) pip_followup: Option<String>,
    pub(crate) missing_audio: bool,
    // Leave even the byte layout of older saves alone when only browsing.
    last_saved: Option<Book>,
    loaded: bool,
    protected: bool,
}

pub fn load(ctx: &mut Ctx<Ride>) {
    if ctx.game.loaded {
        return;
    }
    ctx.game.loaded = true;
    let loaded = match ctx.vault.read(SLOT) {
        Opened::Missing => return,
        Opened::Plain(data) | Opened::Sealed(data) | Opened::Legacy(data) => {
            serde_json::from_slice::<Book>(&data)
                .ok()
                .map(|mut b| {
                    // Upgrade a saved short chapter from the first milestone.
                    if b.run.active() && b.run.utc == 0 {
                        b.run.chapter = true;
                        b.run.utc = START;
                        if b.cards.contains(&City::Auckland) {
                            b.run.delivered.push(City::Auckland);
                        }
                    }
                    b
                })
                .filter(Book::valid)
        }
        _ => None,
    };
    if let Some(book) = loaded {
        ctx.game.last_saved = Some(book.clone());
        ctx.game.book = book;
    } else {
        // Never overwrite a damaged save or one made by an incompatible build.
        ctx.game.protected = true;
        ctx.game.save_failed = true;
        ctx.say_queued(
            "I could not read your saved trip. The file is untouched. Changes cannot be saved.",
        );
    }
}

pub fn save(ctx: &mut Ctx<Ride>) {
    if !ctx.game.loaded || ctx.game.protected || ctx.game.touring.is_some() {
        return;
    }
    if !at_risk(ctx) {
        ctx.game.save_failed = false;
        return;
    }
    let success =
        serde_json::to_vec(&ctx.game.book).is_ok_and(|bytes| ctx.vault.write(SLOT, &bytes).is_ok());
    if !success && !ctx.game.save_failed {
        ctx.say_queued("Could not save. Check the free space and permissions on your drive.");
    } else if success && ctx.game.save_failed {
        ctx.say_queued("Trip saved.");
    }
    if success {
        ctx.game.last_saved = Some(ctx.game.book.clone());
    }
    ctx.game.save_failed = !success;
}

pub(crate) fn at_risk(ctx: &Ctx<Ride>) -> bool {
    let book = ctx.game.touring.as_ref().unwrap_or(&ctx.game.book);
    ctx.game.last_saved.as_ref().map_or_else(
        || book != &Book::default(),
        |saved| saved != book,
    )
}

pub(crate) fn save_status(ctx: &Ctx<Ride>) -> Option<String> {
    if !ctx.game.save_failed {
        return None;
    }
    let warning = if ctx.game.protected {
        "Saving unavailable. The unreadable save is untouched."
    } else {
        "Saving unavailable. Changes are held for this session only."
    };
    let checkpoint = match &ctx.game.last_saved {
        Some(saved) if !saved.run.active() => ctx.tr("The last safe save is at the title."),
        Some(saved) => crate::line(
            ctx,
            "Last safe point. {scene} {clock}",
            &[("scene", saved.run.heading(ctx)), ("clock", saved.run.local_text(ctx))],
        ),
        None => ctx.tr("There is no readable saved trip to return to."),
    };
    Some([ctx.tr(warning), checkpoint].join(" "))
}
