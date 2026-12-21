//! London conceals two storybook places. The model makes the crossing,
//! not the chandelier. No clock, coordinates, recorder or other save slot.
use super::{choose, delivered, dial, go, rig, wait, Card, Model, Scene};

pub(super) fn commission(path: &[u8]) -> Scene {
    match path {
        []=>choose("A turn above the Thames",
            "Pip. A chart has unfolded across the handlebars. Greywater Quay, by Christmas magic only. We'll be back over London in the same minute.",
            "Greywater Quay, Santa. The ink's still wet. I wouldn't lean too far over the sea.",
            vec![go("Follow the gulls down to the sea steps")]),
        [_]=>choose("Greywater Quay",
            "Harbormaster Odessa. A commission, Santa. A pocket harbour for a light that can't leave a chandelier. Shipyard supplied the box. Pick the bit that ought to move.",
            QUAY,
            vec![go("The skiff. Its bell taps twice on the mast"),
                 go("The shipyard crane. Its winch complains"),
                 go("The Brinehouse door. Lamplight and an argument spill out")]),
        [_,0]=>choose("The chandlery",
            "Odessa. The little skiff must roll from side to side. At each end of its swing, the bell should just kiss the mast.",
            "A curved bottom rocks. We've had extensive evidence from my pencil case.",
            vec![wait("A square block","The deck stays level. The bell dangles a hair from the mast."),
                 go("A curved cradle"),
                 wait("A winding drum","The boat goes up and down. The bell goes up and down with it.")]),
        [_,1]=>choose("The chandlery",
            "Odessa. This crane's to lift a crate of oranges. Find me a fitting that takes up the slack every time the handle turns.",
            "Look for a cylinder to wind the rope round. Don't mind the noise. That's how we know it's working.",
            vec![wait("A door hinge","The arm folds. The rope still trails on the shingle."),
                 wait("A curved cradle","The oranges rock gently. They remain on the quay."),
                 go("A winding drum")]),
        [_,2]=>choose("The chandlery",
            "Odessa. Fit something down one edge so the little door swings both ways. Half that lot stand outside to argue with the other half.",
            "The edge beside the wall must stay put while the edge with the knob swings out.",
            vec![go("A brass hinge"),
                 wait("A winding drum","The door winds up like a blind. Everyone can see everyone's cards."),
                 wait("A square block","That props it open. The Brinehouse would like to keep some of the heat.")]),
        [_,piece,_]=>choose("The empty tower",
            match piece {
                0=>"Odessa. Two taps. That's her. Now, leave the lighthouse empty. The customer was particular about that.",
                1=>"Odessa. Hear that squeal? Three drops of oil and it'll be ruined. Leave the lighthouse empty. Customer's orders.",
                _=>"Odessa. They're arguing over who gets the last word. Leave the lighthouse empty, will you? Special request.",
            },"The address is written on the bottom. Wicket's games parlor. Small hours delivery.",
            vec![go("Strap the model between the runners and ride through the chart")]),
        [_,_,_,_]=>choose("Inside the chart. Wicket's at two in the morning",
            "Mabel's note. Opened in 1926. Shut for twelve years. Open again, and already taking in shipping. Pie on the stairs is spoken for.",
            LOBBY,
            vec![go("Unwrap the harbour under the chandelier")]),
        [_,_,_,_,_]=>choose("A very small voice",
            "Wicket. Hello. I asked for the empty bit. People come here because they see me in the window. Could I do that for a boat?",
            "We could borrow a reflection. Wicket can stay right there.",
            vec![go("Offer Wicket the silver lid as a mirror")]),
        [_,_,_,_,_,_]=>rig("A new lighthouse",
            "Wicket. Yes please. Catch my light from above. Send it through the tower to the sea steps. That's where people come in.",
            "Point the lid up at the chandelier. Turn the tower towards the steps. I'll hold the box level.",
            vec![dial("Mirror",&["Facing the door","Facing up","Facing the floor"],1,
                "The lid stays dark. The chandelier is overhead."),
                 dial("Tower",&["Shipyard","Brinehouse","Sea steps"],2,
                "Light falls on the roofs. The little landing is still in shadow.")]),
        [_,_,_,_,_,_,_]=>choose("A trail of flour",
            "Wicket. There's the beam! Oh. Biscuit's taken the key. Look where the floury paw marks go. Across the mat, then under a chair.",
            "Biscuit came in from the kitchen. I'd follow that last print.",
            vec![wait("Lift the mat","A neat line of white paws goes on past it."),
                 wait("Look by the pie","The pie is quite alone. A hush like falling snow settles on the stairs."),
                 go("Slide a saucer under the chair")]),
        [_,_,_,_,_,_,_,_]=>choose("Theo's tiny handwriting",
            "Theo Penhallow's note. Letters suit me since my hearing went. I built the Echo in the cellar to remember our sounds. Let it remember your harbour.",
            PENCIL,
            vec![go("Write Theo a thank you and let Wicket call the start")]),
        [_,piece,..] if path.len()==9=>choose("The Echo in the cellar",
            match piece {
                0=>"Wicket. Now! Two taps. There's a little boat coming up my strip of light. I never thought I'd get to wave one in.",
                1=>"Wicket. Now! That little squeal. The crane's brought up a whole crate of suns. Oh. They're oranges.",
                _=>"Wicket. Now! The door swings open and everyone talks at once. I'd know a games night anywhere.",
            },
            ECHO,
            vec![go("Stop the handle and leave a quiet space")]),
        [_,piece,..]=>delivered(Card::Harbour(match piece {
            0=>Model::Skiff,1=>Model::Crane,_=>Model::Door
        })),
    }
}

pub(crate) const QUAY:&str="The shingle rattles. Two taps on a mast, a protesting winch, a particularly lively discussion at the Brinehouse. All perfectly seaworthy.";
pub(crate) const LOBBY: &str =
    "It's Wicket's shift. Look up. That little light in the lobby chandelier is expecting us.";
pub(crate) const ECHO: &str =
    "The Echo plays the harbour back to the lobby. Wicket would like to hear what comes next.";
pub(crate) const PENCIL: &str =
    "The key's on the saucer. There's a pencil tied to the note. An excellent precaution.";
