use super::{choose, delivered, go, wait, Card, Scene};
mod extra;
pub use extra::Extra;

use crate::{line, City, Control, Ctx, Page, Ride, Run};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) enum SideStory {
    SomeoneTall,
    Extra(Extra),
}

impl SideStory {
    pub(crate) const ALL: &[Self] = &[
        Self::SomeoneTall,
        Self::Extra(Extra::Bicycle),
        Self::Extra(Extra::Experiment),
        Self::Extra(Extra::ReturnVisit),
        Self::Extra(Extra::ThirdPlace),
        Self::Extra(Extra::Conduct),
        Self::Extra(Extra::Tango),
        Self::Extra(Extra::Passenger),
        Self::Extra(Extra::WhiteWing),
        Self::Extra(Extra::HarbourLights),
        Self::Extra(Extra::Letter),
    ];

    pub(crate) fn city(self) -> City {
        match self {
            Self::SomeoneTall => City::Sydney,
            Self::Extra(extra) => extra.city(),
        }
    }

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::SomeoneTall => "Someone tall",
            Self::Extra(extra) => extra.title(),
        }
    }

    pub(crate) fn in_flight(self) -> bool {
        matches!(
            self,
            Self::Extra(Extra::Passenger | Extra::WhiteWing | Extra::HarbourLights | Extra::Letter)
        )
    }

    pub(crate) fn offered(self, run: &Run) -> bool {
        let air =
            !run.chapter && (run.page == Page::Lift || (run.page == Page::Flight && !run.aurora));
        match self {
            Self::Extra(Extra::WhiteWing) => air && run.at == City::London,
            Self::Extra(Extra::HarbourLights) => air && run.target == City::Honolulu,
            Self::Extra(Extra::Passenger) => {
                air && run.at == City::Sydney && matches!(run.target, City::Tokyo | City::Manila)
            }
            Self::Extra(Extra::Letter) => {
                air && run.at == City::Honolulu && run.target == City::Auckland
            }
            _ => run.page == Page::Approach && run.target == self.city(),
        }
    }

    pub(crate) fn available(ctx: &Ctx<Ride>) -> Option<Self> {
        if ctx.game.touring.is_some() {
            return None;
        }
        Self::ALL
            .iter()
            .copied()
            .find(|side| side.offered(&ctx.game.book.run))
    }

    pub(crate) fn invitation(self, ctx: &Ctx<Ride>) -> String {
        let template = if ctx.game.book.errands.pending_side(self).is_some() {
            "{key} resumes {title}."
        } else {
            "{key} for a side story. {title}."
        };
        line(
            ctx,
            template,
            &[
                ("key", ctx.control_name(Control::Level)),
                ("title", ctx.tr(self.title())),
            ],
        )
    }

    pub(super) fn script(self, path: &[u8]) -> Scene {
        match self {
            Self::SomeoneTall => someone_tall(path),
            Self::Extra(extra) => extra.script(path),
        }
    }
}

impl Card {
    pub(crate) fn side(self) -> Option<SideStory> {
        match self {
            Self::DoorwayStars | Self::BreakfastStars => Some(SideStory::SomeoneTall),
            Self::SideReply(extra, _) => Some(SideStory::Extra(extra)),
            _ => None,
        }
    }
}

fn someone_tall(path: &[u8]) -> Scene {
    match path {
        [] => choose(
            "Ruby's front room",
            "Santa. Oh, dear. Ruby. Finally! You're late. Santa. I'm what? Ruby. I need someone tall. Mum's working the night shift. I made her stars out of biscuit tins, but I can't get them onto the top hooks.",
            "You can help Ruby or head back to the bike whenever you like.",
            vec![go("Hold up the first star")],
        ),
        [_] => choose(
            "One tap by the door",
            "Ruby. I made the stars sound like their hooks. Listen to this one by the door. One tap. Can you find the star that answers it?",
            "The star for the door makes one tap. Move between the stars to hear them.",
            vec![
                wait("Star with two taps", "Ruby. That's the one for the breakfast table. Try its neighbour."),
                go("Star with one tap"),
            ],
        ),
        [_, _] => choose(
            "Two taps over the table",
            "The first star slots home. Ruby. That's it! Now the hook over the breakfast table. It's got two little taps.",
            "The table star makes two taps. Either star can be auditioned again.",
            vec![
                go("Star with two taps"),
                wait("Star with one tap", "Ruby. That one's hanging by the door. Try the other star."),
            ],
        ),
        [_, _, _] => choose(
            "A surprise for Mum",
            "Ruby. We did it! We've got enough batteries to light one string all night. Shall I put them in the stars by the door so Mum sees them straight away, or save them for breakfast, when I can sit with her?",
            "Both stars are up. Choose when Ruby shares the lights with Mum.",
            vec![
                go("Light the star by the door for Mum's arrival"),
                go("Save the light over the table for breakfast together"),
            ],
        ),
        [_, _, _, 0] => delivered(Card::DoorwayStars),
        _ => delivered(Card::BreakfastStars),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adventure::{Adventure, Direction, Task};

    #[test]
    fn every_extra_reaches_both_consequences_and_keeps_legal_checkpoints() {
        for side in SideStory::ALL {
            let SideStory::Extra(extra) = side else {
                continue;
            };
            for second in [false, true] {
                let mut job = Adventure::side_story(*side);
                assert!(job.act() && job.valid());
                assert!(!job.act() && job.feedback().is_some() && job.valid());
                let encoded = serde_json::to_vec(&job).unwrap();
                let mut job: Adventure = serde_json::from_slice(&encoded).unwrap();
                assert!(job.valid());
                let direction = if matches!(job.scene().task, Task::Rig(_)) {
                    Direction::Up
                } else {
                    Direction::Right
                };
                assert!(job.steer(direction) && job.act());
                if second {
                    assert!(job.steer(Direction::Right));
                }
                assert!(job.act() && job.valid());
                assert_eq!(job.scene().result(), Some(Card::SideReply(*extra, second)));
            }
        }
    }
}
