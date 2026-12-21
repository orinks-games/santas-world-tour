//! The same unfinished puzzle can be picked up from the tour or the desk.
//! Only an on-route visit can change the reply carried into this Christmas.
use super::{Adventure, Card, Model, SideStory};
use crate::{line, Book, City, Control, Ctx, Page, Ride, Run};
use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Errands {
    pub(crate) open: Option<City>,
    pending: Vec<Adventure>,
    pub cards: Vec<Card>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) open_side: Option<SideStory>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) side_cards: Vec<Card>,
}

impl Errands {
    pub fn is_empty(&self) -> bool {
        self.open.is_none()
            && self.open_side.is_none()
            && self.cards.is_empty()
            && self.side_cards.is_empty()
            && self.pending.is_empty()
    }
    pub fn pending(&self, c: City) -> Option<&Adventure> {
        self.pending
            .iter()
            .find(|p| p.city() == c && p.side().is_none())
    }
    pub fn first_pending(&self) -> Option<City> {
        self.pending
            .iter()
            .find(|p| p.side().is_none())
            .map(Adventure::city)
    }
    pub fn played(&self, c: City) -> bool {
        self.cards.iter().any(|p| p.city() == c)
    }
    pub(super) fn pending_side(&self, side: SideStory) -> Option<&Adventure> {
        self.pending.iter().find(|p| p.side() == Some(side))
    }
    pub(super) fn remove(&mut self, job: &Adventure) {
        self.pending
            .retain(|p| p.city() != job.city() || p.side() != job.side());
        self.close(job);
    }
    pub(super) fn close(&mut self, job: &Adventure) {
        if let Some(side) = job.side() {
            if self.open_side == Some(side) {
                self.open_side = None;
            }
        } else if self.open == Some(job.city()) {
            self.open = None;
        }
    }
    pub(crate) fn valid(&self, r: &Run, home: Option<crate::home::Christmas>) -> bool {
        let current = &r.replies;
        let home_ok = match home.map(|c| c.opening) {
            Some(crate::home::Opening::Harbour(model)) => {
                self.cards.contains(&Card::Harbour(model))
            }
            _ => true,
        };
        home_ok
            && self.pending.len() <= 17 + SideStory::ALL.len()
            && self.side_cards.len() <= SideStory::ALL.len() * 2
            && self
                .side_cards
                .iter()
                .enumerate()
                .all(|(i, c)| c.side().is_some() && !self.side_cards[..i].contains(c))
            && (self.open.is_none() || self.open_side.is_none())
            && self
                .open_side
                .is_none_or(|side| side.offered(r) && self.pending_side(side).is_some())
            && self.cards.len() <= 35
            && current.len() <= 17
            && self
                .cards
                .iter()
                .enumerate()
                .all(|(i, c)| c.side().is_none() && !self.cards[..i].contains(c))
            && current.iter().enumerate().all(|(i, c)| {
                let city = c.city();
                self.cards.contains(c)
                    && (r.visited.contains(&city)
                        || matches!(r.page, Page::Approach | Page::Landing) && r.target == city)
                    && !current[..i].iter().any(|s| s.city() == city)
            })
            && self.pending.iter().enumerate().all(|(i, p)| {
                p.valid()
                    && p.scene().result().is_none_or(|card| {
                        if p.side().is_some() {
                            self.side_cards.contains(&card)
                        } else {
                            self.cards.contains(&card)
                        }
                    })
                    && !self.pending[..i]
                        .iter()
                        .any(|q| q.city() == p.city() && q.side() == p.side())
            })
            && self.open.is_none_or(|c| {
                r.offer() == Some(c)
                    && self.pending(c).is_some_and(|p| {
                        p.scene()
                            .result()
                            .is_none_or(|card| current.contains(&card))
                    })
            })
    }
}

impl Book {
    pub(super) fn park(&mut self, job: &Adventure, on_route: bool) {
        let c = job.city();
        self.errands.remove(job);
        if let Some(side) = job.side() {
            self.errands.open_side = Some(side);
            self.errands.pending.insert(0, job.clone());
            if let Some(card) = job.scene().result() {
                if !self.errands.side_cards.contains(&card) {
                    self.errands.side_cards.push(card);
                }
            }
            return;
        }
        if on_route {
            self.errands.open = Some(c)
        }
        self.errands.pending.insert(0, job.clone());
        if let Some(card) = job.scene().result() {
            if !self.errands.cards.contains(&card) {
                self.errands.cards.push(card)
            }
            if on_route {
                self.run.replies.retain(|a| a.city() != c);
                self.run.replies.push(card);
            }
        }
    }
}

impl Run {
    pub fn offer(&self) -> Option<City> {
        match self.page {
            Page::Runway if self.at == City::Auckland => Some(self.at),
            Page::Approach => Some(self.target),
            _ => None,
        }
    }
    pub fn reply(&self, c: City) -> Option<Card> {
        self.replies.iter().copied().find(|r| r.city() == c)
    }
    pub(crate) fn harbour(&self) -> Option<Model> {
        match self.reply(City::London) {
            Some(Card::Harbour(model)) => Some(model),
            _ => None,
        }
    }
    pub(crate) fn invite(&self, ctx: &Ctx<Ride>) -> Option<String> {
        let city = self.offer()?;
        let template = if ctx.game.book.errands.pending(city).is_some() {
            "{enter} resumes {title}."
        } else if self.reply(city).is_some() {
            "{enter} revisits {title}."
        } else if city == City::London {
            "{enter} for a visit to Greywater Quay and Wicket's."
        } else {
            "{enter} for a side trip. {title}."
        };
        Some(line(
            ctx,
            template,
            &[
                ("enter", ctx.control_name(Control::Choose)),
                ("title", ctx.tr(city.adventure())),
            ],
        ))
    }
}
