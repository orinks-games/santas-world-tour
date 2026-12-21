//! Routes and optional stops share the world's travel clock. The radio remains
//! halfway along the chosen path. The polar leg has an earlier waypoint and no call.
mod activity;
mod echoes;
mod plan;
use crate::{
    geography::{daylight, distance},
    weather::{Forecast, Weather},
    City, Ctx, Page, Ride, Run,
};
pub use activity::Activity;
pub use echoes::{Echo, Tone};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Site {
    Lagoon,
    Theatre,
    Windows,
    Station,
    Studio,
    Polar,
}

use Site::*;

impl Site {
    pub fn between(from: City, to: City) -> Option<Self> {
        use City::*;
        Some(match (from, to) {
            (Auckland | Wellington, Sydney) => Lagoon,
            (Tokyo | Manila, Istanbul) => Theatre,
            (London, Reykjavik) => Windows,
            (London | Reykjavik, NewYork | Montreal) => Station,
            (Vancouver, Honolulu) => Studio,
            (BuenosAires, Honolulu) => Polar,
            _ => return None,
        })
    }
    pub fn name(self) -> &'static str {
        match self {
            Lagoon => "Lord Howe Island",
            Theatre => "Samarkand",
            Windows => "Tórshavn",
            Station => "St. John's",
            Studio => "Hilo",
            Polar => "Rothera field post",
        }
    }
    pub fn region(self) -> &'static str {
        match self {
            Lagoon => "Australia",
            Theatre => "Uzbekistan",
            Windows => "Faroe Islands",
            Station => "Newfoundland, Canada",
            Studio => "Hawaii's Big Island",
            Polar => "Adelaide Island, Antarctica",
        }
    }
    pub fn orientation(self) -> &'static str {
        match self {
            Lagoon=>"Optional stop at Lord Howe Island, Australia.",
            Theatre=>"Optional stop in Samarkand, Uzbekistan.",
            Windows=>"Optional stop in Tórshavn in the Faroe Islands.",
            Station=>"Optional stop in St. John's, Newfoundland, Canada.",
            Polar=>"Optional field post on Adelaide Island off the Antarctic Peninsula. Pip. Before you ask, Santa, no. We're nowhere near home. The sun stays up here at Christmas.",
            Studio=>"Optional stop before Honolulu. Kai has brought his recorder to Hilo on Hawaii's Big Island. Grandpa is back in Auckland.",
        }
    }
    pub fn invitation(self) -> &'static str {
        match self {
            Lagoon => "Answer a family signal on Nell's jetty",
            Theatre => "Help Dilorom stage a paper play",
            Windows => "Find Rói a Christmas window",
            Station => "Join two broadcasts on Signal Hill",
            Polar => "Make a Christmas dispatch for the rest of the field team",
            Studio => "Arrange your sounds for Kai's homecoming broadcast",
        }
    }
    pub fn pilot(self) -> &'static str {
        match self {
            Lagoon => "Nell's father can answer a tap or a flash. Send his signal back. A most considerate doorbell.",
            Theatre => "Two shutters, one shadow. Dilorom assures me that a horse with wings is strictly for the matinée.",
            Windows => "Rói is collecting windows. I've explained that the glass ought to stay in the frames.",
            Station => "Two stations on one hill. I'm putting them on the same Christmas card.",
            Polar => "Mina needs two lines. One locates the post; the other is a greeting for the crew. The sun can wait while we choose.",
            Studio => "Kai's left us three spaces on his tape. I'll keep my opinions out of all three.",
        }
    }
    // Lat, lon, local UTC offset in minutes on 24/25 December 2026.
    pub fn position(self) -> (f64, f64, i32) {
        match self {
            Lagoon => (-31.5500, 159.0800, 660),
            Theatre => (39.6542, 66.9597, 300),
            Windows => (62.0079, -6.7900, 0),
            Station => (47.5709, -52.6819, -210),
            Studio => (19.7297, -155.0900, -600),
            Polar => (-67.568889, -68.1248, -180),
        }
    }
    pub fn local(self, utc: i32) -> i32 {
        utc + self.position().2
    }
    pub fn solar(self) -> (i32, i32) {
        if self == Polar {
            return (0, 1440);
        }
        let (lat, lon, offset) = self.position();
        daylight(lat, lon, offset)
    }
    pub fn daylit(self, utc: i32) -> bool {
        let (rise, set) = self.solar();
        (rise..set).contains(&self.local(utc).rem_euclid(1440))
    }
    pub fn legs(self, from: City, to: City) -> (u32, u32) {
        let (lat, lon, _) = self.position();
        let a = from.port();
        let b = to.port();
        (
            distance((a.lat, a.lon), (lat, lon)),
            distance((lat, lon), (b.lat, b.lon)),
        )
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Chart {
    reports: Vec<Forecast>,
    pub via: Option<Site>,
    pub passed: bool,
    pub activity: Option<Activity>,
}

impl Chart {
    pub fn report(&self, city: City) -> Option<Forecast> {
        self.reports.iter().find(|f| f.city == city).copied()
    }

    /// Freeze all alternatives together, before the first route is read.
    /// A resumed pre-chart flight keeps its old distance and schedule.
    pub fn prepare(ctx: &mut Ctx<Ride>) {
        let r = &ctx.game.book.run;
        if r.chapter || !r.chart.reports.is_empty() || !matches!(r.page, Page::Route | Page::Runway)
        {
            return;
        }
        let targets = if r.page == Page::Route {
            r.routes()
        } else {
            std::slice::from_ref(&r.target)
        };
        ctx.game.book.run.chart.reports = std::iter::once(r.at)
            .chain(targets.iter().copied())
            .map(|city| Weather::snapshot(ctx, city))
            .collect();
    }
}

impl Run {
    pub fn offered(&self) -> Option<Site> {
        if self.chapter {
            None
        } else {
            Site::between(self.at, self.target)
        }
    }
    pub fn on_site(&self) -> bool {
        matches!(self.page, Page::Encounter | Page::Souvenir)
    }
    pub fn chosen_site(&self) -> Option<Site> {
        if self.page == Page::Runway && self.cursor == 1 {
            self.offered()
        } else {
            self.chart.via
        }
    }
    /// Keep the same f64 fraction for the clock, auto stop, manual skip and
    /// return. Rounding it through a display percentage can lose a minute.
    pub fn site_fraction(&self) -> f64 {
        self.chart.via.map_or(1., |site| {
            let (first, last) = site.legs(self.at, self.target);
            f64::from(first) / f64::from(first + last)
        })
    }
    pub fn awaiting_site(&self) -> bool {
        self.chart.via.is_some() && !self.chart.passed
    }
    pub fn next_fraction(&self) -> f64 {
        if self.next_call().is_some() {
            0.5
        } else if self.awaiting_site() {
            self.site_fraction()
        } else {
            1.
        }
    }
    pub fn resume_at(&mut self, fraction: f64) {
        self.change(Page::Flight);
        self.elapsed = self.duration().unwrap() * fraction;
    }
    pub fn leave_site(&mut self) {
        let at = self.site_fraction();
        self.chart.passed = true;
        self.chart.activity = None;
        self.resume_at(at);
    }
    pub fn crossing_valid(&self) -> bool {
        let c = &self.chart;
        if c.reports.len() > 4
            || self.echoes.len() > 6
            || !Echo::valid_set(&self.echoes, true)
            || c.reports
                .iter()
                .any(|r| r.conditions.wind > 450 || !(-90..=60).contains(&r.conditions.celsius))
            || (self.chapter
                && (!c.reports.is_empty() || c.via.is_some() || !self.echoes.is_empty()))
        {
            return false;
        }
        // Old saves made during travel have no chart. Once a chart exists
        // it must cover every choice offered at that point without duplicates.
        if !c.reports.is_empty() {
            let targets = if self.page == Page::Route {
                self.routes()
            } else {
                std::slice::from_ref(&self.target)
            };
            if c.report(self.at).is_none()
                || targets.iter().any(|&t| {
                    // Manila departed directly and Tokyo had two choices in old saves.
                    let old_tokyo_fork =
                        t == City::Nairobi && self.page == Page::Route && self.at == City::Tokyo;
                    !old_tokyo_fork && c.report(t).is_none()
                })
                || c.reports
                    .iter()
                    .enumerate()
                    .any(|(i, f)| c.reports[..i].iter().any(|p| p.city == f.city))
            {
                return false;
            }
        }
        if let Some(site) = c.via {
            if c.reports.is_empty()
                || (c.passed && matches!(self.page, Page::Lift | Page::Radio | Page::Reply))
            {
                return false;
            }
            if self.offered() != Some(site)
                || !matches!(
                    self.page,
                    Page::Lift
                        | Page::Flight
                        | Page::Radio
                        | Page::Reply
                        | Page::Encounter
                        | Page::Souvenir
                        | Page::Approach
                        | Page::Landing
                )
            {
                return false;
            }
            if self.page == Page::Flight
                && (self.progress() > self.next_fraction() + 1e-9
                    || (c.passed && self.progress() + 1e-9 < self.site_fraction()))
            {
                return false;
            }
            let finished = self.echoes.iter().any(|e| e.site() == site);
            if self.on_site() {
                if c.passed || self.next_call().is_some() {
                    return false;
                }
                return match self.page {
                    Page::Encounter => {
                        !finished && c.activity.as_ref().is_some_and(|work| work.valid(site))
                    }
                    Page::Souvenir => {
                        c.activity.is_none() && self.echoes.last().is_some_and(|e| e.site() == site)
                    }
                    _ => false,
                };
            }
            if (finished && !c.passed)
                || (matches!(self.page, Page::Approach | Page::Landing) && !c.passed)
            {
                return false;
            }
        } else if self.on_site() || c.passed {
            return false;
        }
        c.activity.is_none()
    }
}
