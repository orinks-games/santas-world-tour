use crate::{radio::Memory, Book, City};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ending {
    Keeper,
    Maker,
    Choir,
}

impl Ending {
    pub fn name(self) -> &'static str {
        match self {
            Self::Keeper => "A light left on",
            Self::Maker => "The first workshop",
            Self::Choir => "The Christmas relay",
        }
    }
    pub fn story(self) -> &'static str {
        match self {
            Self::Keeper=>"Nell fastens the spare bell above her lighthouse door. Come in whenever you see the lamp, she says. Next year the first parcel goes by sea.",
            Self::Maker=>"Otto opens a parcel with his own bell inside. By teatime Maia has her first carving lesson by radio. Her horse has two crooked ears.",
            Self::Choir=>"Kai plays the bell on the open channel. One by one the cities call back. Grandpa opens the gate and carries the radio out to the beans.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Badge {
    FirstBell,
    Around,
    ADozen,
    HighRoad,
    BothSides,
    ThreeStories,
}
impl Badge {
    pub fn name(self) -> &'static str {
        match self {
            Self::FirstBell => "Open gate. Reunite Maia's family.",
            Self::Around => "Full circle. Complete a world tour.",
            Self::ADozen => "A full sack. Deliver to twelve cities in one night.",
            Self::HighRoad => "North star. Deliver a book in Reykjavík.",
            Self::BothSides => "Both sides of the dial. Find two replies to the same call.",
            Self::ThreeStories => "Three Christmases. Collect every ending.",
        }
    }
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Album {
    pub started: u32,
    pub archive: Option<crate::season::Archive>,
    pub tours: u32,
    pub memories: Vec<Memory>,
    pub echoes: Vec<crate::crossing::Echo>,
    pub badges: Vec<Badge>,
    pub endings: Vec<Ending>,
    pub glass: bool,
    pub compass: bool,
    pub runners: bool,
    pub lamp: Lamp,
    pub christmas: Option<crate::home::Christmas>,
}
impl Album {
    fn badge(&mut self, b: Badge) {
        if !self.badges.contains(&b) {
            self.badges.push(b);
        }
    }
    pub fn remember(&mut self, m: Memory) {
        if !self.memories.contains(&m) {
            if self.memories.iter().any(|x| x.call == m.call) {
                self.badge(Badge::BothSides);
            }
            self.memories.push(m);
        }
    }
    pub fn delivery(&mut self, at: City) {
        if at == City::Auckland {
            self.badge(Badge::FirstBell);
        }
        if at == City::Reykjavik {
            self.badge(Badge::HighRoad);
        }
    }
    pub fn workshop(&self) -> Vec<&'static str> {
        vec![
            if !self.badges.contains(&Badge::FirstBell) {
                "Help Maia at the garden gate to unlock a lamp for the bike."
            } else if self.lamp == Lamp::Off {
                "Landing lamp available in Santa's workshop. Choose a sound to play when it's time to land."
            } else {
                "Landing lamp fitted. Change or remove the signal in Santa's workshop."
            },
            if self.glass {
                "Weather glass fitted. Flight plans include a three hour outlook."
            } else {
                "Complete the short chapter or the tour to fit the weather glass."
            },
            if self.compass {
                "Compass fitted. At a fork you get a bearing and the remaining distance to Honolulu by the shortest route."
            } else {
                "Finish a world tour to fit the route compass."
            },
            if self.runners {
                "Aurora runners fitted. Fly above the clouds and take the Reykjavík route from London."
            } else {
                "Finish a world tour to unlock the upper air and Reykjavík."
            },
        ]
    }
}
impl Book {
    pub fn complete(&mut self) {
        self.chapters = self.chapters.saturating_add(1);
        let a = &mut self.album;
        a.glass = true;
        if self.run.chapter {
            return;
        }
        a.tours = a.tours.saturating_add(1);
        a.compass = true;
        a.runners = true;
        a.badge(Badge::Around);
        if self.run.delivered.len() >= 12 {
            a.badge(Badge::ADozen);
        }
        let ending = self.run.outcome();
        self.run.ending = Some(ending);
        if !a.endings.contains(&ending) {
            a.endings.push(ending);
        }
        if a.endings.len() == 3 {
            a.badge(Badge::ThreeStories);
        }
    }
}

use crate::crossing::{Echo, Tone};

/// The tape follows the recorder, even when a later trip replaces its notes.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lamp {
    #[default]
    Off,
    Note(Tone),
    Tape,
}

impl Lamp {
    pub fn sound(self, a: &Album) -> Option<Echo> {
        match self {
            Lamp::Off => None,
            Lamp::Note(t) => Some(Echo::Sound(t)),
            Lamp::Tape => a
                .echoes
                .iter()
                .copied()
                .find(|e| matches!(e, Echo::Song(_))),
        }
    }
}

impl Album {
    pub fn signal(&self) -> Option<Echo> {
        self.lamp.sound(self)
    }
    pub(crate) fn lamps(&self) -> Vec<Lamp> {
        let mut signals = vec![Lamp::Off];
        if self.badges.contains(&Badge::FirstBell) {
            signals.push(Lamp::Note(Tone::Bell));
            signals.extend(self.echoes.iter().map(|e| match e {
                Echo::Sound(t) => Lamp::Note(*t),
                Echo::Song(_) => Lamp::Tape,
            }));
        }
        signals
    }
    pub(crate) fn lamp_valid(&self) -> bool {
        self.lamp == Lamp::Off || self.lamps().contains(&self.lamp)
    }
}

impl Book {
    /// Count the finished chapter once. Carry the actual leg, clock and
    /// delivery into a fresh tour without handing out Sydney's gift.
    pub(crate) fn onward(&mut self) {
        let leg = self.run.clone();
        self.start(false);
        let r = &mut self.run;
        r.at = City::Sydney;
        r.visited.push(City::Sydney);
        r.utc = leg.utc;
        r.kilometres = leg.kilometres;
        r.speed = leg.speed;
        r.replies = leg.replies;
        r.desk = leg.desk;
        r.delivered.push(City::Auckland);
        if r.round.offered(City::Auckland) {
            r.round.toggle(City::Auckland);
        }
        r.change(crate::Page::Pack);
    }
}
