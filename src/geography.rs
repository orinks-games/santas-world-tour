//! December 2026, minutes since 00:00 UTC on the 24th. Local dates can
//! disagree. Only travel advances UTC. Distance, weather and equipment set the pace.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum City {
    #[default]
    Auckland,
    Wellington,
    Sydney,
    Tokyo,
    Manila,
    Istanbul,
    Vienna,
    London,
    NewYork,
    Montreal,
    Vancouver,
    Honolulu,
    Reykjavik,
    Nairobi,
    CapeTown,
    Rio,
    BuenosAires,
}
use City::*;

pub const CITIES: [City; 12] = [
    Auckland, Wellington, Sydney, Tokyo, Manila, Istanbul, Vienna, London, NewYork, Montreal,
    Vancouver, Honolulu,
];
pub const WEATHER_CITIES: [City; 17] = [
    Auckland,
    Wellington,
    Sydney,
    Tokyo,
    Manila,
    Istanbul,
    Vienna,
    London,
    NewYork,
    Montreal,
    Vancouver,
    Honolulu,
    Reykjavik,
    Nairobi,
    CapeTown,
    Rio,
    BuenosAires,
];
pub const START: i32 = 7 * 60 + 36;
pub const ROAD_MINUTES: i32 = 12;
pub const HOME: City = Auckland;

#[derive(Clone, Copy)]
pub struct Port {
    pub lat: f64,
    pub lon: f64,
    pub offset: i32,
    pub name: &'static str,
    pub routes: &'static [City],
    pub winter_c: i16,
}

impl City {
    pub fn southern_delivery(self) -> bool {
        matches!(self, Nairobi | CapeTown | Rio | BuenosAires)
    }

    pub fn coastal(self) -> bool {
        matches!(
            self,
            Auckland
                | Wellington
                | Sydney
                | Tokyo
                | Istanbul
                | Vancouver
                | Manila
                | Reykjavik
                | NewYork
                | Honolulu
                | CapeTown
                | Rio
                | BuenosAires
        )
    }
    pub fn port(self) -> Port {
        // City centre coordinates rounded to four places, not street routing.
        let (name, lat, lon, offset, winter_c, routes): (_, _, _, _, _, &'static [City]) =
            match self {
                Auckland => (
                    "Auckland",
                    -36.8485,
                    174.7633,
                    13,
                    20,
                    &[Sydney, Wellington],
                ),
                Wellington => ("Wellington", -41.2866, 174.7756, 13, 17, &[Sydney]),
                Sydney => ("Sydney", -33.8688, 151.2093, 11, 23, &[Tokyo, Manila]),
                Tokyo => (
                    "Tokyo",
                    35.6762,
                    139.6503,
                    9,
                    6,
                    &[Manila, Istanbul, Nairobi],
                ),
                Manila => ("Manila", 14.5995, 120.9842, 8, 26, &[Istanbul, Nairobi]),
                Istanbul => ("Istanbul", 41.0082, 28.9784, 3, 9, &[Vienna, London]),
                Vienna => ("Vienna", 48.2082, 16.3738, 1, 1, &[London]),
                London => ("London", 51.5074, -0.1278, 0, 6, &[NewYork, Montreal]),
                NewYork => ("New York", 40.7128, -74.0060, -5, 3, &[Montreal, Vancouver]),
                Montreal => ("Montréal", 45.5017, -73.5673, -5, -6, &[Vancouver]),
                // British Columbia kept Pacific daylight time from March 2026.
                Vancouver => ("Vancouver", 49.2827, -123.1207, -7, 5, &[Honolulu]),
                Reykjavik => ("Reykjavík", 64.1466, -21.9426, 0, 0, &[NewYork, Montreal]),
                Nairobi => ("Nairobi", -1.2864, 36.8172, 3, 21, &[CapeTown]),
                CapeTown => ("Cape Town", -33.9249, 18.4241, 2, 24, &[Rio]),
                Rio => ("Rio de Janeiro", -22.9068, -43.1729, -3, 29, &[BuenosAires]),
                BuenosAires => ("Buenos Aires", -34.6037, -58.3816, -3, 27, &[Honolulu]),
                Honolulu => ("Honolulu", 21.3099, -157.8581, -10, 23, &[]),
            };
        Port {
            name,
            lat,
            lon,
            offset,
            winter_c,
            routes,
        }
    }

    pub fn country(self) -> &'static str {
        match self {
            Auckland | Wellington => "New Zealand",
            Sydney => "Australia",
            Tokyo => "Japan",
            Manila => "Philippines",
            Istanbul => "Türkiye",
            Vienna => "Austria",
            London => "United Kingdom",
            Reykjavik => "Iceland",
            NewYork | Honolulu => "United States",
            Montreal | Vancouver => "Canada",
            Nairobi => "Kenya",
            CapeTown => "South Africa",
            Rio => "Brazil",
            BuenosAires => "Argentina",
        }
    }

    pub fn name(self) -> &'static str {
        self.port().name
    }
    pub fn local(self, utc: i32) -> i32 {
        utc + self.port().offset * 60
    }
    pub fn km(self, other: City) -> u32 {
        let a = self.port();
        let b = other.port();
        distance((a.lat, a.lon), (b.lat, b.lon))
    }

    pub fn bearing(self, dest: City) -> u16 {
        let (p, q) = (self.port(), dest.port());
        let (a, b, d) = (
            p.lat.to_radians(),
            q.lat.to_radians(),
            (q.lon - p.lon).to_radians(),
        );
        let az = (d.sin() * b.cos()).atan2(a.cos() * b.sin() - a.sin() * b.cos() * d.cos());
        az.to_degrees().round().rem_euclid(360.) as u16
    }

    pub fn remaining(self) -> u32 {
        self.port()
            .routes
            .iter()
            .map(|&to| self.km(to) + to.remaining())
            .min()
            .unwrap_or(0)
    }

    pub fn minutes_to(self, other: City) -> i32 {
        // A magical cruise averages 1,350 km/h in the story. The throttle
        // changes the real wait, never the outcome of a skipped leg.
        (self.km(other) as f64 * 60. / 1350.).round() as i32
    }

    /// NOAA fractional-year approximation at noon on 24 December. Atmospheric
    /// refraction and the solar radius give the standard zenith of 90.833°.
    pub fn sunlight(self) -> (i32, i32) {
        let p = self.port();
        daylight(p.lat, p.lon, p.offset * 60)
    }

    pub fn daylit(self, utc: i32) -> bool {
        let (rise, set) = self.sunlight();
        (rise..set).contains(&self.local(utc).rem_euclid(1440))
    }
}

/// Great-circle leg length between real coordinates in degrees, in kilometres.
pub fn distance((lat, lon): (f64, f64), (to_lat, to_lon): (f64, f64)) -> u32 {
    let half_sin = |d: f64| (d.to_radians() * 0.5).sin().powi(2);
    let h = half_sin(lat - to_lat)
        + lat.to_radians().cos() * to_lat.to_radians().cos() * half_sin(lon - to_lon);
    (2. * 6371.0088 * h.clamp(0., 1.).sqrt().asin()).round() as u32
}

/// Minutes after local midnight. Some of the stops have half-hour offsets.
pub fn daylight(lat: f64, lon: f64, offset_minutes: i32) -> (i32, i32) {
    let g = std::f64::consts::TAU * 357. / 365.;
    let equation = 229.18
        * (0.000075 + 0.001868 * g.cos()
            - 0.032077 * g.sin()
            - 0.014615 * (2. * g).cos()
            - 0.040849 * (2. * g).sin());
    let decl = 0.006918 - 0.399912 * g.cos() + 0.070257 * g.sin() - 0.006758 * (2. * g).cos()
        + 0.000907 * (2. * g).sin()
        - 0.002697 * (3. * g).cos()
        + 0.00148 * (3. * g).sin();
    let lat = lat.to_radians();
    let cos_h = (90.833_f64.to_radians().cos() - lat.sin() * decl.sin()) / (lat.cos() * decl.cos());
    let half = 4. * cos_h.clamp(-1., 1.).acos().to_degrees();
    let noon = 720. - 4. * lon - equation + offset_minutes as f64;
    ((noon - half).round() as i32, (noon + half).round() as i32)
}

pub fn clock(minutes: i32) -> String {
    let t = minutes.rem_euclid(1440);
    format!("{:02}:{:02}", t / 60, t % 60)
}
pub fn date(minutes: i32) -> i32 {
    24 + minutes.div_euclid(1440)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn times_distances_and_date_line() {
        assert!((2150..2180).contains(&Auckland.km(Sydney)));
        assert!((5550..5590).contains(&London.km(NewYork)));
        assert!((7040..7130).contains(&Honolulu.km(Auckland)));
        let utc = 1440 + 7 * 60;
        assert_eq!(date(Honolulu.local(utc)), 24);
        assert_eq!(date(Auckland.local(utc)), 25);
        assert_eq!(clock(Vancouver.local(utc)), "00:00");
        assert_eq!(clock(Tokyo.local(utc)), "16:00");
        assert_eq!((date(-5), clock(-5)), (23, "23:55".into()));
        for city in WEATHER_CITIES {
            assert_eq!(city.km(city), 0);
            let (rise, set) = city.sunlight();
            assert!((275..706).contains(&rise) && rise < set, "{city:?} {rise}");
            assert!(city.daylit(720 - city.port().offset * 60));
            assert!(!city.daylit(-city.port().offset * 60));
        }
        assert!((675..690).contains(&Reykjavik.sunlight().0));
        assert!((540..552).contains(&Vancouver.sunlight().0));
        assert!((475..495).contains(&London.sunlight().0));
        assert!((345..369).contains(&Auckland.sunlight().0));
    }
}
