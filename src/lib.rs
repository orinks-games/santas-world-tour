//! The program identity is stable even if the title changes.
pub mod adventure;
mod art;
mod audio;
mod book;
mod controls;
pub mod crossing;
mod delivery;
mod delivery_story;
mod help;
pub mod desk;
pub mod geography;
pub mod home;
mod journal;
mod pip;
mod places;
mod play;
pub mod progress;
pub mod radio;
mod santa;
pub mod season;
mod session;
mod southern;
mod story;
mod text;
use text::line;
mod title;
mod travel;
pub mod voices;
pub mod weather;
mod workshop;

pub use book::{Book, Page, Run, World};
pub use controls::Control;
pub use geography::City;
use hearken::{ClipSource, Ctx, Game};
pub use title::Title;

pub const TITLE: &str = "Santa's World Tour";
pub const TAGLINE: &str = "One night. A whole world to visit. And a sleigh with two wheels.";
pub const HELP: &str = include_str!("../help.md");
#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub live_weather: bool,
    pub quiet_pip: bool,
    pub centred_cues: bool,
    #[cfg(feature = "kokoro")]
    pub voice: hearken::voice::VoiceSettings,
}

pub struct Ride;

pub fn run() -> i32 {
    hearken::run::<Ride>(World::for_player(), || {
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        session::install();
        Box::new(Title::default())
    })
}

impl Game for Ride {
    const TITLE: &'static str = TITLE;
    const DATA_DIR: &'static str = "ChristmasRide";
    const ENV_PREFIX: &'static str = "CHRISTMAS_RIDE";
    type Data = World;
    type Event = ();
    type Action = Control;
    type Settings = Preferences;
    type Category = hearken::NoCategory;

    fn sound() -> hearken::SoundConfig {
        let mut mix = hearken::SoundConfig::default();
        mix.buses.push((audio::BIKE, "Motorbike and tyres"));
        mix.duck_buses.push(audio::BIKE);
        mix
    }

    fn builtin_clips() -> Option<Box<dyn ClipSource>> {
        Some(audio::clips())
    }
    fn pump(ctx: &mut Ctx<Self>, _dt: f64) -> Vec<()> {
        text::refresh(ctx);
        #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
        if session::take_close() {
            session::request_exit(ctx);
        }
        weather::Weather::update(ctx);
        Vec::new()
    }
    fn settings_categories() -> bool {
        true
    }
    fn settings_rows(
        ctx: &Ctx<Self>,
        mut rows: Vec<hearken::screens::SettingsRow<Self>>,
    ) -> Vec<hearken::screens::SettingsRow<Self>> {
        // This engine revision supports independent braille delivery, but
        // its default menu has no switch. Keep the saved preference reachable
        // even if a compatible reader has since been disconnected.
        if ctx.speech.supports_braille() || ctx.settings.speech.braille_only {
            rows.push(voices::braille_setting().in_category("Speech"));
        }
        rows.push(audio::orientation_setting().in_category("Sound"));
        if !cfg!(feature = "seasonal-only") {
            rows.insert(0, weather::setting().in_category("Journey"));
        }
        rows.splice(
            0..0,
            voices::settings()
                .into_iter()
                .map(|r| r.in_category("Pip and voices")),
        );
        rows
    }
    fn on_exit(ctx: &mut Ctx<Self>) {
        if !ctx.game.discard_on_exit {
            book::save(ctx);
        }
    }
}
