//! A sound is useful twice. It comes back in the story and becomes material
//! for Kai's recorder. Persist the actual notes, never translated strings.
use super::Site;
use crate::{line, City, Ctx, Ride, Run};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tone {
    Knock,
    Whistle,
    Horse,
    Bird,
    Hearth,
    Harbour,
    Fiddle,
    Rails,
    Bell,
    Water,
    MessBell,
    Parka,
}

use Tone::*;

impl Tone {
    pub fn name(self) -> &'static str {
        match self {
            Knock => "Two deck knocks",
            Whistle => "One launch whistle",
            Horse => "Paper hoofbeats",
            Bird => "The paper lark",
            Hearth => "A spoon on a bowl",
            Harbour => "A boatbuilder's hammer",
            Fiddle => "The fiddler's opening",
            Rails => "The station rhythm",
            Bell => "Maia's gate bell",
            Water => "Pacific surf",
            MessBell => "The Antarctic mess bell",
            Parka => "The Antarctic parka zip",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Echo {
    Sound(Tone),
    Song([Tone; 3]),
}

impl Echo {
    pub fn site(self) -> Site {
        match self {
            Self::Sound(Knock | Whistle) => Site::Lagoon,
            Self::Sound(Horse | Bird) => Site::Theatre,
            Self::Sound(Hearth | Harbour) => Site::Windows,
            Self::Sound(Fiddle | Rails) => Site::Station,
            Self::Sound(MessBell | Parka) => Site::Polar,
            Self::Song(_) | Self::Sound(Bell | Water) => Site::Studio,
        }
    }
    pub fn valid_set(items: &[Self], trip: bool) -> bool {
        items.len() <= (if trip { 6 } else { 11 })
            && items.iter().enumerate().all(|(i, e)| {
                !matches!(e, Self::Sound(Bell | Water))
                    && !items[..i].iter().any(|p| {
                        p == e || ((trip || matches!(e, Self::Song(_))) && p.site() == e.site())
                    })
            })
    }
    pub fn name(self, ctx: &Ctx<Ride>) -> String {
        match self {
            Self::Sound(t) => ctx.tr(t.name()),
            Self::Song(notes) => line(
                ctx,
                "Kai's tape. {notes}",
                &[("notes", note_list(ctx, &notes))],
            ),
        }
    }
    pub fn story(self) -> &'static str {
        match self {
            Self::Sound(MessBell) => "Mina rings the bell into the microphone. A mitten appears around the door with a slice of Christmas cake.",
            Self::Sound(Parka) => "Mina inches the zip down to the microphone. The receiver crackles. Tom says he knows exactly whose coat that is.",
            Self::Sound(Knock) => "Two knocks come back from under the jetty. Nell's father ducks out from the cabin with a Christmas cake on each arm. He remembered the twins.",
            Self::Sound(Whistle) => "A long whistle. Every child on the jetty whistles back. Nell's father lifts his cap. For a moment the whole lagoon is his front step.",
            Self::Sound(Horse) => "The horse trots across the sheet. A small hand appears from the audience to feed it a paper apple. Dilorom asks to keep the apple for tomorrow's show.",
            Self::Sound(Bird) => "A lark takes off across the tiles. Dilorom's brother whistles from behind the screen. From the back row a real bird answers him.",
            Self::Sound(Hearth) => "Rói props the little kitchen scene in the window. A spoon taps the bowl. His grandmother comes upstairs carrying a second spoon.",
            Self::Sound(Harbour) => "Rói puts the harbour in the window. His grandmother counts the hammer strokes. That was my father's boat, she says. I painted the name.",
            Self::Sound(Fiddle) => "Fran lets the fiddle begin. The railwaymen tap their lunch tins on the offbeat. Her father plays an extra verse for the night shift.",
            Self::Sound(Rails) => "The wheels set the pace. A fiddle picks it up on the other side of the hill. Fran's father takes a bow to an empty platform full of radios.",
            Self::Song(_) => "Kai labels your tape for Grandpa. He puts a pencil through the spool and winds it back by hand. Leave room for the gate at the end, he says.",
            Self::Sound(Bell | Water) => unreachable!("raw samples belong to a tape"),
        }
    }
    pub fn payoff(self) -> &'static str {
        match self {
            Self::Sound(MessBell) => "Kai plays the Antarctic bell. Mina's crew answer from the field post, with every spoon in the mess.",
            Self::Sound(Parka) => "Kai plays the parka zip. Tom calls from the field to say he's finally put his coat on the right way round.",
            Self::Sound(Knock) => "Jack's mum knocks twice on the ferry rail. The twins on Lord Howe knock back over the radio.",
            Self::Sound(Whistle) => "Jack whistles across the jetty. Nell answers from Lord Howe, a little out of breath.",
            Self::Sound(Horse) => "Eleni unfolds the wrapper from a biscuit. Inside it is Dilorom's paper apple, signed by the entire front row.",
            Self::Sound(Bird) => "A lark sings from Eleni's pocket. Dilorom's brother has sent his part of the play down the phone.",
            Self::Sound(Hearth) => "Sól finds a recipe in the back of Gran's book. The instructions begin with two taps on the bowl, just like Rói's.",
            Self::Sound(Harbour) => "A little boat is drawn in the margin of Gran's book. Sól reads the name to Rói, who runs to fetch his grandmother.",
            Self::Sound(Fiddle) => "Nell has tuned in to Fran's fiddler. The smallest carol ship is keeping time on a tin kettle.",
            Self::Sound(Rails) => "Fran's railway rhythm has reached Vancouver. Nell's choir sets off in a neat line, each singer holding the coat ahead.",
            Self::Song(_) => "Grandpa puts Kai's tape in the radio. He leaves the gate open for anyone who wants to hear it twice.",
            Self::Sound(Bell | Water) => unreachable!("raw samples belong to a tape"),
        }
    }
}

pub(super) fn note_list(ctx: &Ctx<Ride>, notes: &[Tone]) -> String {
    notes
        .iter()
        .map(|t| ctx.tr(t.name()))
        .collect::<Vec<_>>()
        .join(", ")
}

impl Run {
    /// Every stop on this trip contributes an instrument, in travel order.
    /// Keep two sources available even if the player went straight to Hilo.
    pub fn samples(&self) -> Vec<Tone> {
        let mut sounds: Vec<_> = self
            .echoes
            .iter()
            .filter_map(|e| match e {
                Echo::Sound(t) => Some(*t),
                Echo::Song(_) => None,
            })
            .collect();
        match sounds.len() {
            0 => sounds.extend([Bell, Water]),
            1 => sounds.push(Bell),
            _ => {}
        }
        sounds
    }

    pub fn payoff(&self) -> Option<Echo> {
        let site = match self.at {
            City::Sydney => Site::Lagoon,
            City::Istanbul => Site::Theatre,
            City::Reykjavik => Site::Windows,
            City::Vancouver => Site::Station,
            City::Auckland => Site::Studio,
            City::Honolulu => Site::Polar,
            _ => return None,
        };
        self.echoes.iter().find(|e| e.site() == site).copied()
    }

    pub fn finale(&self, ctx: &Ctx<Ride>) -> String {
        if self.echoes.is_empty() {
            return String::new();
        }
        if let Some(tape) = self.payoff() {
            line(
                ctx,
                "{payoff} {song}.",
                &[("payoff", ctx.tr(tape.payoff())), ("song", tape.name(ctx))],
            )
        } else {
            let names = self
                .echoes
                .iter()
                .map(|e| e.name(ctx))
                .collect::<Vec<_>>()
                .join(", ");
            line(ctx,"Maia holds her radio against the gate. Friends answer in the order you met them. {sounds}.",&[("sounds",names)])
        }
    }
}

impl crate::progress::Album {
    pub fn keep(&mut self, echo: Echo) -> bool {
        if self.echoes.contains(&echo) {
            return false;
        }
        // One rewindable tape, independent of how many combinations were made.
        if matches!(echo, Echo::Song(_)) {
            self.echoes.retain(|e| !matches!(e, Echo::Song(_)));
        }
        self.echoes.push(echo);
        true
    }
}
