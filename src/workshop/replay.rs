//! Build a separate, disposable scene. No advance of the touring Book,
//! no clock spent and no opportunity for a rehearsal to mint a souvenir.
use crate::{
    crossing::{Activity, Echo, Site},
    geography::START,
    season::{Guide, Stamp},
    Book, City, Page, Run,
};
use City::*;

pub(super) fn letter(city: City, face: Option<Stamp>) -> Book {
    let mut r = Run {
        page: Page::Letter,
        at: city,
        target: city,
        utc: START,
        speed: 2,
        visited: vec![city],
        ..Run::default()
    };
    if let Some(stamp) = face {
        r.round.eligible.push(city);
        // Bring the actual postmark on the selected card, even if this
        // year's traveller chose the other carving.
        if let Stamp::Roll(g) | Stamp::Ship(g) = stamp {
            match g {
                Guide::Pony => r.round.signed.push(Stamp::Pony),
                Guide::Fantail => r.round.signed.push(Stamp::Fantail),
                Guide::Bell => {}
            }
        }
    }
    Book {
        run: r,
        ..Book::default()
    }
}
pub(super) fn stop(site: Site, echoes: &[Echo]) -> Book {
    let (at, target) = match site {
        Site::Lagoon => (Auckland, Sydney),
        Site::Theatre => (Manila, Istanbul),
        Site::Windows => (London, Reykjavik),
        Site::Station => (London, NewYork),
        Site::Polar => (BuenosAires, Honolulu),
        Site::Studio => (Vancouver, Honolulu),
    };
    let mut r = Run {
        page: Page::Encounter,
        at,
        target,
        utc: START,
        speed: 2,
        visited: vec![at],
        ..Run::default()
    };
    if site == Site::Studio {
        // Start with the instruments
        // of the saved tape, including the two fallback samples.
        if let Some(Echo::Song(chord)) = echoes.iter().find(|e| e.site() == site) {
            for &tone in chord {
                let sample = Echo::Sound(tone);
                if !r.echoes.contains(&sample) {
                    r.echoes.push(sample)
                }
            }
        }
        if r.echoes == [Echo::Sound(crate::crossing::Tone::Bell)] {
            r.echoes.push(Echo::Sound(crate::crossing::Tone::Water));
        }
        for &sample in echoes.iter().rev() {
            if matches!(sample, Echo::Sound(_))
                && !r.echoes.iter().any(|e| e.site() == sample.site())
            {
                r.echoes.push(sample);
            }
        }
    }
    r.chart.via = Some(site);
    r.chart.activity = Some(Activity::new(site));
    Book {
        run: r,
        ..Book::default()
    }
}
