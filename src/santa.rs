//! These pauses use the same controls and save as the rest of the tour.
//! A promise is made relative to the arrival and has no deadline.
use crate::{voices::Part, City, Ctx, Page, Ride, Run};

const PORCH: &str = "Santa. My ex-wife used to wait at the kitchen table. I'd kept my promise to a stranger halfway round the world. Surely she'd understand one more stop. She used to leave the porch light on for me. Pip. When did she stop? Santa. About three years before she left. I only noticed the last one.";
const PROMISE: &str = "Maia. Meet me at the gate? I'll have my hands full of mugs. Or leave the lantern by the step for Grandpa. Santa. Yes. Before I go inside.";
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Story {
    pub indulged: Option<bool>,
    pub promise: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokyo: Option<bool>,
}

impl Story {
    pub fn valid(&self, run: &Run) -> bool {
        if run.chapter
            && (self.indulged.is_some()
                || self.promise.is_some()
                || self.tokyo.is_some()
                || matches!(
                    run.page,
                    Page::SantaMoment | Page::SantaReply | Page::Porch | Page::Promise
                ))
        {
            return false;
        }
        if (run.page == Page::SantaReply) != self.indulged.is_some() {
            return false;
        }
        if self.tokyo.is_some() && !run.visited.contains(&City::Tokyo) {
            return false;
        }
        match run.page {
            Page::SantaMoment | Page::SantaReply => run.has_santa_moment(),
            Page::Porch | Page::Promise => {
                run.at == City::Honolulu && run.target == City::Auckland && self.promise.is_none()
            }
            _ => self.promise.is_none() || run.visited.contains(&City::Honolulu),
        }
    }

    pub fn callback(&self) -> Option<&'static str> {
        self.promise.map(|lantern| if lantern {
            "Maia. You left the lantern right where you said. Grandpa could see the path as soon as he stepped outside. Here he comes."
        } else {
            "Maia. You held the gate for me. Grandpa says he saw your arm out for ages. I told him you were waiting for me."
        })
    }
}

struct Moment {
    title: &'static str,
    scene: &'static str,
    choices: [&'static str; 2],
    replies: [&'static str; 2],
}

fn moment(city: City) -> Option<Moment> {
    Some(match city {
        City::Tokyo => Moment {
            title: "The claw machine",
            scene: "A claw machine hums outside the bakery. Inside is a toy of the man himself. Santa. One more coin ought to do it. Pip. Sir, you've spent more than the toy costs. You own the factory.",
            choices: ["Try one last grab", "Give Aki the last coin"],
            replies: ["The claw closes on Santa's boot and lifts him upside down. Aki asks whether that's how he gets down the chimney. Santa. Only in emergencies.", "Aki shakes the coin in his palm. He buys a turn for his brother. The toy Santa stays wedged upside down by his boot."],
        },
        City::Manila => Moment {
            title: "The guest at his own encore",
            scene: "Nena has just finished her song. The lane asks for an encore. Santa. I'd like to introduce a very special guest. Me. Grandma, on the radio. Nicholas. Give that woman back her microphone.",
            choices: ["Sing a duet with Nena", "Hand the microphone back"],
            replies: ["Nena lets Santa have the last word. He takes it up an octave. The karaoke machine rates her ninety-eight and him twenty-six. Santa. Out of thirty, surely.", "Santa gives Nena the microphone and carries her lyric stand closer. She sings a line for the bakers who were still at work."],
        },
        City::Istanbul => Moment {
            title: "Best of eleven",
            scene: "Five clicks of dice on the ferry attendant's board. Santa. All right, Deniz. Best of eleven. Pip. I've amended our arrival time to Thursday.",
            choices: ["Roll for game six", "Pack the board for Deniz"],
            replies: ["Santa rolls. Deniz takes the game with one move. Santa. I was demonstrating what not to do. Deniz. Very thorough of you.", "Santa puts the black pieces in their pouch. Deniz puts a tally card on top. Santa pretends not to read it."],
        },
        City::Vienna => Moment {
            title: "The coffeehouse papers",
            scene: "Santa turns one coffeehouse paper after another. Santa. You'll tell me if there's a mention? Grandma. I already cut out the one bad review.",
            choices: ["Look through the rest of the papers", "Ask Otto to show you his apprentice's notice"],
            replies: ["Santa finds a column with his name. It's the list of people who left an umbrella last Christmas. The waiter brings him two.", "The apprentice's first line is set in the smallest type on the page. Santa borrows a pair of glasses and reads it out to the next table."],
        },
        City::Montreal => Moment {
            title: "The volunteer referee",
            scene: "Luc asks who has a whistle for the neighbourhood hockey game. Santa blows his before anyone else can volunteer. Pip. Shall I hold your hat, or will you be needing it to argue with the referee?",
            choices: ["Referee one shift", "Hand Luc the whistle"],
            replies: ["Santa argues with his own call and lands in the penalty box. Luc slides a thermos in through the gap. It's the only penalty in the game with cocoa.", "Luc calls the first faceoff. Santa holds the bench door for the line change, and gets cocoa without serving a penalty."],
        },
        _ => return None,
    })
}

impl Run {
    pub(crate) fn has_santa_moment(&self) -> bool {
        moment(self.at).is_some()
    }

    pub(crate) fn santa_title(&self) -> &'static str {
        moment(self.at).expect("city moment").title
    }

    pub(crate) fn santa_options(&self) -> [&'static str; 2] {
        if self.page == Page::Promise {
            [
                "Hold the gate for Maia when she gets there",
                "Set the lantern out for Grandpa before you come in",
            ]
        } else {
            moment(self.at).expect("city moment").choices
        }
    }

    pub(crate) fn santa_part(&self) -> Option<Part> {
        let (key, text) = match self.page {
            Page::SantaMoment => ("invitation", moment(self.at)?.scene),
            Page::SantaReply => {
                let indulged = self.santa.indulged?;
                (
                    if indulged { "try" } else { "pass" },
                    moment(self.at)?.replies[usize::from(!indulged)],
                )
            }
            Page::Porch => ("porch", PORCH),
            Page::Promise => ("promise", PROMISE),
            _ => return None,
        };
        Some(Part {
            file: format!("santa-{:?}-{key}.wav", self.at).to_lowercase(),
            speaker: "Santa's party",
            text,
        })
    }

    pub(crate) fn santa_message(&self, ctx: &Ctx<Ride>) -> String {
        self.santa_part()
            .map_or_else(String::new, |part| ctx.tr(part.text))
    }
}

pub(crate) fn parts() -> Vec<Part> {
    let mut result = Vec::new();
    for city in [
        City::Tokyo,
        City::Manila,
        City::Istanbul,
        City::Vienna,
        City::Montreal,
    ] {
        let mut run = Run {
            at: city,
            page: Page::SantaMoment,
            ..Run::default()
        };
        result.extend(run.santa_part());
        run.page = Page::SantaReply;
        for choice in [true, false] {
            run.santa.indulged = Some(choice);
            result.extend(run.santa_part());
        }
    }
    for page in [Page::Porch, Page::Promise] {
        result.extend(
            Run {
                at: City::Honolulu,
                page,
                ..Run::default()
            }
            .santa_part(),
        );
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Book;

    #[test]
    fn every_santa_choice_has_a_distinct_reply_and_every_promise_is_remembered() {
        let mut replies = std::collections::HashSet::new();
        for city in [
            City::Tokyo,
            City::Manila,
            City::Istanbul,
            City::Vienna,
            City::Montreal,
        ] {
            for choice in [0, 1] {
                let mut book = Book::default();
                book.run.at = city;
                book.run.change(Page::Postcard);
                book.advance();
                assert_eq!(book.run.page, Page::SantaMoment);
                assert_eq!(book.run.options().len(), 2);
                book.run.cursor = choice;
                book.advance();
                assert_eq!(book.run.page, Page::SantaReply);
                assert!(replies.insert(book.run.santa_part().unwrap().text));
                book.advance();
                assert_eq!(book.run.page, Page::Road);
            }
        }
        assert_eq!(replies.len(), 10);
        assert_eq!(parts().len(), 17);
        let mut callbacks = std::collections::HashSet::new();
        for choice in [0, 1] {
            let mut book = Book::default();
            book.run.change(Page::Promise);
            book.run.cursor = choice;
            book.advance();
            assert_eq!(book.run.page, Page::Flight);
            assert!(callbacks.insert(book.run.santa.callback().unwrap()));
        }
        assert_eq!(callbacks.len(), 2);
    }
}
