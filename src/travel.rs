//! One clock for the wheels, the runner hinges, the sounds and the text.
//! No playback device, stereo separation or animation is required to play.
use crate::{City::*, Page, Run};

pub const EXTEND_LEFT: f64 = 1.40;
pub const EXTEND_RIGHT: f64 = 1.84;
pub const LOCK: f64 = 2.30;
pub const RETRACT_RIGHT: f64 = 1.32;
pub const RETRACT_LEFT: f64 = 1.76;
pub const WHEELS_DOWN: f64 = 2.26;
pub const CONTACT: f64 = 3.02;
pub const LANDING_SECS: f64 = 4.8;

pub fn ramp(x: f64, begin: f64, end: f64) -> f32 {
    let t = ((x - begin) / (end - begin)).clamp(0., 1.) as f32;
    t * t * (3. - 2. * t)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landmark {
    Ferry,
    Cable,
    Jetty,
    Railway,
    Lanterns,
    Bosphorus,
    Fair,
    Clock,
    Taxi,
    Plough,
    Flotilla,
    Books,
    Beach,
    Tasman,
    Valley,
    Reef,
    Inlet,
    Pass,
    River,
    Channel,
    Airliner,
    Peaks,
    Islands,
    Aurora,
    DateLine,
}

impl Landmark {
    pub fn side(self) -> f32 {
        use Landmark::*;
        match self {
            Cable | Railway | Lanterns | Taxi | Books | Tasman | Inlet | River | Channel
            | Peaks | DateLine => 1.,
            _ => -1.,
        }
    }
    pub fn description(self) -> &'static str {
        use Landmark::*;
        match self {
            Ferry => "Two low ferry whistles, left of the quay.",
            Cable => "The cable car rattles uphill on the right.",
            Jetty => "A double toot and a wash of water by the jetty on the left.",
            Railway => "The little train clatters past the bakery window on the right.",
            Lanterns => "Crickets chirp behind the lantern stall on the right.",
            Bosphorus => "A deep ship's horn from the left bank.",
            Fair => "A music box plays three notes to the left of the market.",
            Clock => "The clock strikes to the left, down by the river.",
            Taxi => "Two short taxi horns on the right of the rink.",
            Plough => "A plough scrapes the snow off the street on the left.",
            Flotilla => "A boat answers the carol ships on the left.",
            Books => "Church bells ring above the bookshop on the right.",
            Beach => "Waves break beside the palms on the left.",
            Tasman => "A ship sounds its horn far below on the right.",
            Valley => "A distant train threads the valley to the left.",
            Reef => "Surf foams along the reef to the left.",
            Inlet => "A fishing boat passes the headland on the right.",
            Pass => "The wind sings through a pass on the left.",
            River => "Bells carry up the river from the right.",
            Channel => "A liner calls from the right as the coast comes into sight.",
            Airliner => "An airliner slips by below on the left.",
            Peaks => "A train rounds the mountain to the right.",
            Islands => "A wave breaks on the island to the left.",
            Aurora => "A high ringing note from the lights on the left.",
            DateLine => "Maia's bell sounds again to the right, across the date line.",
        }
    }
}

impl Run {
    pub fn landmark(&self) -> Option<Landmark> {
        use Landmark::*;
        Some(match self.page {
            Page::Road => match self.at {
                Auckland => Ferry,
                Wellington => Cable,
                Sydney => Jetty,
                Tokyo => Railway,
                Manila => Lanterns,
                Istanbul => Bosphorus,
                Vienna => Fair,
                London => Clock,
                NewYork => Taxi,
                Montreal => Plough,
                Vancouver => Flotilla,
                Reykjavik => Books,
                Honolulu => Beach,
                Nairobi => Fair,
                CapeTown => Cable,
                Rio => Beach,
                BuenosAires => Lanterns,
            },
            Page::Flight => match self.target {
                Auckland => DateLine,
                Wellington => Valley,
                Sydney => Tasman,
                Tokyo => Reef,
                Manila => Inlet,
                Istanbul => Pass,
                Vienna => River,
                London => Channel,
                Montreal if self.at == NewYork => Valley,
                NewYork | Montreal => Airliner,
                Vancouver => Peaks,
                Reykjavik => Aurora,
                Honolulu => Islands,
                Nairobi => Inlet,
                CapeTown | Rio => Channel,
                BuenosAires => River,
            },
            _ => return None,
        })
    }
    pub fn pass_fraction(&self) -> f64 {
        if self.page == Page::Road {
            0.46
        } else {
            0.31
        }
    }

    pub fn pass_time(&self) -> f64 {
        self.pass_fraction() * self.duration().unwrap_or_default()
    }

    /// Height in regular cruise units. The wheel contact and the start
    /// of the rollout must not depend on the player's display settings.
    pub fn altitude(&self) -> f32 {
        match self.page {
            Page::Lift => ramp(self.elapsed, 0.32, 7.45),
            Page::Flight | Page::Radio | Page::Reply => {
                let high = if self.high { 1.35 } else { 1. };
                let near = ramp(self.fraction() as f64, 0.8, 1.);
                high - (high - 0.58) * near
            }
            Page::Approach => 0.58,
            Page::Encounter | Page::Souvenir => 0.23,
            Page::Landing => 0.58 * (1. - ramp(self.elapsed, 0., CONTACT)),
            _ => 0.,
        }
    }
    pub fn runners(&self) -> [f32; 2] {
        match self.page {
            Page::Lift => [EXTEND_LEFT, EXTEND_RIGHT].map(|t| ramp(self.elapsed, t, t + 0.46)),
            Page::Landing => {
                [RETRACT_LEFT, RETRACT_RIGHT].map(|t| 1. - ramp(self.elapsed, t, t + 0.46))
            }
            Page::Flight | Page::Approach | Page::Radio | Page::Reply => [1., 1.],
            _ => [0., 0.],
        }
    }

    pub fn cue_caption(&self) -> Option<&'static str> {
        let t = self.elapsed;
        match self.page {
            Page::Lift => Some(if t < EXTEND_LEFT {
                "Engine rising. Wheels leave the road."
            } else if t < LOCK {
                "Runners unfolding, left then right."
            } else if t < 4.8 {
                "Both runners locked. Wind building."
            } else {
                "Climbing above the rooftops."
            }),
            Page::Landing => Some(if t < RETRACT_RIGHT {
                "Descending. The wind falls away."
            } else if t < WHEELS_DOWN {
                "Runners folding, right then left."
            } else if t < CONTACT {
                "Wheels locked down."
            } else {
                "Touchdown. Tyres rolling to a stop."
            }),
            Page::Road | Page::Flight => {
                let since = self.elapsed - self.pass_time();
                (0.0..3.6)
                    .contains(&since)
                    .then(|| self.landmark().unwrap().description())
            }
            _ => None,
        }
    }
}
