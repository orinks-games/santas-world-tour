//! The city keeps a separate delivery history. A postcard is issued on
//! arrival, before the errand. Only a finished errand earns tomorrow's mail.
mod bench;
mod letters;
mod prompts;
pub(crate) use bench::{weight, SIGNALS};
pub use bench::{Bench, Job};
pub use letters::Story;

use crate::{Book, City, Page, Run};
use serde::{Deserialize, Serialize};
use City::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Guide {
    Pony,
    Fantail,
    Bell,
}

impl Guide {
    pub fn rhythm(self) -> [u8; 2] {
        match self {
            Self::Pony => [2, 1],
            Self::Fantail => [1, 2],
            Self::Bell => [2, 2],
        }
    }

    pub fn signal(self) -> &'static str {
        match self {
            Self::Pony => "Two taps, then one",
            Self::Fantail => "One tap, then two",
            Self::Bell => "Two taps, then two",
        }
    }
}

/// A new picture on the reverse of the existing postcard. No stored English
/// and no additional card counter. The variant determines the picture and cue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stamp {
    Pony,
    Fantail,
    Hum,
    Strum,
    Parcels,
    Train,
    Sail,
    Fish,
    Door,
    Roll(Guide),
    Forest,
    Ballet,
    Puppet,
    Tin,
    Globe,
    Ship(Guide),
    Breakfast,
    Chorus,
    Kitchen,
    Attic,
    Courtyard,
    Carriage,
    Counterpoint,
    Ribbons,
}

impl Stamp {
    /// Reopen only the decision which can change the present. Nothing is
    /// taken out of the album. Initial focus is on the other possibility.
    fn encore(self) -> Option<(Bench, usize)> {
        use Bench::*;
        use Stamp::*;
        Some(match self {
            Pony | Fantail => (Cart { fitted: true }, usize::from(self == Pony)),
            Hum | Strum => (Duet { lead: None }, if self == Hum { 2 } else { 0 }),
            Sail | Fish => (Lantern { sheet: Some(0) }, if self == Sail { 2 } else { 1 }),
            Forest | Ballet => (Comic { drawn: true }, usize::from(self == Forest)),
            Tin | Globe => (Sled { left: 0 }, usize::from(self == Tin)),
            Kitchen | Attic => (Book { room: 0 }, usize::from(self == Kitchen)),
            Breakfast | Chorus => (
                Mixer {
                    voice: 2,
                    ready: true,
                },
                usize::from(self == Breakfast),
            ),
            Parcels | Train | Door | Roll(_) | Puppet | Ship(_) | Courtyard | Carriage
            | Counterpoint | Ribbons => return None,
        })
    }

    pub fn city(self) -> City {
        use Stamp::*;
        match self {
            Pony | Fantail => Auckland,
            Hum | Strum => Wellington,
            Parcels => Sydney,
            Train => Tokyo,
            Sail | Fish => Manila,
            Door => Istanbul,
            Roll(_) => Vienna,
            Forest | Ballet => London,
            Puppet => NewYork,
            Tin | Globe => Montreal,
            Ship(_) => Vancouver,
            Breakfast | Chorus => Honolulu,
            Kitchen | Attic => Reykjavik,
            Courtyard => Nairobi,
            Carriage => CapeTown,
            Counterpoint => Rio,
            Ribbons => BuenosAires,
        }
    }
}

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Archive {
    pub served: Vec<City>,
    pub stamps: Vec<Stamp>,
}

fn unique<T: PartialEq>(items: &[T], limit: usize) -> bool {
    items.len() <= limit
        && items
            .iter()
            .enumerate()
            .all(|(i, x)| !items[..i].contains(x))
}

impl Archive {
    pub fn valid(&self) -> bool {
        unique(&self.served, 17)
            && unique(&self.stamps, 28)
            && self.stamps.iter().all(|s| self.served.contains(&s.city()))
    }

    pub fn latest(&self, city: City) -> Option<Stamp> {
        self.stamps.iter().rev().find(|s| s.city() == city).copied()
    }

    fn record(&mut self, city: City, stamp: Option<Stamp>) {
        if !self.served.contains(&city) {
            self.served.push(city);
        }
        if let Some(s) = stamp {
            // Keep the most recent picture first when turning this card over.
            self.stamps.retain(|x| *x != s);
            self.stamps.push(s);
        }
    }
}

/// This snapshot changes only when the player switches letters. An old
/// journey has the empty default and plays its original stories to the end.
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Round {
    pub eligible: Vec<City>,
    pub replay: Vec<City>,
    pub previous: Vec<Stamp>,
    pub signed: Vec<Stamp>,
    pub job: Option<Job>,
}

impl Round {
    pub fn offered(&self, city: City) -> bool {
        self.eligible.contains(&city)
    }

    pub fn follow_up(&self, city: City) -> bool {
        self.offered(city) && !self.replay.contains(&city)
    }

    pub fn toggle(&mut self, city: City) {
        if !self.offered(city) {
            return;
        }
        if self.replay.contains(&city) {
            self.replay.retain(|&c| c != city);
        } else {
            self.replay.push(city);
        }
    }

    pub fn stamp(&self, city: City) -> Option<Stamp> {
        self.signed.iter().find(|s| s.city() == city).copied()
    }

    pub fn last(&self, city: City) -> Option<Stamp> {
        self.previous.iter().find(|s| s.city() == city).copied()
    }

    pub fn guide(&self) -> Guide {
        match self.stamp(Auckland) {
            Some(Stamp::Pony) => Guide::Pony,
            Some(Stamp::Fantail) => Guide::Fantail,
            _ => Guide::Bell,
        }
    }
}

impl Book {
    pub(crate) fn history(&mut self) -> &mut Archive {
        if self.album.archive.is_none() {
            // Older builds knew the most recent trip's deliveries. Import
            // additional guaranteed visits only. Landing in Sydney at the
            // end of a short chapter never implies Jack received his cake.
            let mut a = Archive::default();
            for &city in &self.run.delivered {
                a.record(city, None);
            }
            use crate::progress::Badge;
            if self.album.badges.contains(&Badge::FirstBell) || self.cards.contains(&Auckland) {
                a.record(Auckland, None);
            }
            if self.album.badges.contains(&Badge::HighRoad) {
                a.record(Reykjavik, None);
            }
            if self.album.tours > 0 {
                for city in [Auckland, Sydney, Istanbul, London, Vancouver, Honolulu] {
                    a.record(city, None);
                }
                // A legacy card alone cannot tell us if a player stopped at
                // the door. Only infer earlier branches when all older trips
                // were completed. The current trip may still be in progress.
                let open = u32::from(self.run.active() && self.run.page != Page::End);
                if self.album.started == self.chapters.saturating_add(open) {
                    for &city in &self.cards {
                        if !self.run.visited.contains(&city) {
                            a.record(city, None);
                        }
                    }
                }
            }
            self.album.archive = Some(a);
        }
        self.album.archive.as_mut().unwrap()
    }

    pub(crate) fn postbag(&mut self, chapter: bool) -> Round {
        let a = self.history();
        if chapter {
            return Round::default();
        }
        Round {
            eligible: a.served.clone(),
            previous: a.served.iter().filter_map(|&c| a.latest(c)).collect(),
            ..Round::default()
        }
    }

    pub(crate) fn mark_delivery(&mut self) {
        let city = self.run.at;
        let stamp = self.run.round.stamp(city);
        self.history().record(city, stamp);
    }

    pub(crate) fn mail_valid(&self) -> bool {
        let r = &self.run;
        let s = &r.round;
        if self.album.archive.as_ref().is_some_and(|a| !a.valid())
            || (r.chapter && *s != Round::default())
            || !unique(&s.eligible, 17)
            || !unique(&s.replay, 17)
            || s.replay
                .iter()
                .any(|&c| !s.offered(c) || !r.visited.contains(&c))
            || !unique(&r.delivered, 17)
            || s.eligible.iter().any(|c| {
                self.album
                    .archive
                    .as_ref()
                    .is_none_or(|a| !a.served.contains(c))
            })
        {
            return false;
        }
        for items in [&s.signed, &s.previous] {
            if items.len() > 17
                || items.iter().enumerate().any(|(i, v)| {
                    !s.offered(v.city())
                        || items[..i].iter().any(|x| x.city() == v.city())
                        || self
                            .album
                            .archive
                            .as_ref()
                            .is_none_or(|a| !a.stamps.contains(v))
                })
            {
                return false;
            }
        }
        if s.signed.iter().any(|v| {
            !self.cards.contains(&v.city())
                || !r.delivered.contains(&v.city())
                || !s.follow_up(v.city())
                || matches!(v,Stamp::Ship(g)|Stamp::Roll(g) if *g!=s.guide())
        }) || r
            .delivered
            .iter()
            .any(|&c| s.follow_up(c) && s.stamp(c).is_none())
            || (r.returning() && matches!(r.page, Page::Gift | Page::Place | Page::Reunion))
            || (matches!(r.page, Page::Letter | Page::Delivery)
                && r.delivered.contains(&r.at)
                && !(r.at_desk()
                    && r.delivered.last() == Some(&r.at)
                    && s.stamp(r.at).and_then(Stamp::encore).is_some()))
            || (r.page == Page::Thanks && !r.delivered.contains(&r.at))
        {
            return false;
        }
        if r.page == Page::Delivery && r.returning() {
            return s.job.as_ref().is_some_and(|j| j.valid(r.at));
        }
        s.job.is_none()
    }
}

impl Run {
    pub fn returning(&self) -> bool {
        self.round.follow_up(self.at)
    }
    pub fn at_desk(&self) -> bool {
        self.returning() && self.page == Page::Delivery
    }
    pub fn at_letters(&self) -> bool {
        self.page == Page::Letter && self.round.offered(self.at)
    }
    pub fn at_receipt(&self) -> bool {
        self.page == Page::Thanks && self.returning()
    }
    pub fn has_encore(&self) -> bool {
        self.at_receipt() && self.round.stamp(self.at).and_then(Stamp::encore).is_some()
    }
    pub(crate) fn encore(&mut self) {
        if let Some((bench, focus)) = self.round.stamp(self.at).and_then(Stamp::encore) {
            self.change(Page::Delivery);
            self.round.job = Some(Job { bench, misses: 0 });
            self.cursor = focus;
        }
    }
    pub(crate) fn deliver_return(&mut self) -> bool {
        let guide = self.round.guide();
        let job = self.round.job.as_mut().unwrap();
        let before = job.bench;
        if let Some(mark) = job.act(self.cursor, guide) {
            if let Some(old) = self.round.signed.iter_mut().find(|s| s.city() == self.at) {
                *old = mark;
            } else {
                self.round.signed.push(mark);
                self.delivered.push(self.at);
            }
            self.round.job = None;
            true
        } else {
            if job.new_options(before) {
                self.cursor = 0;
            }
            false
        }
    }
}
