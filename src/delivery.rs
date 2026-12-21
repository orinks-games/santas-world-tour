//! A delivery has no deadline. Each press either changes a physical state,
//! preserves a correct prefix, or supplies a clue for the current step.
use crate::{line, City, Ctx, Ride};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Work {
    pub step: usize,
    pub lights: u8,
    pub missed: bool,
}

pub struct Question {
    pub prompt: &'static str,
    pub options: &'static [&'static str],
    pub right: usize,
    pub clue: &'static str,
}

pub enum Task {
    Ask(&'static [Question]),
    Sequence {
        prompt: &'static str,
        options: &'static [&'static str],
        order: [usize; 3],
        clues: [&'static str; 3],
    },
    Switches {
        prompt: &'static str,
        options: &'static [&'static str],
        goal: u8,
        clue: &'static str,
    },
}

impl City {
    pub fn task(self) -> Option<Task> {
        use City::*;
        use Task::*;
        Some(match self {
            Auckland=>return None,
            Nairobi | CapeTown | Rio | BuenosAires => crate::southern::delivery(self),
            Wellington=>Ask(&[
                Question {
                    prompt:"How can Tui hold the sheet still?",
                    options:&["One drawing pin","Four soft magnets on a steel frame","A clip on the ukulele"],right:1,
                    clue:"Tui tries it. The bottom edge flaps up over the notes. Secure every corner.",
                },
                Question {
                    prompt:"Where should you put the frame so the whole choir can read it?",
                    options:&["Inside the front window, facing the seats","On the roof","Under the driver's seat"],right:0,
                    clue:"The alto at the back calls out, I need to see it from my seat!",
                },
            ]),
            Sydney=>Sequence{
                prompt:"Build the pavlova on Jack's tray.",
                options:&["Passion fruit","Meringue base","Whipped cream"],order:[1,2,0],
                clues:["Start with the crisp part. It supports the topping.","The fruit needs a soft bed.","Spoon on the last of the fruit."],
            },
            Tokyo=>Ask(&[
                Question {
                    prompt:"Where should the cake lift stop?",
                    options:&["Basement. Pump room","Street. Bakery","First floor. Storeroom","Second floor. Flat"],right:3,
                    clue:"Aki taps on the ceiling. Above the store, right at the top.",
                },
                Question {
                    prompt:"The model train is still turning. How can Aki's brother reach the cake?",
                    options:&["Reverse the engine","Ease the brake at the window","Close the blind"],right:1,
                    clue:"His hands follow the plate. He needs it to stop in front of him.",
                },
            ]),
            Manila=>Switches{
                prompt:"Choose a star to switch it on or off. Choose Show the lantern to test.",
                options:&["Left star","Centre star","Right star","Show the lantern"],goal:0b101,
                clue:"Luz points to the two ends. Keep the middle dark.",
            },
            Istanbul=>Ask(&[
                Question {
                    prompt:"Which crossing takes Eleni and the tray to the Asian shore?",
                    options:&["An open rowing boat","A tram up the European hill","The enclosed ferry to Kadıköy"],right:2,
                    clue:"The tram stays on this side. Spray will soak an open boat.",
                },
                Question {
                    prompt:"The deck slopes as the ferry turns. Where should the blanket go?",
                    options:&["Rolled around the tray as a stopper","At the bottom of the bag"],right:0,
                    clue:"The tray slides. Wedge it in place with the blanket.",
                },
            ]),
            Vienna=>Sequence{
                prompt:"Play Otto's winding notes. Each correct note turns the key.",
                options:&["Low note","Middle note","High note"],order:[2,0,1],
                clues:["Otto whistles the highest note first.","The reply comes from the lowest pipe.","Finish between those two notes."],
            },
            London=>Ask(&[
                Question{
                    prompt:"Complete the joke. What does a snowman eat for breakfast?",
                    options:&["Hot porridge","Frosted flakes","A boiled egg"],right:1,
                    clue:"Bea frowns. Something cold, please. The name should remind him of snow.",
                },
                Question{
                    prompt:"The phone connects. The ward is still working. What do you send?",
                    options:&["A cracker with a loud snap","A page with the ending missing","A paper crown with the full joke written inside"],right:2,
                    clue:"Bea covers the phone. We need the words, and nothing that wakes a patient.",
                },
            ]),
            NewYork=>Switches{
                prompt:"Switch the lobby lights. Then open the doors.",
                options:&["Trunk","Wide base","Point","Open the doors"],goal:0b110,
                clue:"Sam draws a triangle. Turn on the base and the point. Turn the trunk off.",
            },
            Montreal=>Sequence{
                prompt:"Pack the snowplough driver's supper.",
                options:&["Hot pie","Quilt","Wooden trivet"],order:[2,0,1],
                clues:["Protect the cab floor with the wooden stand.","Put the pie on the stand before wrapping it.","Pull the quilt over the tin."],
            },
            Vancouver=>Ask(&[
                Question{
                    prompt:"Tune Nell's shore signal. Choose a channel.",
                    options:&["Channel one","Channel two","Channel three","Channel four","Channel five"],right:2,
                    clue:"Nell counts two steps up from one.",
                },
                Question{
                    prompt:"The skipper asks which boat to follow. Nell says, Keep the green light on your right.",
                    options:&["Green to starboard","Green to port"],right:0,
                    clue:"The skipper turns the wrong way. Starboard is the right side of a boat.",
                },
            ]),
            Reykjavik=>Sequence{
                prompt:"Bind Gran's Christmas book.",
                options:&["Fit the cover","Stitch the spine","Fold the pages"],order:[2,1,0],
                clues:["Start with the pages. They need a crease.","Stitch along the fold to hold the pages together.","Now protect the book with the cover."],
            },
            Honolulu=>Sequence{
                prompt:"Play the home signal on Kai's sampler.",
                options:&["Bell","Footsteps","Gate latch"],order:[2,0,1],
                clues:["Start by opening the gate.","What's hanging on the gate?","The family comes through on foot."],
            },
        })
    }
}

impl Task {
    pub fn options(&self, w: Work) -> &'static [&'static str] {
        match self {
            Self::Ask(parts) => parts[w.step].options,
            Self::Sequence { options, .. } | Self::Switches { options, .. } => options,
        }
    }
    pub fn valid(&self, w: Work) -> bool {
        match self {
            Self::Ask(parts) => w.step < parts.len() && w.lights == 0,
            Self::Sequence { .. } => w.step < 3 && w.lights == 0,
            Self::Switches { .. } => w.step == 0 && w.lights < 8,
        }
    }
    pub fn prompt(&self, ctx: &Ctx<Ride>, w: Work) -> String {
        let question = |prompt: &str, clue: &str| {
            if w.missed {
                line(
                    ctx,
                    "{clue} {question}",
                    &[("clue", ctx.tr(clue)), ("question", ctx.tr(prompt))],
                )
            } else {
                ctx.tr(prompt)
            }
        };
        match self {
            Self::Ask(parts) => question(parts[w.step].prompt, parts[w.step].clue),
            Self::Sequence {
                prompt,
                clues,
                order,
                options,
            } => {
                let progress = order[..w.step]
                    .iter()
                    .map(|&i| ctx.tr(options[i]))
                    .collect::<Vec<_>>()
                    .join(", ");
                let words = question(prompt, clues[w.step]);
                if w.step == 0 {
                    words
                } else {
                    line(
                        ctx,
                        "{done} of {total} steps complete. So far, {progress}. {next}",
                        &[
                            ("done", w.step.to_string()),
                            ("total", order.len().to_string()),
                            ("progress", progress),
                            ("next", words),
                        ],
                    )
                }
            }
            Self::Switches { prompt, clue, .. } => question(prompt, clue),
        }
    }
    pub fn label(&self, ctx: &Ctx<Ride>, w: Work, i: usize) -> String {
        let name = ctx.tr(self.options(w)[i]);
        if matches!(self, Self::Switches { .. }) && i < 3 {
            let state = if w.lights & (1 << i) == 0 {
                "off"
            } else {
                "on"
            };
            line(
                ctx,
                "{name}, {state}",
                &[("name", name), ("state", ctx.tr(state))],
            )
        } else {
            name
        }
    }
    pub(crate) fn switch_feedback(&self, ctx: &Ctx<Ride>, w: Work, i: usize) -> Option<String> {
        (matches!(self, Self::Switches { .. }) && i < 3)
            .then(|| format!("{}.", self.label(ctx, w, i)))
    }

    /// Commit the selected action. A failed try never clears completed steps.
    pub fn choose(&self, w: &mut Work, i: usize) -> bool {
        let (right, steps) = match self {
            Self::Ask(parts) => (parts[w.step].right, parts.len()),
            Self::Sequence { order, .. } => (order[w.step], order.len()),
            Self::Switches { goal, .. } => {
                if i < 3 {
                    w.lights ^= 1 << i;
                    w.missed = false;
                    return false;
                }
                w.missed = w.lights != *goal;
                return !w.missed;
            }
        };
        w.missed = i != right;
        if !w.missed {
            w.step += 1;
        }
        w.step == steps
    }
}
