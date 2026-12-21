use crate::adventure::{choose, delivered, dial, go, rig, wait, Card, Scene};
use crate::City;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Extra {
    Bicycle,
    Experiment,
    ReturnVisit,
    ThirdPlace,
    Conduct,
    Tango,
    Passenger,
    WhiteWing,
    HarbourLights,
    Letter,
}

pub(in crate::adventure) struct Outcome {
    pub name: &'static str,
    pub scene: &'static str,
    pub journal: &'static str,
}

struct Script {
    city: City,
    title: &'static str,
    room: &'static str,
    setup: &'static str,
    task: &'static str,
    wrong: (&'static str, &'static str),
    act: &'static str,
    turn: &'static str,
    choice: [&'static str; 2],
    outcomes: [Outcome; 2],
    sounds: (&'static str, &'static str),
}

impl Extra {
    pub(crate) fn city(self) -> City {
        self.data().city
    }
    pub(super) fn title(self) -> &'static str {
        self.data().title
    }
    pub(crate) fn sounds(self) -> (&'static str, &'static str) {
        self.data().sounds
    }
    pub(in crate::adventure) fn outcome(self, second: bool) -> Outcome {
        let [first, second_outcome] = self.data().outcomes;
        if second {
            second_outcome
        } else {
            first
        }
    }

    pub(super) fn script(self, path: &[u8]) -> Scene {
        let s = self.data();
        match path {
            [] => choose(
                s.room,
                s.setup,
                "You can stay to help or return to the bike.",
                vec![go("Take a closer look")],
            ),
            [_] if self == Self::Bicycle => rig(
                s.title,
                s.task,
                s.wrong.1,
                vec![
                    dial(
                        "Front fork",
                        &["Backwards", "Facing forwards"],
                        1,
                        "The tyre scrapes the guard. Turn the fork to give the guard clearance.",
                    ),
                    dial(
                        "Brake",
                        &["Connected", "Loose"],
                        0,
                        "The wheel spins, but the brake doesn't catch. Leave it connected for Dad.",
                    ),
                ],
            ),
            [_] => choose(
                s.title,
                s.task,
                s.wrong.1,
                vec![wait(s.wrong.0, s.wrong.1), go(s.act)],
            ),
            [_, _] => choose(
                s.title,
                s.turn,
                "Either choice works. Take whichever you prefer.",
                s.choice.into_iter().map(go).collect(),
            ),
            [_, _, choice, ..] => delivered(Card::SideReply(self, *choice == 1)),
        }
    }

    fn data(self) -> Script {
        match self {
            Self::Bicycle => Script {
                city: City::Wellington, title: "The other way round", room: "A shed off the cable-car lane",
                setup: "Rae spins the front wheel of a bicycle. It stops with a scrape. Rae. It's for Dad. The picture on the box had the front fork pointing this way. The picture on the other side of the box was right-side up.",
                task: "With the wheel raised, the mudguard scrapes against the tyre. The fork is facing the wrong way and pulling the guard in. The brake doesn't need adjusting.",
                wrong: ("Loosen the brake", "Rae spins it again. Same scrape. Turn the fork before touching the brakes."),
                act: "Turn the fork and spin the wheel",
                turn: "The wheel spins free. Rae. I'll have to come clean about the instructions. Do you think Dad would like to find it ready for a ride, or get to teach me the last bit?",
                choice: ["Set the saddle for Dad", "Leave the saddle low so Dad can show Rae how it fits"],
                outcomes: [
                    Outcome { name: "The first ride", scene: "Dad rides to the corner in his slippers. On the way back he rings the bell at Rae three times, with enormous ceremony.", journal: "Rae and Santa got the bicycle ready for Dad's first ride." },
                    Outcome { name: "Leave him the spanner", scene: "Dad puts the spanner in Rae's hand. He shows her how much play to leave, then asks her to show him what she did with the fork.", journal: "Rae and Dad finished the last adjustment together." },
                ], sounds: ("crank", "bell"),
            },
            Self::Experiment => Script {
                city: City::London, title: "A controlled experiment", room: "Bea's sitting room",
                setup: "Bea has put a covered tray beside the fireplace. Bea. My brother says Mum does the presents. Mum knows the answer to every question I've thought of. I need a properly fair test.",
                task: "There are two folded cards. Bea knows the symbol on the outside of the first. The second has a picture inside that Bea hasn't seen. Which can you copy without giving her a chance to tell you?",
                wrong: ("Copy the symbol Bea already knows", "Bea. I might have pointed while you were drawing. Use the one I haven't looked at."),
                act: "Open the sealed card under the tray and copy the picture",
                turn: "The sealed card shows a bicycle with six wheels. Santa draws it exactly. Bea. If you sign that, he'll say I faked a signature. What else can we leave on the paper?",
                choice: ["Trace a corner of the boot buckle", "Draw yourself riding the six-wheeled bicycle"],
                outcomes: [
                    Outcome { name: "The buckle impression", scene: "Bea compares the buckle with the shape on the paper. Bea. I'll accept one very good reason to keep looking. The six wheels still need explaining.", journal: "Bea kept the outline of Santa's buckle with her test." },
                    Outcome { name: "The impossible bicycle", scene: "Bea examines the drawing. Bea. Six wheels and you still haven't drawn any brakes. Give me that pencil. We have a second question.", journal: "Bea and Santa kept the drawing and started a list of further questions." },
                ], sounds: ("post_paper", "post_tap"),
            },
            Self::ReturnVisit => Script {
                city: City::Reykjavik, title: "The name on the base", room: "Gran's table by the bookshop",
                setup: "Sól's gran opens a box she's kept since she was seven. Gran. There you are. I've been practising what to say for years and now, naturally, all I can remember is where I put the box.",
                task: "Gran turns the old music box key. One note buzzes. She points to the loose wooden lid vibrating against the comb. Can you steady the lid while she winds it?",
                wrong: ("Turn the key harder", "Gran. Easy. The key's fine. Put a finger on the lid and I'll wind."),
                act: "Rest a finger on the loose lid",
                turn: "A small tune plays cleanly. Gran. My dad put my name underneath. It's the first thing I remember having that was only mine. I'd like to say thank you now, if you've a minute.",
                choice: ["Sit with her while the tune finishes", "Ask if Sól has heard the story"],
                outcomes: [
                    Outcome { name: "The full tune", scene: "Gran takes Santa's hand and thanks him. She waits for the last note to stop. Then she says his name, just as carefully as her father wrote hers.", journal: "Gran and Santa heard the old tune all the way through." },
                    Outcome { name: "The story passed on", scene: "Sól takes the other chair. Gran turns the box over and shows her the lettering. When she thanks Santa, Sól knows exactly what she's thanking him for.", journal: "Sól heard the story behind the name on Gran's music box." },
                ], sounds: ("crank", "chime"),
            },
            Self::ThirdPlace => Script {
                city: City::NewYork, title: "Third place", room: "The Santa contest registration table",
                setup: "The judge hangs a bronze ribbon on Santa. Santa. Third? Third. I'd like an explanation from the person in charge of giving explanations.",
                task: "The judge points to the scorecards. This round was judged on what the person on the very last chair could hear. Look at the back row's slips to see where the first two picked up their points.",
                wrong: ("Ask for the beard scores", "Judge. That was a different round. Read the back row's slips."),
                act: "Read the back row's scorecards",
                turn: "Judge. Number one paused for every answer. Number two moved his chair nearer. Then you said ho ho ho over a trumpet. Santa. In my defence I can usually outlast a trumpet.",
                choice: ["Move your chair and do one proper greeting", "Ask the winner to teach you how she waits for an answer"],
                outcomes: [
                    Outcome { name: "Bronze with an encore", scene: "Santa moves his chair. A little voice in the back asks for a pony. He waits. It turns out the pony already has a name and a school report. Grandma. Third is fine. Ask her about the report.", journal: "Santa kept third place and finally heard the child in the last row." },
                    Outcome { name: "An appeal withdrawn", scene: "The winner counts three slow beats after the question. Santa tries it and gets a whole story back. Grandma. I'll tell the press you'd like to appeal for fourth.", journal: "Santa withdrew his appeal after a lesson from the winner." },
                ], sounds: ("post_paper", "post_tap"),
            },
            Self::Conduct => Script {
                city: City::Vienna, title: "The conductor's rest", room: "The coffeehouse bandstand",
                setup: "Otto's apprentice puts a baton in Santa's hand. Every chair is full. A player at the back is still fitting a mouthpiece. Santa lifts both arms, then thinks better of it.",
                task: "The musicians have agreed to breathe together, then wait for the baton to come down. The player at the back asks for one breath. You can give it to her without losing the room.",
                wrong: ("Give the downbeat while she's still fitting it", "Otto. One breath. She'll give you a nod when she's ready."),
                act: "Wait for her nod, then give the downbeat",
                turn: "The band starts together. Otto points to two people beside the stage waiting to lead the finish.",
                choice: ["Give the apprentice the last phrase", "Let the quiet player at the back lead out"],
                outcomes: [
                    Outcome { name: "The apprentice's cue", scene: "The apprentice conducts so gently Santa has to lean in to see. The last chord lands together. Otto. Give him back the baton before he asks for a raise.", journal: "Otto's apprentice led the band's last phrase." },
                    Outcome { name: "The little rest", scene: "The back player puts one little silence where the chord should go. Everyone holds it. Then the whole room breathes out at once.", journal: "The player at the back led the band through its quiet finish." },
                ], sounds: ("post_tap", "post_strum"),
            },
            Self::Tango => Script {
                city: City::BuenosAires, title: "The step that waits", room: "The club courtyard",
                setup: "Rosa opens the doors after supper. Marisol offers Santa her hand. Marisol. Before you do anything exciting, can you stand here without moving your feet?",
                task: "Marisol shifts her weight first. Santa can follow the weight before taking a step. Her foot is still in his way until she has finished.",
                wrong: ("Step through while her foot is planted", "Marisol. Wait for my weight to move. Then there's room."),
                act: "Wait for the shift, then walk with her",
                turn: "One step works. Then three. Marisol. Do you want to finish this dance or give Rosa a turn with me? You've learned enough to give us a little space.",
                choice: ["Finish the walk with Marisol", "Clear a space for Rosa to dance"],
                outcomes: [
                    Outcome { name: "The long walk", scene: "Santa walks the whole next phrase without looking at his boots. Marisol. That was almost entirely you listening. Santa. Please put that in writing.", journal: "Santa and Marisol finished a tango with three good steps and a pause." },
                    Outcome { name: "Rosa's turn", scene: "Rosa uses a pause twice as long as Santa's. Marisol knows exactly when she means to move. Santa holds the door so the others can watch.", journal: "Santa cleared the floor so Rosa could have her turn with Marisol." },
                ], sounds: ("step_stone1", "post_cello"),
            },
            Self::Passenger => Script {
                city: City::Sydney, title: "June's lift across the bay", room: "Just above the ferry lights",
                setup: "June waves from the signal platform at the harbour mouth. The ferry crew have offered her a ride back, but her choir is just across the bay. Pip checks the pillion and offers the short lift.",
                task: "June taps the folded pillion footrests with her shoe. She'll need them down before the bike moves, even for the short hop.",
                wrong: ("Tell Pip to go ahead at walking speed", "Pip. Passenger first. Fold the footrests down so she can sit securely."),
                act: "Fold down the footrests for June",
                turn: "June settles in. The crew below are turning the boat. She asks whether to thank them now over the set or wait till she can sing something with her choir.",
                choice: ["Hand June the radio for a quick thank-you", "Ask the ferry to listen when the choir is together"],
                outcomes: [
                    Outcome { name: "June on the air", scene: "June thanks the deckhand by name. The deckhand sounds pleased anyone could see him waving. Pip settles her gently onto the other pier and climbs back onto course.", journal: "June took the short lift and thanked the ferry crew from the pillion." },
                    Outcome { name: "The choir on the pier", scene: "June lands beside the choir and turns them toward the water. The boat answers their first chord with a short toot. Pip waits for the answer, then climbs.", journal: "June led a thank-you from the pier after Santa's short lift." },
                ], sounds: ("air", "whistle"),
            },
            Self::WhiteWing => Script {
                city: City::London, title: "The white wing light", room: "West of the coast",
                setup: "A night mail pilot calls from below the cloud. Her window has fogged around the edge. She can see the bike if it stays above the cloud and leaves its white light on. Pip asks whether to make a steady reference until the window clears.",
                task: "The pilot says a flashing light disappears into the cloud glare. She wants a steady white light alongside, with room between the two aircraft.",
                wrong: ("Flash the lamp and turn in close", "Pilot. I lose a flashing lamp in the glare. Keep it steady and give me room."),
                act: "Hold the steady lamp out to the side",
                turn: "The mail plane stays level with the bike until the window clears. The pilot has one spare frequency for traffic. She asks how to thank the bike.",
                choice: ["Ask her to pass the weather along", "Ask her to tell the mail crew somebody is waiting"],
                outcomes: [
                    Outcome { name: "A clear report", scene: "The pilot gives the next crew the height of the cloud top. A second voice says they'll climb early. Pip dips the lamp once after the mail plane has turned away.", journal: "The mail pilot and Pip passed the cloud report on to the next flight." },
                    Outcome { name: "Somebody is waiting", scene: "The pilot calls her loading crew and tells them Santa is still working. Somebody back at base answers that they've left the kettle on. Pip leaves the lamp steady until she turns.", journal: "The mail pilot called ahead after Santa held a reference light in the cloud." },
                ], sounds: ("tunein", "air"),
            },
            Self::HarbourLights => Script {
                city: City::Honolulu, title: "A quiet bend over the water", room: "The last approach from the open ocean",
                setup: "The radio has a caller who used to steer an evening boat along Oahu. She says the houses below have lit their porches for the boats coming back. Pip can make one wide bend without changing the landing order.",
                task: "She gives two landmarks. The red harbour lamp marks the entrance. The line of porch lights continues along the headland outside the harbour. Where should Pip look to follow the houses?",
                wrong: ("Look inside the harbour entrance", "Caller. Outside it. Follow the line beyond the red lamp."),
                act: "Look along the headland beyond the lamp",
                turn: "One porch at the very end lights up. She says that's her old boat partner, back on shore. Pip can leave the channel open a little longer or let the two of them have it.",
                choice: ["Stay on frequency for their greeting", "Clear the radio so they can talk"],
                outcomes: [
                    Outcome { name: "That last porch", scene: "The second voice asks where she's been. Just around the point, she says. Pip eases back toward the approach as they laugh.", journal: "Two old boat partners answered each other across the last porch light." },
                    Outcome { name: "A clear channel", scene: "The two old friends have the frequency to themselves. Pip leaves the lamps on the left as he turns back toward the airport.", journal: "Pip left a quiet frequency for two old boat partners off Oahu." },
                ], sounds: ("wash", "tunein"),
            },
            Self::Letter => Script {
                city: City::Honolulu, title: "Familiar handwriting", room: "Above the quiet water",
                setup: "Santa takes the folded letter from the delivery bag. He knows where she creased the corner before he looks at it. He waits until the last shore light is out of sight. Santa. A minute to myself, please, Pip.",
                task: "There's a low hiss on the open radio. The bike has a switch that shuts off the radio. The autopilot can keep the same course while Santa reads.",
                wrong: ("Set the envelope on the open radio", "Pip. I'll hold the course. The switch will close the radio."),
                act: "Close the radio and open the letter",
                turn: "She wishes him a good journey. The old kitchen clock runs on the new battery. She'd found one of his shopping lists in the clock drawer and had laughed at how many times he wrote milk. Santa reads that part twice.",
                choice: ["Fold the letter into his inside pocket", "Take another quiet moment before putting it away"],
                outcomes: [
                    Outcome { name: "The inside pocket", scene: "Santa folds the sheet along her creases. Santa. I'll keep it there for a while. Pip. Of course.", journal: "Over the Pacific, Santa took a minute with a private letter." },
                    Outcome { name: "A minute more", scene: "For a little while there is only the night air. Santa puts the letter away. Santa. All right, Pip. Pip. Still on course.", journal: "Santa took a quiet moment over the Pacific before coming home." },
                ], sounds: ("post_paper", "air"),
            },
        }
    }
}
