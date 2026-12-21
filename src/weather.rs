//! One opt-in, public-coordinate request for the whole route. The network
//! worker owns no game state and has a bounded request and response size.
use crate::{geography::WEATHER_CITIES as CITIES, line, City, Ride};
use hearken::{
    menu::{Label, Menu, MenuItem},
    screens::{SettingsRow, SettingsScreen},
    Ctx,
};
use serde::{Deserialize, Serialize};
use std::{
    io::Read,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const CACHE: &str = "conditions.json";
const TTL: u64 = 3 * 3600;
const RETRY: u64 = 1800;
const ENDPOINT: &str = "https://api.open-meteo.com/v1/forecast";

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sky {
    Clear,
    Cloud,
    Rain,
    Snow,
    Fog,
    Storm,
}
impl Sky {
    fn from_wmo(code: u8) -> Option<Self> {
        Some(match code {
            0 | 1 => Self::Clear,
            2 | 3 => Self::Cloud,
            45 | 48 => Self::Fog,
            51..=67 | 80..=82 => Self::Rain,
            71..=77 | 85 | 86 => Self::Snow,
            95 | 96 | 99 => Self::Storm,
            _ => return None,
        })
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Clear => "Clear",
            Self::Cloud => "Cloudy",
            Self::Rain => "Rain",
            Self::Snow => "Snow",
            Self::Fog => "Fog",
            Self::Storm => "Thunderstorms",
        }
    }
}
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Conditions {
    pub sky: Sky,
    pub celsius: i16,
    pub wind: u16,
    pub outlook: Sky,
}

impl Conditions {
    pub(crate) fn crosswind(self) -> bool {
        matches!(self.sky, Sky::Rain | Sky::Storm | Sky::Snow) || self.wind >= 25
    }

    pub fn seasonal(city: City, seed: u32) -> Self {
        let mix = seed.wrapping_mul(7919).wrapping_add(city as u32 * 113);
        let celsius = city.port().winter_c + (mix % 5) as i16 - 2;
        let sky = |n: u32| match n % 7 {
            0..=2 => Sky::Clear,
            3 | 4 => Sky::Cloud,
            _ if celsius <= 1 => Sky::Snow,
            5 if celsius < 12 => Sky::Fog,
            _ => Sky::Rain,
        };
        Self {
            sky: sky(mix),
            celsius,
            wind: 5 + (mix % 27) as u16,
            outlook: sky(mix / 3),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Seasonal,
    Fallback,
    Live,
    Cached,
}
impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Self::Live => "Open-Meteo",
            Self::Cached => "Open-Meteo, cached",
            Self::Fallback => "Live weather unavailable. Seasonal weather",
            Self::Seasonal => "Seasonal weather",
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Forecast {
    pub city: City,
    pub conditions: Conditions,
    pub source: Source,
}

#[derive(Serialize, Deserialize)]
struct Report {
    when: u64,
    cities: [Conditions; CITIES.len()],
}

#[derive(Deserialize)]
struct Current {
    temperature_2m: f64,
    wind_speed_10m: f64,
    weather_code: u8,
}
#[derive(Deserialize)]
struct Hourly {
    weather_code: Vec<u8>,
}
#[derive(Deserialize)]
struct Item {
    latitude: f64,
    longitude: f64,
    current: Current,
    hourly: Hourly,
}

fn parse(bytes: &[u8], when: u64) -> Option<Report> {
    let data: Vec<Item> = serde_json::from_slice(bytes).ok()?;
    if data.len() != CITIES.len() {
        return None;
    }
    let mut cities = Vec::with_capacity(data.len());
    for (city, d) in CITIES.iter().zip(data) {
        let c = d.current;
        let p = city.port();
        if (p.lat - d.latitude).abs() > 0.75
            || (p.lon - d.longitude).abs() > 0.75
            || !(-90.0..=60.0).contains(&c.temperature_2m)
            || !(0.0..=450.0).contains(&c.wind_speed_10m)
        {
            return None;
        }
        cities.push(Conditions {
            sky: Sky::from_wmo(c.weather_code)?,
            celsius: c.temperature_2m.round() as i16,
            wind: c.wind_speed_10m.round() as u16,
            outlook: Sky::from_wmo(*d.hourly.weather_code.get(3)?)?,
        });
    }
    Some(Report {
        when,
        cities: cities.try_into().ok()?,
    })
}

fn fetch(endpoint: &str) -> Option<Report> {
    let list = |coord: fn(City) -> f64| CITIES.map(|c| coord(c).to_string()).join(",");
    let url=format!("{endpoint}?latitude={}&longitude={}&current=temperature_2m,weather_code,wind_speed_10m&hourly=weather_code&forecast_hours=4&timezone=GMT",list(|c|c.port().lat),list(|c|c.port().lon));
    let response = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(7))
        .redirects(0)
        .build()
        .get(&url)
        .set("User-Agent", "SantasWorldTour/1.0 (noncommercial game)")
        .call()
        .ok()?;
    let mut bytes = vec![];
    response
        .into_reader()
        .take(128 * 1024)
        .read_to_end(&mut bytes)
        .ok()?;
    parse(&bytes, now())
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[derive(Default)]
pub struct Weather {
    report: Option<Report>,
    pending: Option<Receiver<Option<Report>>>,
    checked: bool,
    retry: u64,
    poll_after: f64,
    live: bool,
}
impl Weather {
    fn fresh(&self, time: u64) -> bool {
        self.report
            .as_ref()
            .is_some_and(|r| time.checked_sub(r.when).is_some_and(|age| age < TTL))
    }

    pub fn update(ctx: &mut Ctx<Ride>) {
        Self::update_with(ctx, || fetch(ENDPOINT));
    }

    fn update_with(ctx: &mut Ctx<Ride>, request: impl FnOnce() -> Option<Report> + Send + 'static) {
        let w = &mut ctx.game.weather;
        if cfg!(feature = "seasonal-only") || !ctx.settings.game.live_weather {
            w.pending = None;
            return;
        }
        if ctx.clock < w.poll_after {
            return;
        }
        w.poll_after = ctx.clock + 0.5;
        if !w.checked {
            w.checked = true;
            w.report = ctx
                .vault
                .read(CACHE)
                .trusted()
                .and_then(|b| serde_json::from_slice(&b).ok());
        }
        if let Some(rx) = &w.pending {
            match rx.try_recv() {
                Ok(Some(report)) => {
                    if let Ok(bytes) = serde_json::to_vec(&report) {
                        let _ = ctx.vault.write(CACHE, &bytes);
                    }
                    w.report = Some(report);
                    w.live = true;
                    log::info!(
                        "Open-Meteo weather loaded for {} delivery cities",
                        CITIES.len()
                    );
                }
                Err(TryRecvError::Empty) => return,
                _ => log::warn!("Open-Meteo lookup unavailable. Using cached or seasonal weather."),
            }
            w.pending = None;
        }
        let time = now();
        if w.fresh(time) || time < w.retry {
            return;
        }
        w.retry = time + RETRY;
        let (tx, rx) = mpsc::sync_channel(1);
        if thread::Builder::new()
            .name("route-weather".into())
            .spawn(move || {
                let _ = tx.send(request());
            })
            .is_ok()
        {
            w.pending = Some(rx);
        }
    }

    pub fn reading(ctx: &Ctx<Ride>, city: City) -> (Conditions, &'static str) {
        let forecast = Self::current(ctx, city);
        (forecast.conditions, forecast.source.label())
    }

    fn current(ctx: &Ctx<Ride>, city: City) -> Forecast {
        ctx.game
            .book
            .run
            .chart
            .report(city)
            .unwrap_or_else(|| Self::snapshot(ctx, city))
    }

    pub fn snapshot(ctx: &Ctx<Ride>, city: City) -> Forecast {
        let w = &ctx.game.weather;
        let enabled = !cfg!(feature = "seasonal-only") && ctx.settings.game.live_weather;
        if enabled && w.fresh(now()) {
            if let Some(r) = &w.report {
                return Forecast {
                    city,
                    conditions: r.cities[city as usize],
                    source: if w.live { Source::Live } else { Source::Cached },
                };
            }
        }
        let source = if enabled && w.pending.is_none() {
            Source::Fallback
        } else {
            Source::Seasonal
        };
        Forecast {
            city,
            conditions: Conditions::seasonal(city, ctx.game.book.run.seed),
            source,
        }
    }

    pub fn describe(ctx: &Ctx<Ride>, city: City) -> String {
        let Forecast {
            conditions: c,
            source,
            ..
        } = Self::current(ctx, city);
        let mut label = ctx.tr(source.label());
        if matches!(source, Source::Live | Source::Cached) {
            label.push_str(" (https://open-meteo.com/)");
        }
        line(
            ctx,
            "{source}. {sky}, {temp} degrees Celsius. Wind {wind} kilometres per hour.",
            &[
                ("source", label),
                ("sky", ctx.tr(c.sky.label())),
                ("temp", c.celsius.to_string()),
                ("wind", c.wind.to_string()),
            ],
        )
    }
}

fn toggle(ctx: &mut Ctx<Ride>) {
    ctx.settings.game.live_weather = !ctx.settings.game.live_weather;
    ctx.save_settings();
    Weather::update(ctx);
}
pub fn setting() -> SettingsRow<Ride> {
    type Screen = SettingsScreen<Ride>;
    SettingsRow::new("live_weather",MenuItem::new(
        Label::dynamic(|_:&Screen,c:&Ctx<Ride>|c.tr(if c.settings.game.live_weather {
            "Weather, Open-Meteo, non-commercial use"
        } else {"Weather, seasonal, offline"})),
        |s:&mut Screen,c:&mut Ctx<Ride>|{toggle(c);s.refresh(c,true);s.speak_current(c);}
    ).adjustable(|_,c,_|toggle(c)).help(Label::dynamic(|_: &Screen, ctx: &Ctx<Ride>| {
        let mut help = line(ctx, "Open-Meteo provides conditions at all {cities} delivery cities. The free service is for non-commercial use. Data under CC BY 4.0. Seasonal weather works offline.", &[("cities", CITIES.len().to_string())]);
        if ctx.translator.is_english() {
            help.push_str(" Live weather sends game destinations. Open-Meteo sees your connection's IP address. The game never requests your location.");
        }
        help
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn fixture() -> Vec<serde_json::Value> {
        CITIES
            .iter()
            .map(|city| {
                let p = city.port();
                serde_json::json!({"latitude":p.lat,"longitude":p.lon,
                "current":{"temperature_2m":3.4,"wind_speed_10m":8.1,"weather_code":63},
                "hourly":{"weather_code":[3,2,2,0]}})
            })
            .collect()
    }
    #[test]
    fn rejects_bad_or_misplaced_data() {
        let mut data = fixture();
        let convert = |v: &Vec<serde_json::Value>| parse(&serde_json::to_vec(v).unwrap(), 580);
        let r = convert(&data).unwrap();
        assert_eq!(r.cities[1].sky, Sky::Rain);
        assert_eq!(r.cities[2].outlook, Sky::Clear);
        let w = Weather {
            report: Some(r),
            ..Weather::default()
        };
        assert!(w.fresh(585));
        assert!(!w.fresh(579));
        assert!(!w.fresh(580 + TTL));
        data.swap(0, 5);
        assert!(convert(&data).is_none());
        data.swap(0, 5);
        data[0]["current"]["weather_code"] = serde_json::json!(222);
        assert!(convert(&data).is_none());
        data.pop();
        assert!(convert(&data).is_none());
        assert!(parse(b"invalid response", 0).is_none());
    }
    #[test]
    fn seasonal_weather_respects_summer() {
        for seed in 0..70 {
            for city in [
                City::Auckland,
                City::Wellington,
                City::Sydney,
                City::Honolulu,
                City::Manila,
            ] {
                let c = Conditions::seasonal(city, seed);
                assert!(c.celsius > 12);
                assert_ne!(c.sky, Sky::Snow);
            }
        }
    }
}

#[cfg(test)]
mod transport {
    use super::*;
    use crate::{Title, World};
    use hearken::Headless;
    use std::io::{BufRead, Write};
    use std::net::TcpListener;

    fn serve(body: String, status: &'static str) -> Option<Report> {
        let socket = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let endpoint = format!("http://{}/v1/forecast", socket.local_addr().unwrap());
        let job = thread::spawn(move || {
            let (mut stream, _) = socket.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let request = std::io::BufReader::new(&stream)
                .lines()
                .next()
                .unwrap()
                .unwrap();
            assert!(request.contains("forecast_hours=4") && request.contains("longitude=174.7633"));
            write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        });
        let result = fetch(&endpoint);
        job.join().unwrap();
        result
    }

    #[test]
    fn flight_plan_holds_the_bulletin_through_arrival() {
        use crate::{
            crossing::{Chart, Site},
            radio::Kit,
            Page,
        };
        let mut h = Headless::<Ride>::new(World::default(), Title::default());
        let ctx = &mut h.app.ctx;
        let city = City::Sydney;
        let side = Some(Site::Lagoon);
        ctx.game.book.start(false);
        let r = &mut ctx.game.book.run;
        r.change(Page::Route);
        r.utc = crate::geography::START + crate::geography::ROAD_MINUTES;
        r.kit = Kit::Aerial;
        ctx.settings.game.live_weather = true;
        let payload = serde_json::to_vec(&super::tests::fixture()).unwrap();
        ctx.game.weather.report = parse(&payload, now());
        ctx.game.weather.live = true;
        Chart::prepare(ctx);
        let r = &ctx.game.book.run;
        let bulletin = Weather::describe(ctx, city);
        assert!(bulletin.contains("https://open-meteo.com/"));
        assert!(r.bulletin(ctx, city).contains(&bulletin));
        let direct = r.plan(city, None);
        let via = r.plan(city, side);
        assert_eq!(direct.minutes - via.minutes, 6);
        assert!(via.km > direct.km);
        let eta = r.utc + via.minutes;
        assert_eq!(Weather::reading(ctx, city).0.sky, Sky::Rain);
        ctx.game.book.advance();
        ctx.game.book.run.cursor = 1;
        assert!(ctx
            .game
            .book
            .run
            .preview(ctx, 1)
            .contains("6 minutes earlier"));
        ctx.game.book.advance();
        ctx.game.book.advance();
        assert_eq!(ctx.game.book.run.page, Page::Flight);
        ctx.game.weather.report.as_mut().unwrap().cities[city as usize].sky = Sky::Clear;
        assert_eq!(Weather::snapshot(ctx, city).conditions.sky, Sky::Clear);
        let saved = serde_json::to_vec(&ctx.game.book).unwrap();
        ctx.game.book = serde_json::from_slice(&saved).unwrap();
        assert_eq!(Weather::describe(ctx, city), bulletin);
        assert_eq!(ctx.game.book.run.plan(city, None), direct);
        for next in [Page::Radio, Page::Reply, Page::Flight, Page::Encounter] {
            ctx.game.book.advance();
            assert_eq!(ctx.game.book.run.page, next);
            assert_eq!(ctx.game.book.run.plan(city, side), via);
            assert_eq!(Weather::reading(ctx, city).0.sky, Sky::Rain);
        }
        ctx.game.book.run.leave_site();
        for next in [Page::Approach, Page::Landing, Page::Postcard] {
            ctx.game.book.advance();
            assert_eq!(ctx.game.book.run.page, next);
            assert_eq!(ctx.game.book.run.time(), eta);
            assert_eq!(Weather::reading(ctx, city).0.sky, Sky::Rain);
        }
        ctx.game.book.advance();
        assert_eq!(ctx.game.book.run.page, Page::Road);
        assert_eq!(Weather::reading(ctx, city).0.sky, Sky::Clear);
        ctx.game.weather.report.as_mut().unwrap().when = 0;
        let fallback = Weather::snapshot(ctx, city);
        assert_eq!(fallback.source, Source::Fallback);
        ctx.settings.game.live_weather = false;
        assert_eq!(fallback.conditions, Weather::snapshot(ctx, city).conditions);
        assert!(!Weather::describe(ctx, city).contains("https://open-meteo.com/"));
    }

    #[test]
    fn mid_drive_report_changes_both_picture_and_ambience() {
        use hearken::Key::Return;
        let mut world = World::default();
        world.book.start(true);
        let mut h = Headless::<Ride>::new(world, Title::default());
        h.frame(0.);
        for key in [Return; 4] {
            h.press(key);
        }
        assert_eq!(h.phase(), Some("road"));
        h.app.ctx.settings.display.reduced_motion = true;
        let dry = h.app.visual_scene().shapes;
        let payload = serde_json::to_vec(&super::tests::fixture()).unwrap();
        let (tx, rx) = mpsc::sync_channel(1);
        tx.send(parse(&payload, now())).unwrap();
        h.app.ctx.game.weather.pending = Some(rx);
        h.app.ctx.settings.game.live_weather = true;
        h.frame(0.6);
        h.frame(0.1);
        assert_ne!(dry, h.app.visual_scene().shapes);
        let drops = h.sounds.channel_of("rain").unwrap();
        assert!(h.sounds.is_playing(drops));
        h.app.ctx.settings.game.live_weather = false;
        h.frame(0.6);
        assert_eq!(dry, h.app.visual_scene().shapes);
        assert!(!h.sounds.is_playing(drops));
    }

    #[test]
    fn weather_requires_a_saved_opt_in_and_backs_off_on_failure() {
        use crate::Preferences;

        let mut h = Headless::<Ride>::new(World::default(), Title::default());
        let ctx = &mut h.app.ctx;
        let (called, calls) = mpsc::channel();
        let observe = move || {
            called.send(()).unwrap();
            None
        };
        ctx.settings.game = serde_json::from_str::<Preferences>("{}").unwrap();
        assert!(!ctx.settings.game.live_weather);
        Weather::update_with(ctx, observe.clone());
        assert!(!ctx.game.weather.checked);
        assert!(ctx.game.weather.pending.is_none());

        ctx.settings.game.live_weather = true;
        ctx.save_settings();
        let saved = std::fs::read(ctx.paths.settings_file()).unwrap();
        ctx.settings = serde_json::from_slice(&saved).unwrap();
        assert!(ctx.settings.game.live_weather);

        let before = now();
        Weather::update_with(ctx, observe.clone());
        calls.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(ctx.game.weather.retry >= before + RETRY);
        let result = ctx.game.weather.pending.take().unwrap();
        assert!(result
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
            .is_none());
        let (failed, result) = mpsc::sync_channel(1);
        failed.send(None).unwrap();
        ctx.game.weather.pending = Some(result);
        ctx.clock += 1.0;
        Weather::update_with(ctx, observe.clone());
        assert!(ctx.game.weather.pending.is_none());
        assert_eq!(
            Weather::snapshot(ctx, City::London).source,
            Source::Fallback
        );

        ctx.settings.game.live_weather = false;
        ctx.save_settings();
        let saved = std::fs::read(ctx.paths.settings_file()).unwrap();
        ctx.settings = serde_json::from_slice(&saved).unwrap();
        ctx.game.weather.retry = 0;
        ctx.clock += 1.0;
        Weather::update_with(ctx, observe);
        assert!(ctx.game.weather.pending.is_none());
        assert!(calls.try_recv().is_err());
        assert_eq!(
            Weather::snapshot(ctx, City::London).source,
            Source::Seasonal
        );
    }

    #[test]
    fn local_http_batch_cache_and_failed_request() {
        let mut h = Headless::<Ride>::new(World::default(), Title::default());
        h.frame(10.);
        assert!(!h.app.ctx.game.weather.checked);
        let data = serde_json::to_string(&super::tests::fixture()).unwrap();
        let report = serve(data, "200 OK").unwrap();
        assert!(serve("unavailable".into(), "503 Unavailable").is_none());
        let (tx, rx) = mpsc::sync_channel(1);
        tx.send(Some(report)).unwrap();
        h.app.ctx.game.weather.pending = Some(rx);
        h.app.ctx.settings.game.live_weather = true;
        h.frame(1.);
        assert_eq!(Weather::reading(&h.app.ctx, City::London).1, "Open-Meteo");
        h.app.ctx.game.weather = Weather::default();
        h.frame(1.);
        assert_eq!(
            Weather::reading(&h.app.ctx, City::London).1,
            "Open-Meteo, cached"
        );
        assert!(h.app.ctx.game.weather.pending.is_none());
        h.app.ctx.game.weather.report.as_mut().unwrap().when = 0;
        let (tx, rx) = mpsc::sync_channel(1);
        tx.send(None).unwrap();
        h.app.ctx.game.weather.pending = Some(rx);
        h.app.ctx.game.weather.retry = now() + 900;
        h.frame(1.);
        assert!(Weather::reading(&h.app.ctx, City::London)
            .1
            .contains("unavailable"));
    }
}
