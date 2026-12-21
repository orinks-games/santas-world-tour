use crate::{line, City, Ctx, Page, Ride, Run};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct DeliveryStory {
    gate: Option<Pull>,
    pub(crate) handoff: Option<Handoff>,
    broadcast: Option<Broadcast>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Pull {
    Low,
    Loop,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Handoff {
    Ferry,
    Roof,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Broadcast {
    Maia,
    Kai,
}

impl DeliveryStory {
    pub(crate) fn valid(self, run: &Run) -> bool {
        !run.chapter
            && self
                .gate
                .is_none_or(|_| run.delivered.contains(&City::Auckland))
            && self.handoff.is_none_or(|handoff| {
                run.delivered.contains(&match handoff {
                    Handoff::Ferry => City::Istanbul,
                    Handoff::Roof => City::Nairobi,
                })
            })
            && self
                .broadcast
                .is_none_or(|_| run.delivered.contains(&City::Honolulu))
    }

    pub(crate) fn outro(self, city: City) -> Option<&'static str> {
        match city {
            City::Auckland => self.gate.map(|gate| match gate {
                Pull::Low => "Maia. I can reach it without climbing the gate! Next time my little cousin can ring it himself.",
                Pull::Loop => "Maia. Grandpa can get a muddy glove through that. He says he might come out and ring it himself sometimes.",
            }),
            City::Istanbul if self.handoff == Some(Handoff::Ferry) => Some(
                "Eleni. She had her hands under the tray before I let go. Nothing slid. Look, the little sugared one is still on top. That's hers.",
            ),
            City::Nairobi if self.handoff == Some(Handoff::Roof) => Some(
                "Amina. Auntie can put both hands round the pot now. She's pouring from the landing while the kitchen and the roof stay lit.",
            ),
            City::Honolulu => self.broadcast.map(|choice| match (choice, self.handoff) {
                (Broadcast::Maia, Some(Handoff::Ferry)) => "Maia. Eleni, did your sister catch the tray? Kai. Together they carried it all the way up the quay. Maia. Grandpa says carry his biscuits like that, please.",
                (Broadcast::Maia, Some(Handoff::Roof)) => "Maia. Did Auntie get the tea up, then? Kai. She did. Amina had the lantern on and the tray waiting. Maia. Grandpa says there's room for them both at our table.",
                (Broadcast::Maia, None) => "Kai. You're on, Maia. Maia. Grandpa's pulled up a chair for the whole story. Start with what you had for Christmas lunch.",
                (Broadcast::Kai, Some(Handoff::Ferry)) => "Kai. Eleni and her sister got the tray ashore together. Even the sugar stayed put. Maia. Good. Grandpa's been saving a biscuit in case you lost one.",
                (Broadcast::Kai, Some(Handoff::Roof)) => "Kai. In Nairobi, Auntie could see where she was pouring and the roof kept its lantern. Maia. Grandpa just put the kettle back on for her.",
                (Broadcast::Kai, None) => "Kai. First house to last house. Maia, can you hear us all right? Maia. Perfectly. Tell us what you had for Christmas lunch.",
            }),
            _ => None,
        }
    }

    pub(crate) fn low_pull(self) -> Option<bool> {
        self.gate.map(|gate| gate == Pull::Low)
    }

    pub(crate) fn kai_first(self) -> bool {
        self.broadcast == Some(Broadcast::Kai)
    }
}

impl Run {
    pub(crate) fn has_delivery_finish(&self) -> bool {
        self.delivery_story.is_some()
            && !self.returning()
            && matches!(
                self.at,
                City::Auckland | City::Istanbul | City::Nairobi | City::Honolulu
            )
    }

    pub(crate) fn delivery_finish_choices(&self) -> [&'static str; 2] {
        match self.at {
            City::Auckland => [
                "Tie a low pull on the bell cord",
                "Tie a wide loop for Grandpa's gardening gloves",
            ],
            City::Istanbul => [
                "Lift it with the blanket trailing",
                "Give the other end to Eleni's sister",
            ],
            City::Nairobi => [
                "Set the tray beside the mirror",
                "Set the tray by the dry edge of the landing",
            ],
            City::Honolulu => [
                "Open the microphone for Maia",
                "Ask Kai to tell Maia how the delivery went",
            ],
            _ => unreachable!("delivery finish city"),
        }
    }

    pub(crate) fn delivery_finish_text(&self, ctx: &Ctx<Ride>) -> String {
        let story = self.delivery_story.unwrap();
        let (scene, clue) = match self.at {
            City::Auckland => (
                "Maia. The gate will ring it when it opens. Could you leave us a way to ring it with the gate shut, too? Tie the pull low where I can reach, or make a wide loop so Grandpa can get his gardening gloves through.",
                "",
            ),
            City::Istanbul => (
                "Eleni. That's the quay. My sister's waiting at the top of the ramp. The blanket's holding the tray steady, but I'll need both hands once we lift it. Can you pass her the other end?",
                "Eleni. If we leave the blanket underneath once we lift, it'll drag. My sister's ready for her end.",
            ),
            City::Nairobi => (
                "Amina. The kitchen and the roof are both lit! Auntie's coming up with the tea. She needs somewhere dry to set the tray down, and the mirror has to stay clear.",
                "Amina. Put it out of the way of the mirror. The dry edge along the landing is clear.",
            ),
            City::Honolulu => (
                match story.handoff {
                    Some(Handoff::Ferry) => "Kai. The sampler is ready. Maia's on the other end. She's asking how Eleni got the tray to her sister. Who gets the first word?",
                    Some(Handoff::Roof) => "Kai. The sampler is ready. Maia's on the other end. She's asking how Amina lit the roof and got the tea upstairs. Who gets the first word?",
                    None => "Kai. The sampler is ready. Maia's on the other end. Shall we hear from her first or tell her about our Christmas lunch?",
                },
                "",
            ),
            _ => unreachable!("delivery finish city"),
        };
        if self.at == City::Honolulu {
            let gate = match story.gate {
                Some(Pull::Low) => "Maia. My little cousin just rang the bell all by himself.",
                Some(Pull::Loop) => {
                    "Maia. Grandpa rang the bell twice. He hasn't taken his gloves off yet."
                }
                None => "",
            };
            [ctx.tr(scene), ctx.tr(gate)]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        } else if self.hint.is_some() {
            line(
                ctx,
                "{clue} {scene} Try the other option.",
                &[("clue", ctx.tr(clue)), ("scene", ctx.tr(scene))],
            )
        } else {
            ctx.tr(scene)
        }
    }

    pub(crate) fn finish_delivery(&mut self) -> Option<Page> {
        let story = self.delivery_story.as_mut().unwrap();
        match (self.at, self.cursor) {
            (City::Auckland, selected) => {
                story.gate = Some(if selected == 0 { Pull::Low } else { Pull::Loop });
                Some(Page::Reunion)
            }
            (City::Istanbul | City::Nairobi, 0) => {
                self.hint = Some(0);
                None
            }
            (City::Istanbul, _) => {
                story.handoff = Some(Handoff::Ferry);
                Some(Page::Thanks)
            }
            (City::Nairobi, _) => {
                story.handoff = Some(Handoff::Roof);
                Some(Page::Thanks)
            }
            (City::Honolulu, selected) => {
                story.broadcast = Some(if selected == 0 {
                    Broadcast::Maia
                } else {
                    Broadcast::Kai
                });
                Some(Page::Thanks)
            }
            _ => unreachable!("delivery finish city"),
        }
    }
}
