use crate::{
    delivery::{Question, Task},
    season::Stamp,
    City,
};
use City::*;

pub(crate) fn delivery(city: City) -> Task {
    match city {
        Nairobi => Task::Ask(&[
            Question {
                prompt: "Amina opens the battery box. Which circuit should stay connected?",
                options: &["The roof lantern", "The courtyard kitchen", "The broken stair light"],
                right: 1, clue: "Amina's aunt is carrying hot tea in the courtyard. Leave her a clear view.",
            },
            Question {
                prompt: "The kitchen lamp shines onto the mirror. Where do you aim the reflection?",
                options: &["Into the lantern's open side", "At the stairwell", "Into the kitchen window"],
                right: 0, clue: "The kitchen is already lit. Aim the spare light into the roof lantern.",
            },
        ]),
        CapeTown => Task::Sequence {
            prompt: "Send Jules's carriage downhill with the biscuits intact.",
            options: &["Let the carriage roll", "Release the catch", "Lower the brake"],
            order: [2, 1, 0],
            clues: ["Control the speed before you unlock the carriage.", "Now that the brake is on, unlock the carriage.", "Ease it out along the wire."],
        },
        Rio => Task::Switches {
            prompt: "Choose a speaker to switch it on or off. Choose Start the song to test.",
            options: &["Dona Celina's balcony", "Middle window", "Beto's balcony", "Start the song"],
            goal: 0b101, clue: "Each balcony needs its own speaker. Leave the middle channel off for the sleeping baby.",
        },
        BuenosAires => Task::Ask(&[
            Question {
                prompt: "Where should Rosa's covered plate wait?",
                options: &["On the bench under the fan", "On an unused scorecard", "On the sideboard in the sheltered corner"],
                right: 2, clue: "Follow the fluttering scorecards away from the draft.",
            },
            Question {
                prompt: "How will Rosa know which chair is hers?",
                options: &["Tie the blue ribbon to the back", "Put the ribbon in her plate", "Pin the ribbon to a scorecard"],
                right: 0, clue: "Leave the ribbon where Rosa's hand will touch as she pulls out the chair.",
            },
        ]),
        _ => unreachable!("southern delivery"),
    }
}

pub(crate) struct ReturnJob {
    pub options: &'static [&'static str],
    pub order: [usize; 3],
    pub clues: [&'static str; 3],
    pub stamp: Stamp,
}

pub(crate) fn return_job(city: City) -> ReturnJob {
    let (options, order, clues, stamp) = match city {
        Nairobi => (
            &[
                "Blue stair rail",
                "Steaming kitchen pot",
                "Orange roof lamp",
            ],
            [1, 0, 2],
            [
                "Start the folding card at the bottom, where the tea is made.",
                "Fit the picture that climbs from the kitchen.",
                "Finish at the top with the lantern.",
            ],
            Stamp::Courtyard,
        ),
        CapeTown => (
            &[
                "Strap the gull into the bench",
                "Signal Auntie",
                "Fold the wings",
            ],
            [2, 0, 1],
            [
                "First make the gull narrow enough to fit.",
                "Now the wings fit. Secure the gull to its bench.",
                "Let Auntie know her passenger is ready.",
            ],
            Stamp::Carriage,
        ),
        Rio => (
            &[
                "Applause from both blocks",
                "Dona Celina's first line",
                "Beto's reply",
            ],
            [1, 2, 0],
            [
                "Start with the woman who opens the song.",
                "Put the other balcony's reply beside her line.",
                "Close with the sound of both balconies together.",
            ],
            Stamp::Counterpoint,
        ),
        BuenosAires => (
            &[
                "Attach the ribbon",
                "Move the card to the welcome table",
                "Lay the photo flat",
            ],
            [2, 0, 1],
            [
                "Uncurl the photo before putting the ribbon through.",
                "Thread the blue ribbon through the corner.",
                "Leave the finished card where the shifts cross paths.",
            ],
            Stamp::Ribbons,
        ),
        _ => unreachable!("southern return"),
    };
    ReturnJob {
        options,
        order,
        clues,
        stamp,
    }
}
