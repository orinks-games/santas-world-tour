//! Small, reversible toys. The state on the table is also the state used by
//! the artist, sound designer and reader. Assistance is local to each step.
use super::{Guide, Stamp};
use crate::City::{self, *};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bench {
    Southern { city: City, step: u8 },
    Cart { fitted: bool },
    Duet { lead: Option<u8> },
    Counter { sent: u8, parcel: Option<u8> },
    Railway { cars: [u8; 3] },
    Lantern { sheet: Option<u8> },
    Landing { door: u8 },
    Drums { beats: [u8; 2] },
    Comic { drawn: bool },
    Lift { floor: u8, loaded: bool },
    Sled { left: u8 },
    Book { room: u8 },
    Fleet { boat: Option<u8> },
    Mixer { voice: u8, ready: bool },
}
use Bench::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub bench: Bench,
    pub misses: u8,
}

enum Action {
    Check(Stamp),
    Next,
    Adjust,
    Miss,
}
use Action::*;

pub const CARS: [&str; 3] = ["Reading lamp", "Book crate", "Cake wagon"];
pub const PARCELS: [&str; 3] = [
    "A whistle on a salty cord",
    "A roll of music",
    "A bag of wool",
];
pub const OWNERS: [&str; 3] = ["Knitting circle", "Ferry crew", "Choir"];
pub const DOORS: [&str; 4] = [
    "First door. A rolling pin rattles on a board.",
    "Second door. A clock strikes three.",
    "Third door. A spoon circles a tea glass.",
    "Fourth door. A cello holds a long note.",
];
pub const SHEETS: [&str; 3] = [
    "Star, boat and fish",
    "Star, boat and moon",
    "Star, fish and shell",
];
pub const SHIPS: [&str; 3] = ["Cedar", "Maple", "Fir"];
pub const SIGNALS: [Guide; 3] = [Guide::Fantail, Guide::Pony, Guide::Bell];
pub fn weight(mask: u8) -> u8 {
    (0..4).filter(|i| mask & (1 << i) != 0).map(|i| i + 1).sum()
}

impl Job {
    pub fn new(city: City) -> Self {
        let bench = match city {
            Nairobi | CapeTown | Rio | BuenosAires => Southern { city, step: 0 },
            Auckland => Cart { fitted: false },
            Wellington => Duet { lead: None },
            Sydney => Counter {
                sent: 0,
                parcel: None,
            },
            Tokyo => Railway { cars: [2, 0, 1] },
            Manila => Lantern { sheet: None },
            Istanbul => Landing { door: 0 },
            Vienna => Drums { beats: [0, 0] },
            London => Comic { drawn: false },
            NewYork => Lift {
                floor: 0,
                loaded: false,
            },
            Montreal => Sled { left: 0 },
            Reykjavik => Book { room: 0 },
            Vancouver => Fleet { boat: None },
            Honolulu => Mixer {
                voice: 0,
                ready: false,
            },
        };
        Self { bench, misses: 0 }
    }

    pub fn valid(&self, c: City) -> bool {
        if self.misses > 2 {
            return false;
        }
        match (self.bench, c) {
            (Southern { city, step }, Nairobi | CapeTown | Rio | BuenosAires) => {
                city == c && step < 3
            }
            (Cart { .. }, Auckland) | (Comic { .. }, London) => true,
            (Duet { lead }, Wellington) => matches!(lead, None | Some(0 | 2)),
            (Counter { sent, parcel }, Sydney) => {
                sent < 7 && parcel.is_none_or(|p| p < 3 && sent & (1 << p) == 0)
            }
            (Railway { mut cars }, Tokyo) => {
                cars.sort_unstable();
                cars == [0, 1, 2]
            }
            (Lantern { sheet }, Manila) => sheet.is_none_or(|x| x < 3),
            (Landing { door }, Istanbul) => door < 4,
            (Drums { beats }, Vienna) => beats.into_iter().all(|x| x <= 2),
            (Lift { floor, .. }, NewYork) => floor <= 4,
            (Sled { left }, Montreal) => left < 16,
            (Book { room }, Reykjavik) => room <= 2,
            (Fleet { boat }, Vancouver) => boat.is_none_or(|n| n < 3),
            (Mixer { voice, ready }, Honolulu) => voice <= 4 && (!ready || voice == 2),
            _ => false,
        }
    }

    pub fn options(&self) -> &'static [&'static str] {
        match self.bench {
            Southern { city, .. } => crate::southern::return_job(city).options,
            Cart { fitted: false } => &["Round hole", "D-shaped hole", "Square hole"],
            Cart { .. } => &["Carved pony", "Carved fantail"],
            Duet { .. } => &[
                "Tui humming at Kelburn",
                "Wind in the open door",
                "Ukulele at Lambton Quay",
            ],
            Counter { parcel: None, .. } => &PARCELS,
            Counter { .. } => &OWNERS,
            Railway { .. } => &["Swap the first two", "Swap the last two", "Send the train"],
            Lantern { sheet: None } => &SHEETS,
            Lantern { .. } => &[
                "Star, boat and fish",
                "Star, boat and moon",
                "Star, fish and shell",
                "Lift off the first sheet",
            ],
            Landing { .. } => &["Next door", "Previous door", "Leave the toy here"],
            Drums { .. } => &[
                "Turn the first drum",
                "Turn the second drum",
                "Try the handle",
            ],
            Comic { drawn: false } => &[
                "A pair of boots growing roots",
                "A pair of skis",
                "A pair of boots sprouting wings",
            ],
            Comic { .. } => &["A forest in the ward", "A ballet of trees"],
            Lift { .. } => &["Up two floors", "Down one floor", "Open the doors"],
            Sled { .. } => &[
                "Scarf, one",
                "Snow globe, two",
                "Wooden duck, three",
                "Biscuit tin, four",
                "Send the sled",
            ],
            Book { room: 0 } => &[
                "Open the painted door",
                "Climb the paper stair",
                "Turn the brass key",
            ],
            Book { room: 1 } => &[
                "Look beneath the mixing bowl",
                "Lift the lid of the flour tin",
                "Back to the hall",
            ],
            Book { .. } => &[
                "Unroll the map",
                "Look under the paper boat",
                "Back to the hall",
            ],
            Fleet { boat: None } => &SHIPS,
            Fleet { .. } => &["Pass the parcel to this boat", "Try another boat"],
            Mixer { ready: false, .. } => &[
                "Give the reader one more mark",
                "Give the crowd one more mark",
                "Try the broadcast",
            ],
            Mixer { .. } => &[
                "A breakfast reading at the gate",
                "A chorus with the whole street",
            ],
        }
    }

    /// Reset focus only when the action list changes. Repeating a drum turn
    /// or a lift movement must never require reselecting the same control.
    pub fn new_options(&self, old: Bench) -> bool {
        let other = Self {
            bench: old,
            misses: 0,
        };
        self.options() != other.options()
            || matches!(
                (old, self.bench),
                (Duet { lead: None }, Duet { lead: Some(_) })
            )
    }

    pub fn act(&mut self, i: usize, guide: Guide) -> Option<Stamp> {
        if i >= self.options().len() {
            return None;
        }
        match self.bench.step(i, guide) {
            Check(s) => return Some(s),
            Next => self.misses = 0,
            Adjust => {}
            Miss => self.misses = (self.misses + 1).min(2),
        }
        None
    }
}

impl Bench {
    fn step(&mut self, i: usize, guide: Guide) -> Action {
        use Stamp::*;
        match self {
            Southern { city, step } => {
                let job = crate::southern::return_job(*city);
                if i != job.order[usize::from(*step)] {
                    return Miss;
                }
                if *step == 2 {
                    return Check(job.stamp);
                }
                *step += 1;
                Next
            }
            Cart { fitted } if !*fitted => {
                if i != 1 {
                    return Miss;
                }
                *fitted = true;
                Next
            }
            Cart { .. } => Check(if i == 0 { Pony } else { Fantail }),
            Duet { lead } => {
                if i == 1 || *lead == Some(i as u8) {
                    return Miss;
                }
                if let Some(first) = *lead {
                    return Check(if first == 0 { Hum } else { Strum });
                }
                *lead = Some(i as u8);
                Next
            }
            Counter { sent, parcel } => {
                if let Some(p) = *parcel {
                    if (p + 1) % 3 != i as u8 {
                        return Miss;
                    }
                    *sent |= 1 << p;
                    *parcel = None;
                    if *sent == 7 {
                        return Check(Parcels);
                    }
                } else {
                    if *sent & (1 << i) != 0 {
                        return Miss;
                    }
                    *parcel = Some(i as u8);
                }
                Next
            }
            Railway { cars } => {
                if i < 2 {
                    cars.swap(i, i + 1);
                    Adjust
                } else if *cars == [0, 1, 2] {
                    Check(Train)
                } else {
                    Miss
                }
            }
            Lantern { sheet } => {
                if i == 3 {
                    *sheet = None;
                    return Next;
                }
                if let Some(first) = *sheet {
                    if first == i as u8 {
                        return Miss;
                    }
                    match (first, i) {
                        (0, 1) | (1, 0) => Check(Sail),
                        (0, 2) | (2, 0) => Check(Fish),
                        _ => Miss,
                    }
                } else {
                    *sheet = Some(i as u8);
                    Next
                }
            }
            Landing { door } => match i {
                0 | 1 => {
                    *door = (*door + if i == 0 { 1 } else { 3 }) % 4;
                    Adjust
                }
                _ if *door == 2 => Check(Door),
                _ => Miss,
            },
            Drums { beats } => {
                if i < 2 {
                    beats[i] = (beats[i] + 1) % 3;
                    Adjust
                } else if *beats == guide.rhythm() {
                    Check(Roll(guide))
                } else {
                    Miss
                }
            }
            Comic { drawn } if !*drawn => {
                if i != 0 {
                    return Miss;
                }
                *drawn = true;
                Next
            }
            Comic { .. } => Check(if i == 0 { Forest } else { Ballet }),
            Lift { floor, loaded } => match i {
                0 if *floor <= 2 => {
                    *floor += 2;
                    Adjust
                }
                1 if *floor > 0 => {
                    *floor -= 1;
                    Adjust
                }
                2 if *floor == 2 && !*loaded => {
                    *loaded = true;
                    Next
                }
                2 if *floor == 3 && *loaded => Check(Puppet),
                _ => Miss,
            },
            Sled { left } => {
                if i < 4 {
                    *left ^= 1 << i;
                    Adjust
                } else if weight(*left) == 5 {
                    Check(if *left == 9 { Tin } else { Globe })
                } else {
                    Miss
                }
            }
            Book { room } => match (*room, i) {
                (0, 0 | 1) => {
                    *room = i as u8 + 1;
                    Next
                }
                (1, 1) => Check(Kitchen),
                (2, 0) => Check(Attic),
                (1 | 2, 2) => {
                    *room = 0;
                    Next
                }
                _ => Miss,
            },
            Fleet { boat } => {
                if let Some(b) = *boat {
                    if i == 1 {
                        *boat = None;
                        return Adjust;
                    }
                    if SIGNALS[b as usize] == guide {
                        Check(Ship(guide))
                    } else {
                        Miss
                    }
                } else {
                    *boat = Some(i as u8);
                    Adjust
                }
            }
            Mixer { ready: true, .. } => Check(if i == 0 { Breakfast } else { Chorus }),
            Mixer { voice, ready } => match i {
                0 if *voice < 4 => {
                    *voice += 1;
                    Adjust
                }
                1 if *voice > 0 => {
                    *voice -= 1;
                    Adjust
                }
                2 if *voice == 2 => {
                    *ready = true;
                    Next
                }
                _ => Miss,
            },
        }
    }
}
