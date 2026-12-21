use super::{choose, delivered, dial, go, rig, wait, Card, Scene};
use crate::City::{self, *};

pub(super) struct Outing {
    pub title: &'static str,
    pub invitation: &'static str,
    stage: &'static str,
    story: &'static str,
    pip: &'static str,
    controls: [(&'static str, &'static [&'static str]); 2],
    ready: &'static str,
    choices: [&'static str; 2],
    cards: [Card; 2],
}

pub(super) fn outing(city: City) -> Outing {
    match city {
        Nairobi => Outing {
        title: "A roof for two rooms", invitation: "Help Wanjiku put a film on one sheet for neighbours upstairs and in the courtyard.", stage: "Two audiences, one picture", story: "Wanjiku. Our roof show is sold out. The neighbours downstairs can see the back of the sheet if we turn it across the stair. Pull it taut so they can follow the picture.", pip: "Folded shadows look different from either side. Give both groups a flat sheet before the film.",
        controls: [("Sheet", &["Against the wall", "Across the stair"]), ("Pins", &["Top edge", "All four corners"])],
        ready: "The picture is steady. Wanjiku holds up two reels. The upstairs audience brought a silent comedy. The courtyard brought old footage of the building under construction.", choices: ["Play the comedy", "Play the building film"],
        cards: [Card::Laughter, Card::Film],
    },
CapeTown => Outing {
        title: "Downhill and back", invitation: "Help Dani make the backyard cableway carry a lost parcel uphill.", stage: "The uphill run", story: "Dani. The label blew off our parcel, and the wrapping is fine. First get it back above the wall. Put the counterweight opposite the uphill carriage and lock its hook.", pip: "A weight that can fall can pull a carriage up. The hook has to close around the loop.",
        controls: [("Counterweight", &["Same side as carriage", "Opposite side"]), ("Hook", &["Open", "Locked"])],
        ready: "The parcel climbs. In the box there's a tin of paint and a long note from the neighbour whose fence it belongs to.", choices: ["Paint a new destination sign", "Paint a picture on the carriage"],
        cards: [Card::Sign, Card::Gull],
    },
Rio => Outing {
        title: "The lane in stereo", invitation: "Help Beto and Joana carry a live performance across two apartment blocks.", stage: "Across the balcony rail", story: "Beto. Auntie answers my rhythm across the lane, but her sound is getting swallowed. Tilt her drum out past the balcony rail and pull the sound curtain away from the opening.", pip: "Point the drum toward the people you want to hear it. Keep the opening free.",
        controls: [("Drum", &["Into the room", "Over the rail"]), ("Curtain", &["Over the opening", "Against the wall"])],
        ready: "Both rhythms cross the lane. Joana asks which end should begin the dance.", choices: ["Start with Auntie's palm on the drum", "Start with Beto's pandeiro"],
        cards: [Card::Palms, Card::Pandeiro],
    },
BuenosAires => Outing {
        title: "A seat at the club", invitation: "Give the club's two caretakers a joint Christmas break.", stage: "The shift handover", story: "Marisol. Rosa and Fede work opposite shifts. They're both here now. Hang the spare key where both can reach it and turn the fan towards their seats. I'll watch the door.", pip: "Both caretakers need the key on their side of the counter. The fan is for people, even at Christmas.",
        controls: [("Spare key", &["Behind the desk", "On the shared hook"]), ("Fan", &["On the door", "On the two seats"])],
        ready: "Rosa and Fede have fifteen minutes together. Marisol has set out a battered tournament tin and a blank scorecard.", choices: ["Ask them to sign their first scorecard together", "Set up a doubles table for after supper"],
        cards: [Card::Scorecard, Card::Doubles],
    },
        _ => unreachable!("southern adventure"),
    }
}

pub(super) fn script(city: City, path: &[u8]) -> Scene {
    let o = outing(city);
    match path {
        [] if city == Nairobi => choose(o.stage, o.story, o.pip, vec![wait("Behind the locked lift", "A blank wall backs onto the lift. Both audiences need a clear side of the sheet."), go("Landing between the roof and courtyard"), wait("Against the roof wall", "The people in the courtyard can't see the back of that wall."), wait("By the far door", "The stair door clips a sheet hung that close.")]).map(2),
        [] if city == CapeTown => choose(o.stage, o.story, o.pip, vec![wait("Inspect the downhill pole", "That's where the empty carriage is stuck. The anchor and counterweight are uphill."), go("Inspect the uphill pole")]),
        [] if city == Rio => choose(o.stage, o.story, o.pip, vec![go("Listen from the far balcony"), wait("Listen from the street", "Below the rail you hear the drum. The neighbours who need to hear it are opposite the rail.")]),
        [] => choose(o.stage, o.story, o.pip, vec![go("Check the welcome desk"), wait("Borrow Rosa's key", "Rosa already has her key. Look for the spare on the welcome desk.")]),
        [_] => rig(o.stage, o.pip, o.pip, o.controls.into_iter()
            .map(|(name, settings)| dial(name, settings, 1, o.pip)).collect()),
        [_, _] => choose(o.title, o.ready, "Either choice works. Choose what you want the neighbours to see or hear.", o.choices.into_iter().map(go).collect()),
        [_, _, selection, ..] => delivered(o.cards[usize::from(*selection)]),
    }
}
