//! Grandma has the press line. A desk page waits for the player like a letter,
//! so a fast flight and a leisurely one lead to exactly the same conversations.
mod copy;
mod lines;
pub(crate) mod production;
use crate::{adventure::Card, City, Page, Run};
pub use lines::takes;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lead {
    Gate,
    Cart,
    Deck,
    Quay,
}

impl Lead {
    fn in_sydney(run: &Run) -> Self {
        match run.reply(City::Sydney) {
            Some(Card::Solo) => Self::Deck,
            Some(Card::Quay) => Self::Quay,
            _ if run.round.stamp(City::Auckland).is_some() => Self::Cart,
            _ => Self::Gate,
        }
    }

    pub fn options(self) -> [&'static str; 2] {
        match self {
            Self::Gate => [
                "Name Maia and tell her story",
                "No names. Let the family bell speak",
            ],
            Self::Cart => [
                "Maia, the new postmistress",
                "The neighbours who filled the cart",
            ],
            Self::Deck => [
                "June, who brought the first note",
                "The crew who made room on deck",
            ],
            Self::Quay => [
                "The people who sang on the quay",
                "The ferry crew who turned back",
            ],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Update {
    Ferry,
    Roof,
    ModelFerry,
    CourtyardCard,
}

impl Update {
    fn delivered(run: &Run) -> Option<Self> {
        let replay = run.round.stamp(run.at).is_some();
        match (run.at, replay) {
            (City::Istanbul, false) => Some(Self::Ferry),
            (City::Nairobi, false) => Some(Self::Roof),
            (City::Istanbul, true) => Some(Self::ModelFerry),
            (City::Nairobi, true) => Some(Self::CourtyardCard),
            _ => None,
        }
    }

    fn city(self) -> City {
        match self {
            Self::Ferry | Self::ModelFerry => City::Istanbul,
            Self::Roof | Self::CourtyardCard => City::Nairobi,
        }
    }
}

/// The lead is frozen at the Sydney postcard. Workshop replays cannot
/// rewrite the news. A chapter report stays in the log after continuing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Byline {
    pub lead: Lead,
    pub second: bool,
    pub short: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update: Option<Update>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Desk {
    Brakes,
    Credit(Lead),
    Filed(Byline),
    Report(Byline),
    Update(Byline),
    Envelope(Byline),
    LastWord(Byline),
}

impl Desk {
    pub(crate) fn heading(self) -> &'static str {
        match self {
            Self::Brakes => "Private call. Grandma, your new press officer.",
            Self::Credit(_) => "Private call. Grandma has the Sydney headlines.",
            Self::Filed(_) => "Private. Your answer to Grandma.",
            Self::Report(_) => "On air. Channel 3000, 87.7 FM.",
            Self::Update(_) => "On air. Channel 3000, 87.7 FM. Short Parcel Desk update.",
            Self::Envelope(_) => "Private call. A favour from Grandma.",
            Self::LastWord(_) => "On air. Channel 3000, 87.7 FM.",
        }
    }
    pub(crate) fn on_air(self) -> bool {
        matches!(self, Self::Report(_) | Self::Update(_) | Self::LastWord(_))
    }
    pub(crate) fn history(self) -> Vec<Self> {
        use Desk::*;
        let mut items = vec![Brakes];
        let b = match self {
            Brakes => return items,
            Credit(_) => {
                items.push(self);
                return items;
            }
            Filed(b) | Report(b) | Update(b) | Envelope(b) | LastWord(b) => b,
        };
        items.extend([Credit(b.lead), Filed(b)]);
        if !matches!(self, Filed(_)) {
            items.push(Report(Byline { update: None, ..b }));
        }
        if b.update.is_some() {
            items.push(Update(b));
        }
        if matches!(self, Envelope(_) | LastWord(_)) {
            items.push(Envelope(b));
        }
        if matches!(self, LastWord(_)) {
            items.push(LastWord(b));
        }
        items
    }

    pub(crate) fn valid(self, run: &Run) -> bool {
        use Desk::*;
        let live = run.page == Page::Press;
        match self {
            Brakes => !live || (run.at == City::Auckland && run.delivered.is_empty()),
            Credit(lead) => live && run.at == City::Sydney && lead == Lead::in_sydney(run),
            Filed(b) | Report(b) | Update(b) | Envelope(b) | LastWord(b) => {
                if b.lead != Lead::in_sydney(run)
                    || !run.visited.contains(&City::Sydney)
                    || (run.chapter && !b.short)
                    || b.update.is_some_and(|update| {
                        run.chapter || !run.delivered.contains(&update.city())
                    })
                {
                    return false;
                }
                match self {
                    Filed(_) => !live && !b.short && run.at == City::Sydney,
                    Report(_) => {
                        !live
                            || (run.at == City::Sydney
                                && b.short == run.chapter
                                && (b.short || run.delivered.contains(&City::Sydney)))
                    }
                    Update(_) => b.update.is_some_and(|update| {
                        !live
                            || (run.at == update.city()
                                && self::Update::delivered(run) == Some(update))
                    }),
                    Envelope(_) => {
                        !run.chapter
                            && (run.delivered.contains(&City::London)
                                || run.delivered.contains(&City::BuenosAires))
                            && (!live || matches!(run.at, City::London | City::BuenosAires))
                    }
                    LastWord(_) => {
                        !run.chapter
                            && run.delivered.contains(&City::Honolulu)
                            && (!live || run.at == City::Honolulu)
                    }
                    _ => false,
                }
            }
        }
    }
}

impl Run {
    pub(crate) fn contact(&mut self, desk: Desk) -> Page {
        self.desk = Some(desk);
        Page::Press
    }

    pub(crate) fn credit(&mut self) -> Page {
        self.chart = Default::default();
        self.contact(Desk::Credit(Lead::in_sydney(self)))
    }

    pub(crate) fn news(&self) -> Option<Desk> {
        match (self.at, self.desk?) {
            (City::Sydney, Desk::Filed(b)) => Some(Desk::Report(b)),
            (City::Istanbul | City::Nairobi, Desk::Report(b)) if !self.chapter => {
                Update::delivered(self).map(|update| {
                    Desk::Update(Byline {
                        update: Some(update),
                        ..b
                    })
                })
            }
            (City::London | City::BuenosAires, Desk::Report(b) | Desk::Update(b)) => {
                Some(Desk::Envelope(b))
            }
            (City::Honolulu, Desk::Envelope(b)) => Some(Desk::LastWord(b)),
            _ => None,
        }
    }

    /// None hands a completed press call back to normal route selection.
    pub(crate) fn answer(&mut self) -> Option<Page> {
        use Desk::*;
        Some(match self.desk? {
            Brakes if self.chapter => Page::Road,
            Brakes => Page::Pack,
            Credit(lead) => {
                let b = Byline {
                    lead,
                    second: self.cursor == 1,
                    short: self.chapter,
                    update: None,
                };
                if self.chapter {
                    self.contact(Report(b))
                } else {
                    self.desk = Some(Filed(b));
                    Page::Road
                }
            }
            Report(_) if self.chapter => Page::End,
            _ => return None,
        })
    }
}
