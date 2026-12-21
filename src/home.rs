//! Santa sets the first sound at the gate. The last Christmas is a small
//! performance score, not a copy of the tour or a block of translated prose.
use crate::{
    crossing::{Echo, Tone},
    line,
    progress::Ending,
    radio::{Call, Memory},
    City, Ctx, Ride, Run,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Opening {
    Gate(Option<Memory>),
    Radio(Option<Memory>),
    Parcel(Echo),
    Harbour(crate::adventure::Model),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Christmas {
    pub ending: Ending,
    pub opening: Opening,
    pub cart: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub southern: Option<bool>,
}

impl Ending {
    fn caller(self) -> Call {
        match self {
            Self::Keeper => Call::Beacon,
            Self::Choir => Call::Tracker,
            Self::Maker => Call::Garden,
        }
    }
    pub(crate) fn last_page(self, cart: bool) -> &'static str {
        if self == Self::Maker && cart {
            "Otto offers Maia another carving lesson. How do you make a wheel that stays on, she asks. Grandpa takes notes."
        } else {
            self.story()
        }
    }
}
impl Run {
    fn southern_call(&self) -> Option<Memory> {
        self.calls.iter().copied().find(|m| m.call == Call::SouthernGarden)
    }

    pub(crate) fn outcome(&self) -> Ending {
        if self.southern_call().is_some_and(|m| m.second)
            || (self.calls.iter().any(|m| m.call == Call::Garden) && self.visited.contains(&City::Vienna))
        {
            Ending::Maker
        } else if self
            .calls
            .iter()
            .any(|m| m.call == Call::Atlantic && m.second)
        {
            Ending::Keeper
        } else {
            Ending::Choir
        }
    }
    pub(crate) fn invitation(&self) -> Vec<&'static str> {
        let mut choices = vec![
            "Ring the gate bell together",
            match (self.southern_call().map(|m| m.second), self.outcome()) {
                (Some(true), _) => "Invite Maia to open the repair bench on air",
                (Some(false), _) => "Let the neighbours open the broadcast",
                (None, Ending::Keeper) => "Give Nell the first note",
                (None, Ending::Maker) => "Put Otto on the garden radio",
                (None, Ending::Choir) => "Invite Kai to conduct",
            },
        ];
        if let Some(echo) = self.echoes.last() {
            choices.push(match echo {
                Echo::Song(_) => "Send Kai's tape back out to sea",
                Echo::Sound(_) => "Play the last sound you brought home",
            })
        }
        if self.harbour().is_some() {
            choices.push("Let Wicket's harbour start the song")
        }
        choices
    }
    pub(crate) fn homecoming(&self, index: usize) -> Christmas {
        let ending = self.outcome();
        let opening = match (index, self.echoes.last()) {
            (2, Some(e)) => Opening::Parcel(*e),
            (2, None) | (3, Some(_)) if self.harbour().is_some() => {
                Opening::Harbour(self.harbour().unwrap())
            }
            (1, _) => Opening::Radio(
                self.calls
                    .iter()
                    .copied()
                    .find(|m| m.call == self.southern_call().map_or(ending.caller(), |m| m.call)),
            ),
            _ => Opening::Gate(
                self.calls
                    .iter()
                    .copied()
                    .find(|m| matches!(m.call, Call::Kite | Call::Whales)),
            ),
        };
        Christmas {
            ending,
            opening,
            cart: self.round.stamp(City::Auckland).is_some(),
            southern: self.southern_call().map(|m| m.second),
        }
    }
    pub(crate) fn at_gate(&self, ctx: &Ctx<Ride>) -> String {
        let mut lines =
            vec![ctx
                .tr("Maia meets you at the blue gate. Grandpa's set an extra place. It's yours.")];
        if let Some(card) = self.reply(City::Auckland) {
            lines.push(ctx.tr(card.reply()))
        }
        if !self.home_post().is_empty() {
            lines.push(ctx.tr(self.home_post()))
        }
        if let Some(memory) = self.southern_call() {
            lines.push(ctx.tr(if memory.second {
                "Maia. The repair bench is up, Santa. Someone's brought a toy bus with three wheels. I've got the screws in a saucer."
            } else {
                "Maia. The neighbours brought their bells like we asked. Grandpa's got his saucepan and he's promised exactly one note."
            }));
        }
        let sounds = self.finale(ctx);
        if !sounds.is_empty() {
            lines.push(sounds)
        }
        lines.push(ctx.tr("Santa, how shall we start the last song?"));
        lines.join(" ")
    }
}

impl Christmas {
    pub(crate) fn valid(self) -> bool {
        if let Some(repair) = self.southern {
            let expected = if repair { Ending::Maker } else { Ending::Choir };
            if self.ending != expected {
                return false;
            }
        }
        match self.opening {
            Opening::Parcel(e) => Echo::valid_set(&[e], true),
            Opening::Gate(Some(m)) => matches!(m.call, Call::Kite | Call::Whales),
            Opening::Radio(Some(m)) => match self.southern {
                Some(repair) => m.call == Call::SouthernGarden && m.second == repair,
                None => m.call == self.ending.caller(),
            },
            _ => true,
        }
    }
    pub(crate) fn caption(self, ctx: &Ctx<Ride>) -> String {
        let source = match self.opening {
            Opening::Gate(_) => ctx.tr("The gate bell and footsteps"),
            Opening::Radio(_) => ctx.tr("The garden radio"),
            Opening::Parcel(e) => e.name(ctx),
            Opening::Harbour(model) => ctx.tr(crate::adventure::Card::Harbour(model).name()),
        };
        let music = match self.ending {
            Ending::Maker => "A little clockwork waltz",
            Ending::Keeper => "Flute and fiddle across the waves",
            Ending::Choir => "Humming voices and glass bells",
        };
        line(
            ctx,
            "{sound}. {title}.",
            &[("sound", source), ("title", ctx.tr(music))],
        )
    }
    pub(crate) fn hint(self, ctx: &Ctx<Ride>) -> String {
        match self.opening {
            Opening::Gate(_) => ctx.tr(crate::voices::SANTA),
            Opening::Radio(Some(m)) => line(
                ctx,
                "{who}. {name}.",
                &[
                    ("who", ctx.tr(m.call.script().who)),
                    ("name", ctx.tr(m.name())),
                ],
            ),
            Opening::Radio(None) => ctx.tr("The lighthouse is listening."),
            Opening::Parcel(e) => e.name(ctx),
            Opening::Harbour(model) => ctx.tr(crate::adventure::Card::Harbour(model).name()),
        }
    }
    fn answer(self) -> &'static str {
        use Opening::*;
        use Tone::*;
        match self.opening{
            Gate(Some(Memory{call:Call::Kite,second:true}))=>
                "You ring. Kai's little paper star dances on the clapper. Grandpa hangs it on the tree at exactly your height.",
            Gate(Some(Memory{call:Call::Kite,..}))=>
                "You ring. Grandpa comes down the path with Kai's invitation. We thought we'd have that lunch here, he says.",
            Gate(Some(Memory{call:Call::Whales,second:true}))=>
                "You ring. Two low notes answer over Kai's radio. Grandpa unrolls a second length of wool for the visitors from the Pacific.",
            Gate(Some(Memory{call:Call::Whales,..}))=>
                "You ring. Grandpa tries to hold Kai's whale note all the way down the path. He makes it to the first bean pole.",
            Gate(_)=>"You ring. From the beans, another bell rings back. Now you'll know I heard you, says Grandpa.",
            Radio(Some(Memory { call: Call::SouthernGarden, second: true })) =>
                "Maia puts the microphone down by the vice. One click for the good wheel, another for the one that wobbles. The child who brought the bus leans in to explain the difference.",
            Radio(Some(Memory { call: Call::SouthernGarden, second: false })) =>
                "Maia raises one finger. The neighbours ring in turn. Grandpa's saucepan goes last. He waits for the echo before taking his bow.",
            Radio(None) if self.ending==Ending::Keeper=>"Nell plays your tune again. Three notes come across the Atlantic. A sailor is still whistling.",
            Radio(memory)=>{
                let second=memory.is_some_and(|m|m.second);
                match (self.ending,second){
                    (Ending::Maker,false)=>"Otto reads a child's name from the map on the lid. A pencil scratches. Maia has added one more name. Yours.",
                    (Ending::Maker,true)=>"Otto winds up the little horse. Nell sings the last line on the receipt. Paid in full, he says.",
                    (Ending::Keeper,false)=>"Nell flashes the lamp twice. Maia makes two long shadows of your hands on the shed. The beam finds the garden.",
                    (Ending::Keeper,true)=>"You hold the bell to the radio. Nell answers with the foghorn. The whole garden feels the deck move.",
                    (Ending::Choir,false)=>"You give Kai his secret call sign. An old voice joins the bell. Otto has been listening since Sydney.",
                    (Ending::Choir,true)=>"Kai gives Pip a second chance at the motor note. This time the whole garden hums it a little flat, just for him.",
                }
            }
            Opening::Harbour(crate::adventure::Model::Skiff)=>"Two taps from the skiff. Grandpa turns the garden lamp to face the gate. A strip of light reaches right to your boots.",
            Opening::Harbour(crate::adventure::Model::Crane)=>"The tiny winch squeals. Grandpa hauls up the cake on a length of washing line. Maia unloads it slice by slice.",
            Opening::Harbour(crate::adventure::Model::Door)=>"The Brinehouse door swings open. The garden joins the debate. Grandpa votes for second helpings and the motion carries.",
            Parcel(e)=>match e{
                Echo::Song(_)=>"You send the tape back over the water. At the end there's one empty beat. Grandpa fills it with the gate bell.",
                Echo::Sound(Knock)=>"You knock twice. The twins on Lord Howe answer with spoons. Grandpa sets out two more slices of cake.",
                Echo::Sound(Whistle)=>"You play the whistle. Nell's father whistles back. Grandpa opens the gate as if a boat could come right up the path.",
                Echo::Sound(Horse)=>"You play the hoofbeats. Dilorom sends her paper horse through the light on the shed. Grandpa holds out an apple.",
                Echo::Sound(Bird)=>"You let the paper lark sing. Dilorom's brother whistles back. In the garden a blackbird takes the next verse.",
                Echo::Sound(Hearth)=>"You tap the spoon. Rói's grandmother answers from her kitchen. Grandpa asks her for the recipe.",
                Echo::Sound(Tone::Harbour)=>"You play the boatbuilder's hammer. Rói's grandmother names a little boat after Maia. Grandpa paints the letters on the gate.",
                Echo::Sound(Rails)=>"You set Fran's railway rhythm going. All along the garden wall, neighbours play their lunch tins.",
                Echo::Sound(Fiddle)=>"You start Fran's fiddle. The night shift joins in. Maia clears a patch of path for Grandpa to dance.",
                Echo::Sound(MessBell | Parka)=>"Maia leaves the radio by the gate. Mina calls from the field post and asks if there is any cake left in Auckland.",
                Echo::Sound(Bell|Water)=>"Grandpa answers from the garden."
            },
        }
    }
    pub(crate) fn story(self, ctx: &Ctx<Ride>) -> String {
        let close = match self.southern {
            Some(true) => "By teatime the toy bus runs on four wheels. Its driver brings a neighbour with a broken whistle. Maia moves up the bench and Grandpa fetches another chair.",
            Some(false) => "The neighbours leave their bells by the gate. Kai keeps the channel open as one city after another rings back. Grandpa takes the radio out to the beans.",
            None => self.ending.last_page(self.cart),
        };
        [
            ctx.tr(self.answer()),
            ctx.tr(close),
        ]
        .join(" ")
    }
}
