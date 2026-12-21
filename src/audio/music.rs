//! Each cue belongs to a scene. Radio conversations lower the current
//! phrase without restarting it at bar one.
use super::one;
use crate::{City, Page, Run};
use hearken::{audio::Start, Audio, Bus, Sound};
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Score {
    theme: Option<(&'static str, Sound)>,
    answer: Option<Sound>,
    outgoing: Option<Sound>,
    gain: f32,
    scale: f32,
    position: f64,
    bookmarks: HashMap<&'static str, f64>,
}

impl City {
    // Clip, eighth-note count, quarter notes per minute. This is the
    // sixteen-bar score in tools/season_score.py.
    pub(super) fn return_song(self) -> (&'static str, f64) {
        use City::*;
        let (key, beats, bpm) = match self {
            Auckland => ("tune_cart", 96., 122.),
            Wellington => ("tune_duet", 128., 108.),
            Sydney => ("tune_quay", 128., 115.),
            Tokyo => ("tune_library", 128., 115.),
            Manila => ("tune_parol", 96., 134.),
            Istanbul => ("tune_tea", 128., 104.),
            Vienna => ("tune_press", 96., 140.),
            London => ("tune_boots", 96., 119.),
            NewYork => ("tune_puppet", 128., 128.),
            Montreal => ("tune_sled", 96., 151.),
            Reykjavik => ("tune_pages", 96., 84.),
            Nairobi => ("tune_nairobi", 128., 108.),
            CapeTown => ("tune_cape", 128., 96.),
            Rio => ("tune_rio", 128., 120.),
            BuenosAires => ("tune_buenos", 128., 88.),
            Vancouver => ("tune_ships", 96., 91.),
            Honolulu => ("tune_radio", 128., 100.),
        };
        (key, beats * 30. / bpm)
    }
}

type Track = (&'static str, f64);

const STREET: Track = ("first_street", 32. * 4. * 60. / 114.);
const TASMAN: Track = ("first_tasman", 32. * 4. * 60. / 94.);
const NORTH: Track = ("first_north", 32. * 3. * 60. / 102.);
const SOUTH: Track = ("first_south", 32. * 4. * 60. / 104.);
const ICE: Track = ("first_ice", 32. * 4. * 60. / 84.);
pub(crate) const PARCELS: Track = ("first_parcels", 32. * 4. * 60. / 112.);
const HOME: Track = ("first_home", 32. * 4. * 60. / 98.);

fn airborne(r: &Run) -> Track {
    use City::*;
    if r.chosen_site() == Some(crate::crossing::Site::Polar) || r.target == Reykjavik {
        return ICE;
    }
    match (r.at, r.target) {
        (Honolulu, Auckland) => HOME,
        (_, Nairobi | Rio) | (BuenosAires | Vancouver, Honolulu) => SOUTH,
        (Sydney, _) | (_, Istanbul | Vienna | NewYork | Vancouver) => NORTH,
        (London, Montreal) => NORTH,
        _ => TASMAN,
    }
}

fn street(r: &Run) -> Track {
    use City::*;
    if r.returning() || r.at.southern_delivery() {
        return r.at.return_song();
    }
    match r.at {
        Vienna => ("strings", 48. * 60. / 148.),
        London => ("brass", 32. * 60. / 102.),
        Istanbul | NewYork | Montreal | Vancouver | Honolulu => PARCELS,
        _ => STREET,
    }
}

fn scene(r: &Run) -> Option<(Track, f32)> {
    use City::*;
    use Page::*;
    Some(match r.page {
        Press | Porch | Promise | SantaMoment | SantaReply | Encounter | Souvenir => return None,
        Delivery
            if matches!(
                r.at,
                Vienna | Honolulu | Wellington | Istanbul | Vancouver | Rio
            ) || (r.at == Sydney && r.returning()) =>
        {
            return None
        }
        Road => (street(r), 0.367),
        Letter => (street(r), 0.196),
        Delivery
            if !r.returning() && !r.at.southern_delivery() && !matches!(r.at, Vienna | London) =>
        {
            (PARCELS, 0.165)
        }
        Delivery | Gift | Place => (street(r), 0.133),
        Route | Runway if r.returning() => return None,
        Thanks | Postcard | Route | Runway | Reunion => (street(r), 0.214),
        Lift | Flight => (airborne(r), if r.page == Lift { 0.23 } else { 0.356 }),
        Radio | Reply => (airborne(r), 0.053),
        Approach | Landing => (airborne(r), 0.143),
        Home if !r.echoes.is_empty() => (HOME, 0.11),
        Home | End => (HOME, 0.336),
        _ => return None,
    })
}

impl Score {
    pub(super) fn ease_in(&self, audio: &mut Audio) {
        if let Some((_, id)) = self.theme {
            audio.set_volume_over(id, 0., 0);
            audio.set_volume_over(id, self.gain * self.scale, 640);
        }
    }

    /// Only the active play screen ticks the score. Pause and workshop
    /// overlays therefore do not spend bars of the covered flight.
    pub fn tick(&mut self, dt: f64) {
        if self.theme.is_some() {
            self.position += dt;
        }
    }

    pub fn stop(&mut self, a: &mut Audio) {
        if let Some(id) = self.outgoing.take() {
            a.stop(id, 0);
        }
        if let Some((key, id)) = self.theme.take() {
            self.bookmarks.insert(key, self.position);
            a.stop(id, 120);
            self.outgoing = Some(id);
        }
        if let Some(id) = self.answer.take() {
            a.stop(id, 0);
        }
    }

    pub fn enter(&mut self, a: &mut Audio, r: &Run, previous: Page) {
        use Page::*;
        let Some(((key, length), gain)) = scene(r) else {
            self.stop(a);
            return;
        };
        if let Some(id) = self.answer.take() {
            a.stop(id, 0);
        }
        self.gain = gain;
        if let Some((_, id)) = self.theme.filter(|(old, _)| *old == key) {
            a.set_volume_over(id, gain * self.scale, 310);
        } else {
            if let Some(id) = self.outgoing.take() {
                a.stop(id, 0);
            }
            if let Some((old, id)) = self.theme.take() {
                self.bookmarks.insert(old, self.position);
                if previous == Letter && r.page == Letter {
                    a.stop(id, 0);
                } else {
                    a.stop(id, 560);
                    self.outgoing = Some(id);
                }
            }
            let from_s = self
                .bookmarks
                .get(key)
                .copied()
                .unwrap_or_else(|| entry(r, key, length));
            self.position = from_s % length;
            let id = a.start_with(
                key,
                Bus::MUSIC,
                Start {
                    from_s: self.position,
                    looping: true,
                    volume: 0.006,
                    ..Start::ONCE
                },
            );
            a.set_volume_over(id, gain * self.scale, 590);
            self.theme = Some((key, id));
        }
        if previous != Parked {
            match r.page {
                Lift => self.accent(a, "ascent", 0.15),
                Landing => self.accent(a, "descent", 0.16),
                Postcard => self.accent(a, "arrival", 0.205),
                Thanks if r.at_receipt() => {}
                Thanks if r.payoff().is_some() => self.accent(a, "find", 0.13),
                Thanks => self.accent(
                    a,
                    if r.at == City::Vienna {
                        "carousel"
                    } else {
                        "parcel"
                    },
                    0.20,
                ),
                _ => {}
            }
        }
    }
    // Let a new souvenir speak first. Leaving the scene cancels the answer.
    pub fn souvenir(&mut self, a: &mut Audio, delay: f64) {
        self.answer = Some(a.start_with(
            "find",
            Bus::MUSIC,
            Start {
                volume: 0.157,
                at_s: Some(a.clock_s() + delay),
                ..Start::ONCE
            },
        ));
    }
    pub fn discovery(&mut self, a: &mut Audio) {
        self.accent(a, "find", 0.26);
    }
    fn accent(&mut self, a: &mut Audio, key: &str, gain: f32) {
        if let Some(id) = self.answer.take() {
            a.stop(id, 0);
        }
        self.answer = Some(one(a, key, Bus::MUSIC, gain, 1., 0.));
    }
    pub fn make_room(&mut self, a: &mut Audio, scale: f32) {
        if scale != self.scale {
            if let Some((_, id)) = self.theme {
                a.set_volume_over(
                    id,
                    self.gain * scale,
                    if scale < self.scale { 170 } else { 670 },
                );
            }
            self.scale = scale;
        }
    }
}

fn entry(r: &Run, key: &str, length: f64) -> f64 {
    use Page::*;
    let played = match r.page {
        Road | Lift => r.elapsed / r.rate(),
        Flight | Radio | Reply | Approach | Landing => r.flight_seconds() * r.progress(),
        _ => 0.,
    };
    // The first road, Tasman crossing and homecoming introduce their themes.
    // Other legs enter at a complete strain, including on reloaded journeys.
    if !key.starts_with("first_") || r.at == City::Auckland || key == HOME.0 {
        played
    } else {
        let strain =
            1 + (u64::from(r.at as u8) + 2 * u64::from(r.target as u8) + u64::from(r.seed)) % 3;
        played + length * strain as f64 / 4.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crossing::Site;

    #[test]
    fn first_tour_starts_with_the_theme_then_varies_its_entry() {
        let mut r = Run::default();
        r.page = Page::Flight;
        r.at = City::Auckland;
        r.target = City::Sydney;
        assert_eq!(entry(&r, TASMAN.0, TASMAN.1), 0.);
        r.at = City::Manila;
        r.target = City::Nairobi;
        let at_start = entry(&r, SOUTH.0, SOUTH.1);
        assert!(at_start > 0.);
        r.elapsed = r.duration().unwrap() * 0.5;
        assert!(entry(&r, SOUTH.0, SOUTH.1) > at_start);
        r.elapsed = 0.;
        r.at = City::CapeTown;
        r.target = City::Rio;
        assert_ne!(entry(&r, SOUTH.0, SOUTH.1), at_start);
        r.at = City::Honolulu;
        r.target = City::Auckland;
        assert_eq!(entry(&r, HOME.0, HOME.1), 0.);
    }

    #[test]
    fn first_tour_crossings_and_city_beds_have_variety_and_quiet_clues() {
        let mut r = Run::default();
        r.page = Page::Flight;
        for (from, to, track) in [
            (City::Auckland, City::Sydney, TASMAN),
            (City::Sydney, City::Manila, NORTH),
            (City::Manila, City::Nairobi, SOUTH),
            (City::Nairobi, City::CapeTown, TASMAN),
            (City::Honolulu, City::Auckland, HOME),
        ] {
            r.at = from;
            r.target = to;
            assert_eq!(scene(&r).unwrap().0, track);
        }
        r.at = City::BuenosAires;
        r.target = City::Honolulu;
        r.chart.via = Some(Site::Polar);
        assert_eq!(scene(&r).unwrap().0, ICE);
        for page in [
            Page::Encounter,
            Page::Souvenir,
            Page::Press,
            Page::Porch,
            Page::Promise,
        ] {
            r.page = page;
            assert!(scene(&r).is_none());
        }
        r.page = Page::Delivery;
        for city in [City::Vienna, City::Honolulu, City::Rio, City::Vancouver] {
            r.at = city;
            assert!(scene(&r).is_none());
        }
        r.at = City::BuenosAires;
        assert_eq!(scene(&r).unwrap().0 .0, "tune_buenos");
        r.at = City::Tokyo;
        assert_eq!(scene(&r).unwrap().0, PARCELS);
    }
}
