//! The radio stops the travel clock. Each call is tied to a particular leg,
//! and each reply is kept with that trip and in the permanent collection.
use crate::{City, Run};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kit {
    #[default]
    Tailwind,
    Aerial,
}
impl Kit {
    pub const CHOICES: [&'static str; 2] = [
        "Tailwind ribbon. Shorter flights and earlier arrivals",
        "Long wire aerial. Pick up an extra radio call on either long route",
    ];
    pub fn description(self) -> &'static str {
        match self {
            Self::Tailwind => "The tailwind ribbon cuts flight time by a fifth.",
            Self::Aerial => "The long wire aerial can pick up an extra call on either long route.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Call {
    Beacon,
    Tracker,
    Garden,
    Toymaker,
    Atlantic,
    Whales,
    Kite,
    Aurora,
    SouthernGarden,
}
use Call::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Memory {
    pub call: Call,
    pub second: bool,
}

pub struct Script {
    pub who: &'static str,
    pub words: &'static str,
    pub options: [&'static str; 2],
    pub replies: [&'static str; 2],
    pub finds: [&'static str; 2],
}
impl Call {
    pub fn script(self) -> Script {
        let (who,words,options,replies,finds)=match self{
            Beacon=>(
                "Nell, lighthouse keeper",
                "Santa, Nell here. I'm on watch at the lighthouse. There's a bank of mist over the Tasman. Shall I guide you with the lamp or the foghorn?",
                ["Follow the lamp","Follow the horn"],
                ["Nell sweeps the beam under you. Two shadows race along the mist. Pip admits he has been counting the runners.",
                 "A long note rolls through the fog. The spare bell answers. Nell calls back, I know that bell. It used to be on a wooden horse."],
                ["Twin shadows","A bell with a past"]),
            Tracker=>(
                "Kai, tracking station",
                "This is Kai in Honolulu. I'm plotting you on my globe with wool. What's the best way to tell it's you and not a plane?",
                ["Ring Maia's spare bell","Read him the engine note"],
                ["Kai records the bell for his cousins. A much older voice breaks in. Play it again, please. I made that.",
                 "Pip hums the motor note down the radio. Kai says it's a bit flat. Pip requests a second opinion."],
                ["The secret call sign","Pip's first singing lesson"]),
            Garden=>(
                "Maia, back garden",
                "Grandpa's radio can reach you! He says the spare bell came in a box marked Otto. There's a map on the lid. What shall we look for?",
                ["Trace the pencil line","Look under the label"],
                ["Maia follows a pencil line from Vienna to the sea. At each port a child has signed the lid.",
                 "Under the label is a tiny receipt. One carved horse, paid in full with a song. The signature is Nell's."],
                ["Names on the lid","A song for a horse"]),
            SouthernGarden=>(
                "Maia, back garden",
                "Santa, Grandpa strung the long wire right over the beans. We want the neighbours to open the Christmas broadcast. Some have brought bells. Others have toys they could teach us to mend. Which table should I set out at the gate?",
                ["Put out the bells for everyone","Set up Maia's repair bench"],
                ["Maia asks each neighbour for one note. Grandpa brings a saucepan. I said one note, she tells him.",
                 "Maia fetches a screwdriver and puts it beside a toy with a loose wheel. She leaves room on the bench for whatever the neighbours bring."],
                ["The neighbours' first note","A place at the repair bench"]),
            Toymaker=>(
                "Otto, toymaker",
                "Santa, you came to my window when I was seven. Your sack was empty. You stayed till morning and taught me to carve. Do you remember what we made?",
                ["A horse with a crooked ear","A bell for its harness"],
                ["We used your last pencil for the ear. Nell took the horse to sea. Every winter I make another for my window.",
                 "You held the brass while I struck it. When Nell grew up, she sent one bell to every family in her street."],
                ["The pencil ear","Otto's first bell"]),
            Atlantic=>(
                "Nell, North Atlantic relay",
                "I've passed you to the next lighthouse. A lonely ship has asked for a Christmas message. What should I relay?",
                ["Grandpa's gate bell","Otto's winding tune"],
                ["The ship sends its own bell back. Pip adds it to the home signal. For half a minute the Atlantic is a front porch.",
                 "High, low, middle. A sailor whistles along. I still have that horse, says Nell. The ear writes beautifully."],
                ["The ship's answer","A tune at sea"]),
            Whales=>(
                "Kai, Pacific watch",
                "I have you over deep water. The hydrophone has picked up a song under the boat. Do you want the low part or the reply?",
                ["The low part","The reply"],
                ["A whale holds one low note. Kai hums along until he runs out of breath. The whale carries on.",
                 "A second whale answers across the water. Kai draws a second line of wool, this time under the equator."],
                ["A very long breath","A second line of wool"]),
            Kite=>(
                "Kai, Pacific watch",
                "My little cousin's kite is caught in the palm above the radio. Should we reel in the line or give it slack?",
                ["Give it slack","Reel it in together"],
                ["The breeze lifts the kite free. There's a letter on its tail. Dear Santa, come to lunch.",
                 "Three cousins pull together. A string of paper stars falls onto the table. Kai keeps the smallest for you."],
                ["A flying invitation","The smallest star"]),
            Aurora=>(
                "Pip, upper air",
                "The northern lights have made an absolute mess of my compass. We can follow the coast or take a bearing from the stars.",
                ["Trace the coast","Take a star bearing"],
                ["A string of fishing lights outlines the coast of Iceland. Pip has written down every boat's name.",
                 "Polaris holds still above a moving green curtain. Pip marks the spot for the elves' next holiday."],
                ["Pip's fleet","The pole star"]),
        };
        Script {
            who,
            words,
            options,
            replies,
            finds,
        }
    }
}
impl Memory {
    pub fn name(self) -> &'static str {
        self.call.script().finds[self.second as usize]
    }
    pub fn reply(self) -> &'static str {
        self.call.script().replies[self.second as usize]
    }
}
impl Run {
    pub fn next_call(&self) -> Option<Call> {
        use City::*;
        if self.chapter {
            return None;
        }
        let call = match (self.at, self.target) {
            (_, Sydney) => Beacon,
            (Sydney, _) => Tracker,
            (_, Istanbul) if self.kit == Kit::Aerial => Garden,
            (_, Nairobi) if self.kit == Kit::Aerial => SouthernGarden,
            (Istanbul, _) => Toymaker,
            (_, Reykjavik) => Aurora,
            (London | Reykjavik, _) => Atlantic,
            (Vancouver, _) if self.seed.is_multiple_of(2) => Whales,
            (Vancouver, _) => Kite,
            _ => return None,
        };
        (!self.calls.iter().any(|m| m.call == call)).then_some(call)
    }

    pub fn callback(&self) -> Option<&'static str> {
        use City::*;
        let answer = |call: Call| self.calls.iter().find(|m| m.call == call).map(|m| m.second);
        match self.at {
            Vienna if answer(Toymaker) == Some(false) => {
                Some("The smallest horse still has a pencil for an ear.")
            }
            Vienna if answer(Garden).is_some() => {
                Some("Otto recognises the handwriting on Maia's box.")
            }
            Vancouver if answer(Beacon) == Some(false) => {
                Some("Nell holds up two fingers. Twin shadows, she says.")
            }
            Vancouver if answer(Atlantic) == Some(true) => {
                Some("A crooked pencil ear sticks out of Nell's pocket.")
            }
            Honolulu if answer(Tracker) == Some(true) => {
                Some("Kai has tuned his ukulele to Pip's engine note.")
            }
            Honolulu if answer(Tracker) == Some(false) => {
                Some("Kai has put the recording of Maia's bell on every cousin's phone.")
            }
            _ => None,
        }
    }
}
