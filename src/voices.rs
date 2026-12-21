//! Pip runs through Hearken. Optional recorded readings use the same stop,
//! pause and ducking path. The game contains no voice-service client.
use crate::desk::production::{self, Production};
use crate::{geography::WEATHER_CITIES, radio::Call, Ctx, Page, Ride, Run, World};
use hearken::{audio::Start, Bus, Commentary, EventPriority, Line, NoCategory, Sound};
use std::{io::Read, path::Path, sync::Arc};
pub(crate) mod exchanges;
pub(crate) mod story;

#[cfg(feature = "kokoro")]
use hearken::voice::{HasVoiceSettings, Role, VoiceConfig, VoiceMode, VoiceSettings};
#[cfg(feature = "kokoro")]
pub const ROLES: &[Role] = &[Role {
    id: "pip",
    label: "Pip",
    default_voice: "bm_fable",
    sample: "Happy Christmas, Santa. The runners fold out for flight. Checked twice, naturally.",
}];
#[cfg(feature = "kokoro")]
impl HasVoiceSettings for crate::Preferences {
    fn voice_settings(&self) -> &VoiceSettings {
        &self.voice
    }
    fn voice_settings_mut(&mut self) -> &mut VoiceSettings {
        &mut self.voice
    }
}

pub use crate::pip::{fixed_lines, flight_note, BIKE, GREETING};
pub const SANTA: &str = "That bell has done a fair bit of travelling. Shall we put the kettle on?";

#[derive(serde::Serialize)]
pub struct Part {
    pub file: String,
    pub speaker: &'static str,
    pub text: &'static str,
}

impl Part {
    fn letter(city: crate::City) -> Self {
        let speakers = [
            "Maia", "Tui", "Jack", "Aki", "Luz", "Eleni", "Otto", "Bea", "Sam", "Jo", "Nell",
            "Kai", "Sól", "Amina", "Jules", "Joana", "Marisol",
        ];
        Self {
            file: if city == crate::City::Nairobi {
                "letter-nairobi-kitchen.wav".into()
            } else {
                format!("letter-{city:?}.wav").to_lowercase()
            },
            speaker: speakers[city as usize],
            text: city.place().letter,
        }
    }
    fn call(c: Call) -> Self {
        let script = c.script();
        Self {
            file: format!("radio-{c:?}.wav").to_lowercase(),
            speaker: script.who,
            text: script.words,
        }
    }
    fn southern_reply(second: bool) -> Self {
        Self {
            file: format!(
                "radio-southerngarden-{}.wav",
                if second { "bench" } else { "bells" }
            ),
            speaker: "Narrator",
            text: Call::SouthernGarden.script().replies[usize::from(second)],
        }
    }
    fn santa() -> Self {
        Self {
            file: "santa-home.wav".to_owned(),
            speaker: "Santa",
            text: SANTA,
        }
    }
}

pub fn script() -> Vec<Part> {
    use Call::*;
    WEATHER_CITIES
        .map(Part::letter)
        .into_iter()
        .chain(
            [
                Beacon,
                Tracker,
                Garden,
                Toymaker,
                Atlantic,
                Whales,
                Kite,
                SouthernGarden,
            ]
            .map(Part::call),
        )
        .chain([false, true].map(Part::southern_reply))
        .chain([Part::santa()])
        .chain(crate::santa::parts())
        .chain(
            crate::desk::takes()
                .into_iter()
                .filter_map(|take| take.part()),
        )
        .collect()
}

pub fn story_files() -> impl Iterator<Item = &'static str> {
    story::files()
}

pub fn valid_story_wave(audio: &[u8]) -> bool {
    story::valid_wave(audio).is_some()
}

fn reading(r: &Run) -> Option<Part> {
    match r.page {
        Page::Letter | Page::Delivery if r.returning() => None,
        Page::Letter | Page::Gift | Page::Place | Page::Delivery => Some(Part::letter(r.at)),
        Page::Radio | Page::Reply => r.call.filter(|c| *c != Call::Aurora).map(Part::call),
        Page::Home => Some(Part::santa()),
        _ => None,
    }
}

fn recorded_scene(r: &Run) -> Option<Part> {
    if let Some(part) = r.santa_part() {
        return Some(part);
    }
    match r.page {
        Page::Letter if !r.returning() => Some(Part::letter(r.at)),
        Page::Radio => r.call.filter(|c| *c != Call::Aurora).map(Part::call),
        Page::Reply if r.call == Some(Call::SouthernGarden) => {
            r.calls.last().map(|m| Part::southern_reply(m.second))
        }
        _ => None,
    }
}

impl World {
    /// Read known mono PCM performances with a bounded file size and duration.
    pub fn with_performances(dir: &Path) -> Self {
        Self::load_performances(|name| {
            let mut data = Vec::new();
            std::fs::File::open(dir.join(name))
                .ok()?
                .take(2_304_045)
                .read_to_end(&mut data)
                .ok()?;
            Some(Arc::from(data))
        })
    }

    fn load_performances(mut read: impl FnMut(&str) -> Option<Arc<[u8]>>) -> Self {
        let mut world = World::default();
        for part in script() {
            if let Some(data) = read(&part.file).filter(|data| part.accepts(data)) {
                world.parts.insert(part.file, data);
            }
        }
        world
    }

    #[cfg(any(feature = "packed-audio", ride_packed_audio))]
    pub fn for_player() -> Self {
        use hearken::audio::{ClipSource, PackedClips};
        let Some(mut pack) = PackedClips::beside_game() else {
            let mut world = Self::default();
            world.missing_audio = true;
            return world;
        };
        let mut world = Self::load_performances(|file| {
            pack.load(&format!("performances/{}", file.trim_end_matches(".wav")))
        });
        if let Some(ident) = pack
            .load(production::MASTER.trim_end_matches(".wav"))
            .filter(|bytes| production::pcm(bytes))
        {
            world.parts.insert(production::MASTER.into(), ident);
        } else {
            world.missing_audio = true;
        }
        world.story_clips = Some(Box::new(pack));
        world
    }

    #[cfg(not(any(feature = "packed-audio", ride_packed_audio)))]
    pub fn for_player() -> Self {
        let root = std::env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(Path::to_owned));
        let dir = root
            .as_ref()
            .map(|p| p.join("performances"))
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| "performances".into());
        let mut world = Self::with_performances(&dir);
        if let Some(root) = root.as_deref() {
            world.story_clips = Some(Box::new(hearken::audio::LooseClips::at(root)));
        }
        if let Some(bytes) = root.as_deref().and_then(production::master) {
            world.parts.insert(production::MASTER.into(), bytes);
        }
        world
    }
}

impl Part {
    pub fn accepts(&self, data: &[u8]) -> bool {
        let seconds =
            if self.speaker == "Santa's party" || self.file.starts_with("radio-southerngarden") {
                24.
            } else {
                20.
            };
        wav_seconds(data).is_some_and(|length| length <= seconds)
    }
}

// The import specification uses a canonical 44 byte PCM header. The provided
// conversion command strips metadata chunks to keep validation deterministic.
pub(crate) fn wav_seconds(data: &[u8]) -> Option<f64> {
    if data.len() < 46
        || data.get(..4)? != b"RIFF"
        || data.get(8..16)? != b"WAVEfmt "
        || data.get(20..24)? != [1, 0, 1, 0]
        || data.get(34..40)? != b"\x10\x00data"
    {
        return None;
    }
    let num = |i: usize| u32::from_le_bytes(data[i..i + 4].try_into().unwrap());
    let hz = num(24);
    let bytes = num(40);
    if num(4) as usize != data.len() - 8
        || num(16) != 16
        || data[32..34] != [2, 0]
        || !(16000..=48000).contains(&hz)
        || num(28) != 2 * hz
        || bytes as usize != data.len() - 44
        || !bytes.is_multiple_of(2)
        || bytes > 48 * hz
    {
        return None;
    }
    Some(bytes as f64 / (2. * hz as f64))
}

// A cold model can take several seconds to say the first line. Only use
// a pre-rendered WAV for the exact words, voice and rate we baked.
#[cfg(feature = "kokoro")]
fn cached(voice: &VoiceSettings, text: &str) -> Option<&'static [u8]> {
    if voice.mode != VoiceMode::Ai
        || voice.rate() != 1.
        || voice.voice_for("pip", ROLES) != "bm_fable"
    {
        return None;
    }
    static SCRIPT: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    let lines = SCRIPT.get_or_init(|| {
        serde_json::from_str(include_str!("../pip/script.json")).expect("built-in Pip script")
    });
    let (id, _) = lines.iter().find(|(_, cue)| cue == text)?;
    macro_rules! clips {
        ($($name:literal),*) => {
            match id.as_str() {
                $($name => Some(&include_bytes!(concat!("../pip/", $name, ".wav"))[..]),)*
                _ => None
            }
        }
    }
    clips!(
        "welcome",
        "bike",
        "returning",
        "again",
        "north",
        "gate",
        "crawl",
        "fast",
        "bell",
        "lamp",
        "engine",
        "map",
        "label",
        "book",
        "cloud",
        "lunch",
        "home",
        "againsea",
        "canal",
        "tune",
        "ships",
        "wire",
        "twice",
        "once",
        "tiles",
        "show",
        "loft",
        "bowl",
        "print",
        "strings",
        "track",
        "rewind",
        "jetty",
        "theatre",
        "windows",
        "station",
        "studio",
        "auckland",
        "wellington",
        "sydney",
        "tokyo",
        "manila",
        "istanbul",
        "vienna",
        "london",
        "newyork",
        "montreal",
        "vancouver",
        "honolulu",
        "reykjavik",
        "visit-auckland",
        "visit-wellington",
        "visit-sydney",
        "visit-tokyo",
        "visit-manila",
        "visit-istanbul",
        "visit-vienna",
        "visit-london",
        "visit-newyork",
        "visit-montreal",
        "visit-vancouver",
        "visit-honolulu",
        "visit-reykjavik",
        "city-auckland",
        "city-wellington",
        "city-sydney",
        "city-tokyo",
        "city-manila",
        "city-istanbul",
        "city-vienna",
        "city-london",
        "city-newyork",
        "city-montreal",
        "city-vancouver",
        "city-honolulu",
        "city-reykjavik",
        "greywater",
        "lobby",
        "echo",
        "pencil",
        "chorus"
    )
}

#[cfg(feature = "kokoro")]
fn fixed_clip(ctx: &Ctx<Ride>, text: &str) -> Option<&'static [u8]> {
    if ctx.translator.is_english() && audible(ctx) {
        cached(&ctx.settings.game.voice, text)
    } else {
        None
    }
}

#[cfg(not(feature = "kokoro"))]
fn fixed_clip(_: &Ctx<Ride>, _: &str) -> Option<&'static [u8]> {
    None
}

#[cfg(feature = "kokoro")]
mod native;
mod pip_dialogue;
#[cfg(all(test, feature = "kokoro"))]
mod parcel_tests;
#[cfg(feature = "kokoro")]
use native::Pilot;
#[cfg(not(feature = "kokoro"))]
type Pilot = dyn Commentary<Ride>;

struct Cast {
    pip: Option<Box<Pilot>>,
    station: Production,
    // The opening beats and the press line defer a control prompt. Clearing the
    // commentary (F2, help, pause, an action) also cancels this prompt.
    prompt: Option<Page>,
    pending_pip: Option<pip_dialogue::Brief>,
    story_followup: Option<String>,
    performance: Option<Sound>,
}
impl Commentary<Ride> for Cast {
    fn speak(&mut self, ctx: &mut Ctx<Ride>, line: Line<NoCategory>) {
        if line.speaker == story::ROLE {
            let Some(reading) = ctx.game.story_reading.take() else {
                return;
            };
            self.play_reading(ctx, line.text, reading);
            return;
        }
        if line.speaker == production::ROLE {
            self.stop(ctx);
            let live = line.key.is_none();
            if let Some(desk) = desk_for(ctx, line.key.as_deref()) {
                self.performance = self.station.start(ctx, desk);
                self.prompt = live.then_some(Page::Press);
            } else {
                ctx.say(line.text);
            }
            return;
        }
        let pip = line.speaker == "pip";
        if pip {
            if let Some(following) = ctx.game.pip_followup.take() {
                self.stop(ctx);
                self.pending_pip = Some((line, following));
                return;
            }
        }
        // The workshop can be opened from the journal during an intro.
        // A hint requested there mustn't release that covered page's prompt.
        let scene = recorded_scene(&ctx.game.book.run).filter(|p| p.file == line.speaker);
        let prompt = (scene.is_some()
            || (pip
                && matches!(ctx.game.book.run.page, Page::Welcome | Page::Bike)
                && line.text == ctx.game.book.run.opening())
            || (pip && ctx.game.book.run.quay_clearance() && line.text == crate::pip::CLEARANCE))
        .then_some(ctx.game.book.run.page);
        let clip = if pip {
            fixed_clip(ctx, &line.text).map(Arc::from)
        } else {
            ctx.game.parts.get(&line.speaker).cloned()
        };
        if let Some(bytes) = clip {
            self.stop(ctx);
            let length = wav_seconds(&bytes).unwrap_or_default();
            let sound = ctx
                .audio
                .play_clip(&line.speaker, bytes, Bus::VOICE, Start::ONCE);
            if sound != Sound::NONE {
                ctx.hold_duck(length);
                self.performance = Some(sound);
                self.prompt = prompt;
                ctx.transcribe(
                    if let Some(part) = scene
                        .filter(|p| p.file.starts_with("radio-") || p.file.starts_with("letter-"))
                    {
                        format!("[voice] {}. {}", part.speaker, line.text)
                    } else if pip || prompt.is_some() {
                        format!("[voice] {}", line.text)
                    } else {
                        line.text
                    },
                );
                return;
            }
        }
        if pip {
            if let Some(v) = &mut self.pip {
                self.prompt = prompt;
                v.speak(ctx, line);
                return;
            }
        }
        self.prompt = prompt;
        ctx.say(line.text);
    }
    fn prime(&mut self, ctx: &mut Ctx<Ride>, lines: &[Line<NoCategory>]) {
        if let Some(v) = &mut self.pip {
            let live: Vec<_> = lines
                .iter()
                .filter(|l| fixed_clip(ctx, &l.text).is_none())
                .cloned()
                .collect();
            if !live.is_empty() {
                v.prime(ctx, &live);
            }
        }
    }
    fn update(&mut self, ctx: &mut Ctx<Ride>, dt: f64) {
        self.speak_pending_pip(ctx);
        if let Some(v) = &mut self.pip {
            v.update(ctx, dt);
        }
        if self.performance.is_some_and(|h| !ctx.audio.is_playing(h)) {
            self.performance = self.station.next(ctx);
        }
        if !self.is_speaking() {
            if let Some(followup) = self.story_followup.take().filter(|text| !text.is_empty()) {
                ctx.say_queued(followup);
            }
            if let Some(page) = self.prompt.take() {
                let run = &ctx.game.book.run;
                if run.page == page {
                    let prompt = if run.quay_clearance() {
                        [run.runway_brief(ctx), run.focus(ctx), run.instruction(ctx)].join(" ")
                    } else if !run.options().is_empty() {
                        [run.focus(ctx), run.instruction(ctx)].join(" ")
                    } else {
                        run.instruction(ctx)
                    };
                    self.exchange_after(ctx, prompt);
                }
            }
        }
    }
    fn stop(&mut self, ctx: &mut Ctx<Ride>) {
        self.prompt = None;
        self.pending_pip = None;
        self.story_followup = None;
        self.station.clear();
        if let Some(v) = &mut self.pip {
            v.stop(ctx);
        }
        if let Some(h) = self.performance.take() {
            ctx.audio.stop(h, 50);
        }
    }
    fn is_speaking(&self) -> bool {
        if self.pending_pip.is_some() {
            return true;
        }
        #[cfg(feature = "kokoro")]
        if self.pip.as_ref().is_some_and(|v| v.queued() > 0) {
            return true;
        }
        self.performance.is_some() || self.pip.as_ref().is_some_and(|v| v.is_speaking())
    }
    fn speakers(&self) -> Vec<String> {
        self.pip.as_ref().map(|v| v.speakers()).unwrap_or_default()
    }
    fn status(&self) -> Option<String> {
        self.pip.as_ref().and_then(|v| v.status())
    }
    fn reload(&mut self, ctx: &mut Ctx<Ride>) {
        if let Some(v) = &mut self.pip {
            v.reload(ctx);
        }
    }
}

pub fn install(ctx: &mut Ctx<Ride>) {
    if ctx.has_commentary() {
        return;
    }
    #[cfg(feature = "kokoro")]
    let pip: Option<Box<Pilot>> = {
        let mut config = VoiceConfig::new(ROLES);
        // Even a quick new game and an immediate repeat have to work.
        config.repeat_window_s = 0.;
        // Hearken's event recorder backs Headless tests and the stills tool.
        // Keep these in their temporary profile. A host-installed model would
        // start an asynchronous native loader, even for a single silent frame.
        // The player and the Kira listening tool use normal voice discovery.
        if ctx.audio.backend_name() == "recording" {
            config.voices = Some(ctx.paths.data_dir.join("voices"));
        }
        Some(Box::new(Pilot::new(ctx, config)))
    };
    #[cfg(not(feature = "kokoro"))]
    let pip = None;
    let station = Production::new(ctx.game.parts.remove(production::MASTER));
    ctx.set_commentary(Box::new(Cast {
        pip,
        station,
        performance: None,
        prompt: None,
        pending_pip: None,
        story_followup: None,
    }));
    prime(ctx);
}

fn audible(ctx: &Ctx<Ride>) -> bool {
    !ctx.settings.speech.braille_only
        && ctx.volume_percent(Bus::VOICE) > 0
        && ctx.volume_percent(Bus::MASTER) > 0
        && !ctx.audio.backend_name().to_lowercase().contains("silent")
}
pub fn prime(ctx: &mut Ctx<Ride>) {
    if !audible(ctx) || !ctx.translator.is_english() {
        return;
    }
    let mut r = ctx.game.book.run.clone();
    if !r.active() {
        r.seed = ctx.game.book.album.started.wrapping_add(1);
        r.aurora = ctx.game.book.album.runners;
    }
    let lines = [Page::Welcome, Page::Bike].map(|page| {
        r.page = page;
        Line::new("pip", r.message(ctx))
    });
    ctx.prime_commentary(&lines);
}

/// A requested reading. The reader always gets the text if the part is absent.
fn desk_for(ctx: &Ctx<Ride>, key: Option<&str>) -> Option<crate::desk::Desk> {
    let d = ctx.game.book.run.desk?;
    match key {
        Some(index) => d.history().get(index.parse::<usize>().ok()?).copied(),
        None => (ctx.game.book.run.page == Page::Press).then_some(d),
    }
}

/// The journal plays a past call without moving the current conversation.
/// Returning false lets the normal accessible announcement handle the page.
pub(crate) fn parcel(ctx: &mut Ctx<Ride>, history: Option<usize>) -> bool {
    if !ai(ctx) {
        return false;
    }
    let key = history.map(|v| v.to_string());
    let Some(d) = desk_for(ctx, key.as_deref()) else {
        return false;
    };
    if matches!(d, crate::desk::Desk::Filed(_)) || !Production::ready(ctx, d) {
        return false;
    }
    let mut line = Line::new(production::ROLE, d.text(ctx)).priority(EventPriority::Critical);
    line.key = key;
    ctx.stop_speech();
    ctx.commentate(line);
    true
}

pub fn read(ctx: &mut Ctx<Ride>) {
    if play_recorded_scene(ctx) {
        return;
    }
    if ctx.game.book.run.page != Page::Flight && exchanges::begin(ctx) {
        return;
    }
    if ctx.game.book.run.page != Page::Home && play_world_story(ctx) {
        return;
    }
    if ctx.game.book.run.page == Page::End && pip_dialogue::announce(ctx) {
        return;
    }
    let r = &ctx.game.book.run;
    let part = reading(r);
    if r.quay_clearance() {
        if ai(ctx) {
            ctx.commentate(Line::new("pip", crate::pip::CLEARANCE).priority(EventPriority::Critical));
        } else {
            ctx.say(r.message(ctx));
        }
        return;
    }
    if r.page == Page::Flight || r.page == Page::Encounter || r.at_desk() {
        let text = ctx.tr(if r.at_desk() {
            r.at.again().pip
        } else if r.on_site() {
            r.chart
                .activity
                .as_ref()
                .unwrap()
                .hint(r.chart.via.unwrap())
        } else {
            r.observation()
        });
        if ai(ctx) {
            ctx.commentate(Line::new("pip", text).priority(EventPriority::Critical));
        } else {
            ctx.say(text);
        }
        return;
    }
    let text = part
        .as_ref()
        .map_or_else(|| r.message(ctx), |p| ctx.tr(p.text));
    if part.is_none()
        && ai(ctx)
        && matches!(
            r.page,
            Page::Welcome
                | Page::Bike
                | Page::Pack
                | Page::Road
                | Page::Lift
                | Page::Landing
                | Page::Approach
                | Page::Radio
                | Page::End
        )
    {
        ctx.commentate(Line::new("pip", text).priority(EventPriority::Critical));
    } else if let Some(part) = part.filter(|p| p.text == text && allow_recorded_reading(ctx)) {
        ctx.commentate(Line::new(part.file, text));
    } else {
        ctx.say(text);
    }
}

fn allow_recorded_reading(ctx: &Ctx<Ride>) -> bool {
    #[cfg(feature = "kokoro")]
    if ctx.settings.game.voice.mode != VoiceMode::Ai {
        return false;
    }
    audible(ctx)
}

#[cfg(feature = "kokoro")]
fn ai(ctx: &Ctx<Ride>) -> bool {
    // Hearken queues critical lines while loading. Requiring a populated
    // speaker list here would skip Pip whenever New game is chosen quickly.
    ctx.translator.is_english()
        && ctx.settings.game.voice.mode == VoiceMode::Ai
        && audible(ctx)
        && ctx.commentary_status().is_none()
        && ctx.has_commentary()
}
#[cfg(not(feature = "kokoro"))]
fn ai(_ctx: &Ctx<Ride>) -> bool {
    false
}

fn play_recorded_scene(ctx: &mut Ctx<Ride>) -> bool {
    let Some(part) = recorded_scene(&ctx.game.book.run) else {
        return false;
    };
    // These files are ready to play even while Pip's model is loading.
    if !allow_recorded_reading(ctx)
        || !ctx.translator.is_english()
        || !ctx.has_commentary()
        || !ctx.game.parts.contains_key(&part.file)
    {
        return false;
    }
    ctx.commentate(Line::new(part.file, part.text).priority(EventPriority::Critical));
    true
}

/// All choices, help, status and repeats stay on the main channel. Only
/// self-contained Pip lines can take the place of their ordinary reading.
pub fn introduce(ctx: &mut Ctx<Ride>) -> bool {
    if play_recorded_scene(ctx) {
        return true;
    }
    if (ctx.game.book.run.page != Page::Flight || ctx.game.book.run.elapsed < 0.5)
        && exchanges::begin(ctx)
    {
        return true;
    }
    if play_world_story(ctx) || pip_dialogue::announce(ctx) {
        return true;
    }
    let r = &ctx.game.book.run;
    if r.page == Page::Press {
        return parcel(ctx, None);
    }
    if !(matches!(r.page, Page::Welcome | Page::Bike) || r.quay_clearance()) || !ai(ctx) {
        return false;
    }
    let text = if r.quay_clearance() { crate::pip::CLEARANCE.into() } else { r.message(ctx) };
    ctx.stop_speech();
    ctx.commentate(Line::new("pip", text).priority(EventPriority::Critical));
    true
}

pub(crate) fn play_world_story(ctx: &mut Ctx<Ride>) -> bool {
    use story::Moment;
    if !story::has_cast() {
        return false;
    }
    let run = &ctx.game.book.run;
    let moment = match run.page {
        Page::Letter => Moment::Letter,
        Page::Radio | Page::Reply => Moment::Radio,
        Page::Encounter | Page::Souvenir => Moment::Waypoint,
        Page::Gift | Page::Place | Page::Delivery | Page::DeliveryFinish => Moment::Delivery,
        Page::Road | Page::Postcard | Page::Thanks => Moment::Outcome,
        Page::Reunion | Page::Home | Page::End => Moment::Home,
        _ => return false,
    };
    let text = run.message(ctx);
    let following = [
        run.heading(ctx),
        run.focus(ctx),
        run.instruction(ctx),
        crate::book::save_status(ctx).unwrap_or_default(),
    ]
    .into_iter()
    .filter(|line| !line.is_empty())
    .collect::<Vec<_>>()
    .join(" ");
    story::play(ctx, moment, &text, following)
}

/// A deliberate request for a hint. The story, controls and feedback stay
/// on the reader channel. There is always text if the voice is unavailable.
pub(crate) fn hint(ctx: &mut Ctx<Ride>, words: &str) {
    let text = ctx.tr(words);
    if ai(ctx) {
        ctx.commentate(Line::new("pip", text).priority(EventPriority::Critical));
    } else {
        ctx.say(text);
    }
}

pub fn aside(ctx: &mut Ctx<Ride>, text: &str) {
    if ctx.settings.game.quiet_pip || ctx.speech_busy() || ctx.commentary_speaking() {
        return;
    }
    let text = ctx.tr(text);
    #[cfg(feature = "kokoro")]
    if ctx.settings.game.voice.mode == VoiceMode::Off {
        return;
    }
    if ai(ctx) {
        ctx.commentate(Line::new("pip", text));
    } else {
        ctx.say_event(text, false);
    }
}

pub fn braille_setting() -> hearken::screens::SettingsRow<Ride> {
    use hearken::{
        menu::{Label, Menu, MenuItem},
        screens::{SettingsRow, SettingsScreen},
    };
    type Screen = SettingsScreen<Ride>;
    fn toggle(ctx: &mut Ctx<Ride>) {
        ctx.stop_speech();
        ctx.settings.speech.braille_only = !ctx.settings.speech.braille_only;
        ctx.apply_speech_settings();
        ctx.save_settings();
    }
    SettingsRow::new(
        "braille_only",
        MenuItem::new(
            Label::dynamic(|_: &Screen, ctx: &Ctx<Ride>| {
                ctx.tr(if ctx.settings.speech.braille_only {
                    "Output, braille only"
                } else {
                    "Output, speech and braille"
                })
            }),
            |screen: &mut Screen, ctx: &mut Ctx<Ride>| {
                toggle(ctx);
                screen.refresh(ctx, true);
                screen.speak_current(ctx);
            },
        )
        .adjustable(|_, ctx, _| toggle(ctx))
        .help("Use just the braille display for text, including Pip. Speech returns if the screen reader cannot send braille."),
    )
}

pub fn settings() -> Vec<hearken::screens::SettingsRow<Ride>> {
    use hearken::{
        menu::{Label, Menu, MenuItem},
        screens::{SettingsRow, SettingsScreen},
    };
    type Screen = SettingsScreen<Ride>;
    let toggle = |ctx: &mut Ctx<Ride>| {
        ctx.settings.game.quiet_pip = !ctx.settings.game.quiet_pip;
        ctx.save_settings();
    };
    let extra=SettingsRow::new("pip_notes",MenuItem::new(
        Label::dynamic(|_:&Screen,c:&Ctx<Ride>|c.tr(if c.settings.game.quiet_pip{"Pip's travel notes, off"} else {"Pip's travel notes, on"})),
        move |s:&mut Screen,c:&mut Ctx<Ride>|{toggle(c);s.refresh(c,true);s.speak_current(c);}
    ).adjustable(move |_,c,_|toggle(c)).help("Turn Pip's optional remarks on or off. Directions, letters and radio calls remain available."));
    #[cfg(feature = "kokoro")]
    let rows = hearken::voice::settings_rows::<Ride>(ROLES);
    #[cfg(not(feature = "kokoro"))]
    let rows: Vec<SettingsRow<Ride>> = vec![];
    std::iter::once(extra).chain(rows).collect()
}

pub fn note(ctx: &mut Ctx<Ride>, before: f64, requested: Option<&str>) {
    let r = &ctx.game.book.run;
    let fraction = match r.page {
        Page::Road => 0.68,
        Page::Flight => 0.63,
        _ => return,
    };
    let duration = r.duration().unwrap();
    if before >= duration * fraction || r.elapsed < duration * fraction {
        return;
    }
    let words = r.observation();
    #[cfg(feature = "kokoro")]
    let rate = ctx.settings.game.voice.rate() as f64;
    #[cfg(not(feature = "kokoro"))]
    let rate = 1.;
    // Keep clear of braking, landing, and the next mandatory call.
    let margin = if r.page == Page::Road { 2.2 } else { 1. };
    let next = if r.page == Page::Flight {
        r.next_fraction() * duration
    } else {
        duration
    };
    if Some(words) != requested
        && !words.is_empty()
        && (next - r.elapsed) / r.rate() > margin + words.chars().count() as f64 / (13. * rate)
    {
        aside(ctx, words);
    }
}
