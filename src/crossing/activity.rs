use super::{echoes::note_list, Echo, Site, Tone};
use crate::{line, radio::Call, Ctx, Ride, Run};
use serde::{Deserialize, Serialize};

/// All five scenes are untimed. Named actions have the same meaning with
/// sound, pictures, braille or speech. No answer depends on hearing a pitch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Activity {
    Jetty {
        answer: Option<Tone>,
        retry: bool,
    },
    Screen {
        beak: bool,
        wings: bool,
        retry: bool,
    },
    Windows {
        seen: u8,
    },
    Dial {
        lead: Option<Tone>,
        retry: bool,
    },
    Dispatch {
        located: bool,
        retry: bool,
    },
    Tape {
        notes: Vec<Tone>,
    },
}

use Activity::*;
use Tone::*;

impl Activity {
    pub fn new(site: Site) -> Self {
        match site {
            Site::Lagoon => Jetty {
                answer: None,
                retry: false,
            },
            Site::Theatre => Screen {
                beak: false,
                wings: true,
                retry: false,
            },
            Site::Windows => Windows { seen: 0 },
            Site::Station => Dial {
                lead: None,
                retry: false,
            },
            Site::Polar => Dispatch {
                located: false,
                retry: false,
            },
            Site::Studio => Tape { notes: vec![] },
        }
    }
    pub fn valid(&self, site: Site) -> bool {
        match (self, site) {
            (Jetty { answer, .. }, Site::Lagoon) => matches!(answer, None | Some(Knock | Whistle)),
            (Screen { .. }, Site::Theatre) => true,
            (Windows { seen }, Site::Windows) => *seen <= 3,
            (Dial { lead, .. }, Site::Station) => matches!(lead, None | Some(Fiddle | Rails)),
            (Dispatch { .. }, Site::Polar) => true,
            (Tape { notes }, Site::Studio) => notes.len() <= 3,
            _ => false,
        }
    }
    pub fn title(&self) -> &'static str {
        match self {
            Jetty { .. } => "Nell's jetty",
            Screen { .. } => "Dilorom's paper theatre",
            Windows { .. } => "Rói's Christmas window",
            Dial { .. } => "Fran at Signal Hill",
            Dispatch { .. } => "Mina's field dispatch",
            Tape { .. } => "Kai's tape recorder",
        }
    }
    pub fn options(&self, samples: &[Tone]) -> Vec<&'static str> {
        match self {
            Jetty { answer: None, .. } => vec!["Tap the rail", "Flash the lantern"],
            Jetty { .. } => vec!["Answer once", "Answer twice"],
            Screen { beak, wings, .. } => vec![
                if *beak {
                    "Head. Beak. Turn to mane"
                } else {
                    "Head. Mane. Turn to beak"
                },
                if *wings {
                    "Body. Wings. Turn to hooves"
                } else {
                    "Body. Hooves. Turn to wings"
                },
                "Light the screen",
            ],
            Windows { seen: 3 } => vec![
                "Put the kitchen in the window",
                "Put the harbour in the window",
            ],
            Windows { seen } => vec![
                if seen & 1 == 0 {
                    "Visit the kitchen"
                } else {
                    "Kitchen visited. Hear the spoon again"
                },
                if seen & 2 == 0 {
                    "Visit the boathouse"
                } else {
                    "Boathouse visited. Hear the hammer again"
                },
            ],
            Dial { .. } => vec![
                "The platform. Train wheels",
                "The parlour. Fiddle",
                "The ship. A weather report",
            ],
            Dispatch { located: false, .. } => vec![
                "South Pole",
                "Adelaide Island off the Antarctic Peninsula",
                "North Pole",
            ],
            Dispatch { located: true, .. } => vec!["Send the mess bell", "Send the zip of a parka"],
            Tape { notes } if notes.len() == 3 => {
                vec!["Send the tape", "Undo the last sound", "Play the tape"]
            }
            Tape { notes } => {
                let mut choices: Vec<_> = samples.iter().map(|t| t.name()).collect();
                if !notes.is_empty() {
                    choices.push("Undo the last sound");
                }
                choices
            }
        }
    }

    pub fn prompt(&self, ctx: &Ctx<Ride>, r: &Run) -> String {
        let text=match self {
            Jetty{answer:None,..} if r.calls.iter().any(|m|m.call==Call::Beacon && m.second) =>
                "Nell here. Dad heard our foghorn all the way in. He always greets us with a secret signal. Give him a tap or a flash, then match the number of calls he sends back.",
            Jetty{answer:None,..} =>
                "Nell here. Dad's launch is out in the lagoon. We play this game every Christmas. Give him a tap or a flash, then match the number of calls he sends back.",
            Jetty{answer:Some(Knock),retry:true} => "He taps again. Two knocks, Santa. Choose Answer twice.",
            Jetty{answer:Some(_),retry:true} => "He blows one long whistle. Just one. Choose Answer once.",
            Jetty{answer:Some(Knock),..} => "Knock, knock. Two taps from the deck. How many shall I send back?",
            Jetty{answer:Some(_),..} => "One long whistle from the launch. How many shall I send back?",
            Screen{retry:true,..} => "The shadow is half horse and half bird. A mane goes with hooves. A beak goes with wings. Turn one shutter and light the screen again.",
            Screen{beak,wings,..} if beak==wings =>
                if *beak {"Beak and wings. A lark! Light the screen to begin, or turn both shutters for the horse."}
                else {"Mane and hooves. A horse! Light the screen to begin, or turn both shutters for the lark."},
            Screen{..} => "Dilorom here. The audience is waiting! Turn a shutter to match the head and body. A horse has a mane and hooves. A lark has a beak and wings. Then light the screen.",
            Windows{seen:0} => "I'm Rói. Gran can't get down the hill this winter. Help me bring the town to her window. Visit both rooms, then pick a scene to put in the glass.",
            Windows{seen:1} => "A spoon rings against a bowl of rice pudding. Gran always hides the almond. Now visit the boathouse.",
            Windows{seen:2} => "A hammer taps a new plank into a little wooden boat. Gran used to paint the names. Now visit the kitchen.",
            Windows{..} => "A spoon in the kitchen, a hammer by the harbour. Which scene shall we put in Gran's window?",
            Dial{lead:None,retry:true} => "The weather report has no musicians. Start with the fiddle or the train wheels.",
            Dial{lead:None,..} => "Fran on Signal Hill. Dad's playing for the railway crew. Join two stations to make a duet. Start with the train wheels or the fiddle. The first sets the rhythm.",
            Dial{lead:Some(Rails),retry:true} => "We have the train. Choose the parlour for Dad's fiddle.",
            Dial{lead:Some(Rails),..} => "The wheels are keeping time. Find the other half of the duet, Dad's fiddle.",
            Dial{lead:Some(_),retry:true} => "We have Dad's fiddle. Choose the platform for the train wheels.",
            Dial{lead:Some(_),..} => "Dad is playing a reel. Bring in the wheels from the other station.",
            Dispatch{located:false,retry:true} => "Mina. We're on an island west of the Antarctic Peninsula. Try Adelaide Island.",
            Dispatch{located:false,..} => "Pip. Before you ask, Santa, no. We're nowhere near home. Mina. Welcome to our Christmas post by Rothera, on Adelaide Island. Put our location at the start of the dispatch so the other field teams know where this came from.",
            Dispatch{located:true,..} => "Mina. That's our address. Now add a sound from our lunch break. The bell calls us in, and the zip opens a coat somebody has worn since breakfast. Either one will make Tom laugh.",
            Tape{notes} if notes.is_empty() => "Kai here. Each key plays a sound from your trip. Pick three for Grandpa, in any order. You can repeat a sound or undo a note. Then try the tape before you send it.",
            Tape{notes} if notes.len()==3 => return line(ctx,"Your three sounds in order. {notes}. Send to Grandpa, undo the last sound or play the tape.",&[("notes",note_list(ctx,notes))]),
            Tape{notes} => return line(ctx,"On the tape. {notes}. Choose sound {index} of 3 or undo.",&[
                ("notes",note_list(ctx,notes)),("index",(notes.len()+1).to_string())]),
        };
        ctx.tr(text)
    }

    /// A focus preview on the tuning dial, or the actual sound of an action.
    pub fn sound(&self, cursor: usize, samples: &[Tone]) -> Option<Tone> {
        match self {
            Jetty { answer: None, .. } => Some([Knock, Whistle][cursor]),
            Jetty { .. } => Some([Whistle, Knock][cursor]),
            Screen { beak, wings, .. } => match cursor {
                0 => Some(if *beak { Horse } else { Bird }),
                1 => Some(if *wings { Horse } else { Bird }),
                _ => None,
            },
            Windows { .. } => Some([Hearth, Harbour][cursor]),
            Dispatch { located: true, .. } => [MessBell, Parka].get(cursor).copied(),
            Dial { .. } => [Rails, Fiddle].get(cursor).copied(),
            Tape { notes } if notes.len() < 3 => samples.get(cursor).copied(),
            _ => None,
        }
    }
    pub fn audition(&self, i: usize) -> Option<Echo> {
        match self {
            Tape { notes } if notes.len() == 3 && i == 2 => {
                Some(Echo::Song([notes[0], notes[1], notes[2]]))
            }
            _ => None,
        }
    }

    /// The caller resets focus after each step so the first option always
    /// exists, including on undo and when this page is restored from disk.
    pub fn choose(&mut self, i: usize, samples: &[Tone]) -> Option<Echo> {
        let tone = match self {
            Dispatch { located, retry } => {
                if *located {
                    return Some(Echo::Sound([MessBell, Parka][i]));
                }
                *located = i == 1;
                *retry = !*located;
                return None;
            }
            Jetty { answer, retry } => {
                let Some(tone) = *answer else {
                    *answer = Some([Knock, Whistle][i]);
                    return None;
                };
                *retry = (tone == Knock) != (i == 1);
                if *retry {
                    return None;
                }
                tone
            }
            Screen { beak, wings, retry } => {
                *retry = false;
                match i {
                    0 => *beak = !*beak,
                    1 => *wings = !*wings,
                    _ if beak == wings => {
                        return Some(Echo::Sound(if *beak { Bird } else { Horse }))
                    }
                    _ => *retry = true,
                }
                return None;
            }
            Windows { seen } => {
                if *seen < 3 {
                    *seen |= 1 << i;
                    return None;
                }
                [Hearth, Harbour][i]
            }
            Dial { lead, retry } => {
                let Some(&sound) = [Rails, Fiddle].get(i) else {
                    *retry = true;
                    return None;
                };
                if let Some(first) = *lead {
                    if first == sound {
                        *retry = true;
                        return None;
                    }
                    first
                } else {
                    *lead = Some(sound);
                    *retry = false;
                    return None;
                }
            }
            Tape { notes } => {
                if notes.len() == 3 && i == 0 {
                    return Some(Echo::Song([notes[0], notes[1], notes[2]]));
                }
                if notes.len() == 3 && i == 2 {
                    return None;
                }
                if notes.len() == 3 || i == samples.len() {
                    notes.pop();
                } else {
                    notes.push(samples[i]);
                }
                return None;
            }
        };
        Some(Echo::Sound(tone))
    }
}
