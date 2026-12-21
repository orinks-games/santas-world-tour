use super::{choose, delivered, dial, go, rig, wait, Card::*, Scene};

pub(super) fn lunch(path: &[u8]) -> Scene {
    match path {
        []=>choose("Wynyard Quarter",
            "Nina. Christmas picnic for the early ferry crews. The whole table's on wheels. Trouble is, we can't get it across the tram tracks.",
            "Two little front wheels can catch in the groove. Lift just those. I'll set the bike to walking pace.",
            vec![wait("Tow it by the back legs","The front casters twist into the rails. Nina catches the watermelon."),
                 go("Hitch the front edge to the bike's rack"),
                 wait("Lift the whole table","Too broad for the bollards. On two wheels we can steer it through.")]),
        [_]=>rig("A wharf in summer",
            "Nina. The table rolls beautifully. Rig the picnic sail for the morning. The sun comes up over the harbour and the sea breeze needs a way out at the back.",
            "Shade the harbour side. Set the street flap to Rolled up. Otherwise we'll be picnicking on the next island.",
            vec![dial("Canvas shade",&["Street side","Harbour side"],1,"Morning sun off the water would shine straight under that edge."),
                 dial("Street flap",&["Tied down","Rolled up"],1,"The cloth fills like a sail. We need an opening for the breeze.")]),
        [_,_]=>choose("Two more places",
            "Nina. There are two drivers still out on the water. I hate leaving them a pair of empty chairs.",
            "We've a spare plank for the end, or a pair of tins with very tight lids.",
            vec![go("Make the end of the table into a bench for the next shift"),
                 go("Fly two breakfast tins out to the ferry")]),
        [_,_,0]=>delivered(Bench),
        _=>delivered(Breakfast),
    }
}

pub(super) fn kite(path: &[u8]) -> Scene {
    match path {
        []=>choose("Above the Basin Reserve",
            "Rae. Dad's running a Christmas show at the planetarium. My invitation to lunch is up there somewhere. I posted it by kite.",
            "A letterbox with a tail. Look for a red string climbing away from the cricket ground.",
            vec![wait("Harbour. A white line of foam","The line breaks up. A boat goes by."),
                 go("Cricket ground. A red line stretched tight"),
                 wait("Road. Two long black wires","The wires end at a pole. No dancing tail.")]),
        [_]=>choose("Flying beside the string",
            "Rae. Follow the line to the next knot. The paper tail is below a blue flag, just over the trees.",
            "We're low over the grass. Climb a row, then follow the tail into the trees.",
            vec![wait("High. Flagpole","The tail is below the flag."),wait("High. Blue flag","The letter's a little lower."),wait("High. Cloud","The string disappears below."),
                 wait("Middle. Stand","That's a scarf waving. Look towards the trees."), wait("Middle. Floodlight","The line goes past the lamp towards the trees."),go("Middle. Tree tops and a paper tail"),
                 wait("Low. Cricket pitch","The string rises over the grass."),wait("Low. Hedge","Just leaves at this height."),wait("Low. Tree trunks","The knot is at the top of the trees.")]).map(3).start_at(6),
        [_,_]=>choose("A two-way post",
            "Rae. There's a second envelope tied to the tail. Dad's invited me up to see the stars. We could take the sandwiches!",
            "The runners can carry the hamper. Or we can tow the kite over the dome and let him reel it in.",
            vec![go("Carry Rae and lunch up the hill"),go("Fly both invitations past the planetarium window")]),
        [_,_,0]=>delivered(Stars),
        _=>delivered(Tail),
    }
}

pub(super) fn singer(path: &[u8]) -> Scene {
    match path {
        []=>choose("Circular Quay",
            "June. That's my choir on the ferry. I've still got the first note in my pocket. Santa, can you get me to them or get them back to us?",
            "A spare seat behind you. Or a whole audience waiting on the quay. I'd call that a choice of choirs.",
            vec![go("Fit a second helmet and fly June out"),go("Lead the people on the quay in the opening bars")]),
        [0]=>choose("Three wakes",
            "June. The middle ferry. I can see the conductor's white sleeves on the upper deck. He's been holding his arms up for ages.",
            "Move across to the middle wake and climb to the open deck. The captain has cleared a space for us.",
            vec![wait("Left upper deck. A wedding","A fine choir. The bride shakes her head."),go("Middle upper deck. White sleeves waving"),wait("Right upper deck. Empty benches","A deckhand points back towards the middle ferry."),
                 wait("Left cabin. Clinking glasses","Wrong boat. The choir is outside."),wait("Middle cabin. Music overhead","Right ferry. Fly up one deck."),wait("Right cabin. Sleeping feet","These passengers would very much prefer a silent night.")]).map(3).start_at(3),
        [0,_]=>choose("Above the open deck",
            "June. They're breathing in. Ease me down between breaths. Then I'll give them that long low note.",
            "The runner tips are level with the rail. Bring the wheels down onto the landing mat.",
            vec![wait("Hover by the rail","The breeze takes the music off the stands. June points down."),
                 go("Set down gently on the mat")]),
        [0,..]=>delivered(Solo),
        [1]=>refrain("June. We go low, high, then back to low. The conductor will know it anywhere. Give me the first note.",false),
        [1,_]=>refrain("June. Low is in. Take us right up now. Even the chip shop's joining in.",true),
        [1,_,_]=>refrain("June. Low, high. They're leaning over the rail. Bring us home to the first note.",false),
        _=>delivered(Quay),
    }
}
fn refrain(words: &'static str, high: bool) -> Scene {
    let (low, top) = if high {
        (
            wait("Low hum", "That's where we started. June lifts her hand."),
            go("High hum"),
        )
    } else {
        (
            go("Low hum"),
            wait("High hum", "June lowers her hand. This one's down low."),
        )
    };
    choose(
        "The quay sings",
        words,
        CHORUS,
        vec![
            low,
            wait(
                "Middle hum",
                "June holds two hands far apart. Just the two ends of the scale.",
            ),
            top,
        ],
    )
    .start_at(if high { 0 } else { 1 })
}

pub(super) fn train(path: &[u8]) -> Scene {
    match path {
        []=>choose("A box at the barrier",
            "Station attendant. Last train out. Someone left this box of little white gloves. A girl in the front carriage came back to ask for it.",
            "I'll match the bike to the train. Glide along the lit windows and talk to the girl up front.",
            vec![go("Front. A girl in a paper crown"),wait("Second. A man with an umbrella","The man points to the front window."),
                 wait("Third. Someone drawing a star","A paper crown bobs up at the front."),wait("Rear. A sleeping passenger","We can ask the girl up front without waking anyone.")]).start_at(3),
        [_]=>choose("Alongside the last train",
            "Girl. They're for my dad's very last shift. He's one carriage behind the man with the umbrella. Look for a star on his sleeve.",
            "Count from the front. An umbrella, then the next carriage towards the back. Have a look at those sleeves.",
            vec![wait("Front. A girl in a paper crown","She points past the umbrella."),wait("Second. A man with an umbrella","He draws a star and points one carriage back."),
                 go("Third. A silver star on a navy sleeve"),wait("Rear. A sleeping passenger","The passenger has a star on a bag. Look one carriage forward.")]),
        [_,_]=>choose("The stationmaster's last salute",
            "Girl. Dad's retiring. His gloves wore through waving trains away. We made a pair for everyone in the family.",
            "We've caught them before the terminus. We can surprise him now, or send the box ahead.",
            vec![go("Hand the box to Dad at the platform"),go("Bring the whole family to the platform in white gloves")]),
        [_,_,0]=>delivered(Salute),
        _=>delivered(Platform),
    }
}

pub(super) fn feast(path: &[u8]) -> Scene {
    match path {
        []=>choose("A kitchen after dark",
            "Cora. Noche buena for the hospital porters. Four tins of rice cakes and two heavy pots. You can borrow my kitchen scales, Santa.",
            "One pannier already has the four tins. They're a kilo each. Let's weigh the pots.",
            vec![go("Balance a pot against two one-kilo weights")]),
        [_]=>rig("Both sides of the bike",
            "Cora. Each pot weighs two kilos. Four tins are already on the left. Both pots must go on the right, and my soup likes to be upright.",
            "Match four kilos with another four. Then turn the lids to the sky. We'd rather serve the soup in bowls.",
            vec![dial("Right pannier",&["One pot","Empty","Two pots"],2,"The left runner hangs low. We still have room for both pots on the right."),
                 dial("Pot lids",&["Sideways","Facing up"],1,"Level bike, sideways soup. Turn the pots upright.")]),
        [_,_]=>choose("The staff entrance",
            "Porter. We're taking turns. Only half of us can sit down at once. Cora sent her good tablecloth again.",
            "A pannier opens into a tray. Two trays would make a very long table, or a very small restaurant on wheels.",
            vec![go("Fold out a table across the two benches"),go("Make a supper trolley for the porters on duty")]),
        [_,_,0]=>delivered(Supper),
        _=>delivered(Trolley),
    }
}

pub(super) fn boats(path: &[u8]) -> Scene {
    match path {
        []=>choose("Christmas afloat",
            "Ben. We make a new lantern every year. Mum forgot this one. Her boat's in the back row, between two boats with antlers.",
            "Skim along each row. A boat with antlers on both sides of it. Ben says the back row is farther from shore.",
            vec![wait("Back left. Antlers, one low horn","Those antlers belong to one neighbour."),go("Back middle. A bare hook, two short toots"),
                 wait("Back right. Antlers, one high horn","Look between the two sets of antlers."),
                 wait("Front left. A string of stars","Too close to the shore."),wait("Front middle. Two little trees","The back row is farther out."),
                 wait("Front right. A bare hook, one toot","Another bare hook. This one's in the front row.")]).map(3).start_at(5),
        [_]=>choose("Two short toots",
            "Ben. That's her. The new lantern is a salmon. The hook is high over the deck. Catch it by the loop on the fin so it swims level.",
            "This fish has three loops. The middle one's at the balance point.",
            vec![wait("Hook the tail","The nose dips into the sea."),wait("Hook the nose","The fish looks straight up at the moon."),go("Hook the top fin")]),
        [_,_]=>choose("A school of lights",
            "Mum. Ben, the little ones think you've caught the moon! How shall we bring her in?",
            "I can match the boat or fly below the glow. Both involve a rather large fish.",
            vec![go("Lead with the bike and make the salmon chase the light"),
                 go("Skim beside the boat and draw a silver wake")]),
        [_,_,0]=>delivered(Salmon),
        _=>delivered(Shimmer),
    }
}

pub(super) fn lei(path: &[u8]) -> Scene {
    match path {
        []=>choose("The last run",
            "Noe. Auntie drives the last bus. Everyone on her line left a flower for a Christmas lei. Please get to the stops ahead of her.",
            "The route card reads market, library, beach. We'll string the flowers in bus order, one stop at a time.",
            vec![wait("Beach. Red hibiscus","The beach is last. The market comes first."),go("Market. White plumeria"),wait("Library. Purple orchids","A reader points you back to the market.")]),
        [_]=>choose("A thread of white",
            "Flower seller. Two readers saved the next flowers between them. Follow the bus lane up to the books.",
            "The library's next. Then we'll double back for the red blossom.",
            vec![wait("Beach. Red hibiscus","One stop too far. Go back to the readers."),go("Library. Purple orchids")]),
        [_,_]=>choose("White, then purple",
            "Readers. The bus has turned the corner. There's still a red flower at the end of the line. Cut over the water.",
            "The beach is just ahead. Leave the two ends of the thread long enough to tie.",
            vec![go("Fly the last stretch to the beach")]),
        [_,_,_]=>choose("A bus full of empty seats",
            "Noe. She always calls out every stop, even when there's nobody on board. I want her to know we were all here.",
            "We could board together or greet her from every seat. You did pack that roll of ribbon.",
            vec![go("Bring the neighbours aboard to give her the lei"),go("Tie each neighbour's note to a seat and leave the lei on the wheel")]),
        [_,_,_,0]=>delivered(Passengers),
        _=>delivered(Ribbon),
    }
}

pub(crate) const CHORUS: &str =
    "Low, high, low. Hold each note as long as you like. Nobody's watching a clock.";
