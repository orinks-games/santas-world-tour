use super::Site;
use crate::{
    geography::{clock, date},
    line,
    radio::Kit,
    weather::{Sky, Weather},
    City, Ctx, Page, Ride, Run,
};

/// The player's throttle only changes real waiting time. Story minutes are
/// calculated once per itinerary, equally for flying, skipping and resuming.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Plan {
    pub km: u32,
    pub minutes: i32,
    pub effect: &'static str,
}

impl Run {
    pub fn plan(&self, target: City, via: Option<Site>) -> Plan {
        let km = match via {
            Some(site) => {
                let (a, b) = site.legs(self.at, target);
                a + b
            }
            None => self.at.km(target),
        };
        let mut minutes = (km as f64 * 60. / 1350.).round() as i32;
        let mut effect = "";
        // The recorded destination bulletin shapes this fictional current.
        // Short chapters and old mid-air saves have no captured chart.
        if let Some(report) = self.chart.report(target) {
            let c = report.conditions;
            let night = !self.at.daylit(self.utc);
            let rough = c.crosswind();
            let (change, text) = match (via.is_some(), c.sky, rough, night) {
                (true, _, true, _) => (4, "The sheltered turn avoids the crosswind."),
                (true, Sky::Fog, _, _) => (6, "Lanterns mark the short way through the mist."),
                (true, _, _, true) => (10, "A slow circle over the lights."),
                (true, _, _, false) => (8, "A wide turn in daylight."),
                (false, _, true, _) => (18, "A crosswind slows the direct ride."),
                (false, Sky::Fog, _, _) => (12, "Fog slows the direct ride."),
                (false, Sky::Clear, _, true) => {
                    (-10, "Clear night. A fast current under the stars.")
                }
                (false, _, _, false) => (-4, "Daylight lifts the bike into a steady current."),
                (false, _, _, true) => (0, "Cloud cover. A steady night crossing."),
            };
            minutes = (minutes + change).max(5);
            effect = text;
        }
        if !self.chapter && self.kit == Kit::Tailwind {
            minutes = minutes * 4 / 5;
        }
        Plan {
            km,
            minutes,
            effect,
        }
    }

    /// The destination weather reaches the bike on the second half of a
    /// direct crossing. Scenic paths stay in shelter until the approach.
    pub(crate) fn exposed(&self) -> bool {
        self.page == Page::Flight
            && !self.high
            && self.chart.via.is_none()
            && self.chart.report(self.target).is_some()
            && self.progress() >= 0.5
    }

    pub(crate) fn gust(&self) -> f32 {
        if self.exposed()
            && self
                .chart
                .report(self.target)
                .is_some_and(|f| f.conditions.crosswind())
        {
            let x = self.progress();
            crate::travel::ramp(x, 0.5, 0.62) * (1. - crate::travel::ramp(x, 0.85, 1.))
        } else {
            0.
        }
    }

    pub fn flight_km(&self) -> u32 {
        self.plan(self.target, self.chosen_site()).km
    }
    pub fn flight_minutes(&self, target: City) -> i32 {
        self.plan(target, self.chosen_site().filter(|_| target == self.target))
            .minutes
    }
    pub fn flight_seconds(&self) -> f64 {
        if self.chapter {
            return 42.;
        }
        let scenic = self.chart.via.is_some();
        let route = self.plan(self.target, self.chart.via);
        let base = 17. + (route.km as f64 / 225.).min(35.);
        let kit = if self.kit == Kit::Tailwind { 0.8 } else { 1. };
        (base + if scenic { 10. } else { 0. }) * kit
    }

    fn arrival(&self, ctx: &Ctx<Ride>, target: City, plan: Plan) -> String {
        let utc = self.utc + plan.minutes;
        let local = target.local(utc);
        line(
            ctx,
            "{km} kilometres. {day} December, {time}, {light}.",
            &[
                ("km", plan.km.to_string()),
                ("time", clock(local)),
                ("day", date(local).to_string()),
                (
                    "light",
                    ctx.tr(if target.daylit(utc) {
                        "daylight"
                    } else {
                        "after dark"
                    }),
                ),
            ],
        )
    }

    pub fn preview(&self, ctx: &Ctx<Ride>, i: usize) -> String {
        let site = (i == 1).then(|| self.offered()).flatten();
        let p = self.plan(self.target, site);
        let arrival = self.arrival(ctx, self.target, p);
        let effect = ctx.tr(p.effect);
        match site {
            None => line(
                ctx,
                "Direct. {effect} Arrival in {city}. {arrival}",
                &[
                    ("effect", effect),
                    ("city", ctx.tr(self.target.name())),
                    ("arrival", arrival),
                ],
            ),
            Some(site) => {
                let (first, _) = site.legs(self.at, self.target);
                let when =
                    self.utc + (i64::from(p.minutes) * i64::from(first) / i64::from(p.km)) as i32;
                let direct = self.plan(self.target, None);
                let diff = (p.minutes - direct.minutes).abs();
                let comparison = match p.minutes.cmp(&direct.minutes) {
                    std::cmp::Ordering::Equal => ctx.tr("Same arrival time."),
                    order => line(
                        ctx,
                        if order.is_gt() {
                            "{count} minutes later."
                        } else {
                            "{count} minutes earlier."
                        },
                        &[("count", diff.to_string())],
                    ),
                };
                line(
                    ctx,
                    if site == Site::Polar {
                        "Via {site}, {day} December at {time}, continuous daylight. {effect} Arrival in {city}. {arrival} {difference}"
                    } else {
                        "Via {site}, {day} December at {time}. {effect} Arrival in {city}. {arrival} {difference}"
                    },
                    &[
                        ("site", ctx.tr(site.name())),
                        ("day", date(site.local(when)).to_string()),
                        ("time", clock(site.local(when))),
                        ("effect", effect),
                        ("city", ctx.tr(self.target.name())),
                        ("arrival", arrival),
                        ("difference", comparison),
                    ],
                )
            }
        }
    }

    pub fn bulletin(&self, ctx: &Ctx<Ride>, target: City) -> String {
        let mut weather = Weather::describe(ctx, target);
        if ctx.game.book.album.glass {
            let outlook = Weather::reading(ctx, target).0.outlook;
            weather.push(' ');
            weather.push_str(&line(
                ctx,
                "Three hour outlook, {sky}.",
                &[("sky", ctx.tr(outlook.label()))],
            ));
        }
        let mut words = line(
            ctx,
            "{city}. Sunrise {rise}. {weather}",
            &[
                ("city", ctx.tr(target.name())),
                ("rise", clock(target.sunlight().0)),
                ("weather", weather),
            ],
        );
        if self.page == Page::Route || self.offered().is_none() {
            let p = self.plan(target, None);
            words.push(' ');
            words.push_str(&line(
                ctx,
                "{effect} Arrival. {arrival}",
                &[
                    ("effect", ctx.tr(p.effect)),
                    ("arrival", self.arrival(ctx, target, p)),
                ],
            ));
        }
        words
    }

    pub fn site_clock(&self, ctx: &Ctx<Ride>, site: Site) -> String {
        let utc = self.time();
        let local = site.local(utc);
        line(
            ctx,
            if site == Site::Polar {
                "{site}. {day} December, {time}. Continuous daylight."
            } else {
                "{site}. {day} December, {time}, {light}. Sunrise {rise}."
            },
            &[
                ("site", ctx.tr(site.name())),
                ("day", date(local).to_string()),
                ("time", clock(local)),
                (
                    "light",
                    ctx.tr(if site.daylit(utc) {
                        "daylight"
                    } else {
                        "after dark"
                    }),
                ),
                ("rise", clock(site.solar().0)),
            ],
        )
    }
    pub fn eta(&self, ctx: &Ctx<Ride>) -> String {
        let local = self
            .target
            .local(self.utc + self.flight_minutes(self.target));
        line(
            ctx,
            "Arrival in {city}, {day} December at {time}.",
            &[
                ("city", ctx.tr(self.target.name())),
                ("day", date(local).to_string()),
                ("time", clock(local)),
            ],
        )
    }
}
