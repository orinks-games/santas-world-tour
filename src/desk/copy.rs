use super::{lines::*, Byline, Desk, Lead, Update};
use crate::{line, City, Ctx, Ride, Run};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Speaker {
    Grandma,
    Pip,
    Santa,
}

impl Speaker {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Grandma => "Grandma",
            Self::Pip => "Pip",
            Self::Santa => "Santa",
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Cue {
    Line(Speaker, &'static str, &'static str),
    Effect(&'static str, &'static str),
    Ident,
}

const PHONE: Cue = Cue::Effect("private", "Two clicks on the private line.");
const OFF: Cue = Cue::Effect("off", "Microphone off. Private line.");
const BRAKE: Cue = Cue::Effect(
    "brake",
    "The brake light flashes red. A parcel slides forward and rings a bell.",
);
const GATE_BELL: Cue = Cue::Effect("gate", "The little gate swings. A bell rings twice.");
const PAPER: Cue = Cue::Effect("letter", "An envelope opens.");
const NOTES: Cue = Cue::Effect("choir", "A low note, a high note, then home.");
const THEME: Cue = Cue::Effect("theme", "The station bells ring.");

impl Byline {
    fn report(self) -> Vec<Cue> {
        use Lead::*;
        match (self.lead, self.second) {
            (Gate, false) => vec![MAIA, GATE_BELL],
            (Gate, true) => vec![FAMILY, GATE_BELL, FAMILY_TAG],
            (Cart, false) => vec![MAIA_CART, PAPER],
            (Cart, true) => vec![STREETS, PAPER],
            (Deck, false) => vec![AIR_JUNE, NOTES],
            (Deck, true) => vec![AIR_DECK, NOTES],
            (Quay, false) => vec![AIR_QUAY, NOTES],
            (Quay, true) => vec![AIR_FERRY, NOTES],
        }
    }
    fn letter(self) -> Cue {
        use Lead::*;
        match (self.lead, self.second) {
            (Gate, false) => LADDER,
            (Gate, true) => VISITOR,
            (Cart, false) => PENSION,
            (Cart, true) => STAMPS,
            (Deck, false) => TICKET,
            (Deck, true) => JACKET,
            (Quay, false) => CHIPS,
            (Quay, true) => LOG,
        }
    }
    fn thanks(self) -> Cue {
        use Lead::*;
        match (self.lead, self.second) {
            (Gate, false) => NAME,
            (Gate, true) => ANON,
            (Cart, false) => WAGES,
            (Cart, true) => BAG,
            (Deck, false) => FARE,
            (Deck, true) => LIFE,
            (Quay, false) => DINNER,
            (Quay, true) => TURN,
        }
    }
}

impl Desk {
    pub(crate) fn cues(self, run: &Run) -> Vec<Cue> {
        match self {
            Self::Brakes => vec![
                PHONE, QUIP, BRAKES, NEXT, ALASKA, BRAKE, ROOF, BUCKET, DEPARTMENT,
            ],
            Self::Credit(lead) => vec![
                PHONE,
                match lead {
                    Lead::Gate => GATE,
                    Lead::Cart => CART,
                    Lead::Deck => FLY,
                    Lead::Quay => SING,
                },
            ],
            Self::Filed(_) => vec![],
            Self::Report(b) => {
                let mut cues = vec![Cue::Ident, DESK];
                cues.extend(b.report());
                if b.short {
                    cues.extend([OFF, SHORT])
                }
                cues
            }
            Self::Update(b) => {
                let news = match b.update.expect("a completed midway delivery") {
                    Update::Ferry => UPDATE_FERRY,
                    Update::Roof => UPDATE_ROOF,
                    Update::ModelFerry => UPDATE_MODEL,
                    Update::CourtyardCard => UPDATE_CARD,
                };
                vec![THEME, ID, news]
            }
            Self::Envelope(b) => {
                let mut cues = vec![PHONE];
                if run.visited.contains(&City::London) {
                    cues.push(LETTER);
                }
                cues.extend([
                    PAPER,
                    b.letter(),
                    if b.lead == Lead::Gate && !b.second {
                        OFFER
                    } else {
                        SLOT
                    },
                ]);
                cues
            }
            Self::LastWord(b) => {
                let mut cues = vec![THEME, LAST];
                if let Some(indulged) = run.santa.tokyo {
                    cues.push(if indulged { TOKYO_TRY } else { TOKYO_PASS });
                }
                cues.extend([PAPER, b.thanks()]);
                match b.lead {
                    Lead::Gate => cues.push(GATE_BELL),
                    Lead::Deck | Lead::Quay => cues.push(NOTES),
                    Lead::Cart => {}
                }
                cues.extend([JOB, OFF, PRIVATE, SQUARE, CLAIM]);
                cues
            }
        }
    }

    pub(crate) fn text(self, ctx: &Ctx<Ride>) -> String {
        if let Self::Filed(b) = self {
            return ctx.tr(b.lead.options()[usize::from(b.second)]);
        }
        let mut last = None;
        let mut text = vec![];
        for cue in self.cues(&ctx.game.book.run) {
            match cue {
                Cue::Line(who, id, words) if is_show_title(id) => {
                    text.push(ctx.tr(words));
                    last = Some(who);
                }
                Cue::Line(who, _, words) => {
                    let words = ctx.tr(words);
                    text.push(if last == Some(who) {
                        words
                    } else {
                        line(
                            ctx,
                            "{speaker}. {words}",
                            &[("speaker", ctx.tr(who.name())), ("words", words)],
                        )
                    });
                    last = Some(who)
                }
                // The heading already gives the station name and frequency.
                Cue::Ident => {}
                Cue::Effect(_, words) => text.push(ctx.tr(words)),
            }
        }
        text.join(" ")
    }
}
