//! Performances are baked from the same lines that feed the reader and braille.
//! Only the station number needs a separate reading for the synthesizer.
use super::{
    copy::{Cue, Speaker::*},
    production,
};

#[derive(serde::Serialize)]
pub struct Take {
    pub name: &'static str,
    pub voice: &'static str,
    pub rate: f32,
    pub words: &'static str,
}

impl Take {
    pub(crate) fn part(self) -> Option<crate::voices::Part> {
        let (file, speaker) = match self.voice {
            "Mora" => (production::grandma_file(self.name), Grandma),
            "Sleigh Night Santa" => (production::SQUARE_FILE.into(), Santa),
            _ => return None,
        };
        Some(crate::voices::Part {
            file,
            speaker: speaker.name(),
            text: self.words,
        })
    }
}

macro_rules! dialogue {
    ($($name:ident, $who:ident, $words:literal $(, $spoken:literal)?;)*) => {
        $(pub(super) const $name: Cue = Cue::Line($who, stringify!($name), $words);)*
        pub fn takes() -> Vec<Take> {
            vec![$(Take {
                name:stringify!($name),
                voice:match $who { Grandma=>"Mora", Pip=>"bm_fable", Santa=>"Sleigh Night Santa" },
                rate:1.,
                words:dialogue!(@read $words $(, $spoken)?),
            }),*]
        }
        #[cfg(feature = "kokoro")]
        pub(super) fn audio(name:&str) -> Option<&'static [u8]> {
            match name {
                $(stringify!($name) => dialogue!(@clip $who, $name),)*
                _ => None,
            }
        }
    };
    (@clip Pip, $name:ident) => { Some(include_bytes!(concat!("../../desk/", stringify!($name), ".wav"))) };
    (@clip Grandma, $name:ident) => { None };
    (@clip Santa, $name:ident) => { None };
    (@read $words:literal, $spoken:literal) => {$spoken};
    (@read $words:literal) => {$words};
}

#[cfg(not(feature = "kokoro"))]
pub(super) fn audio(_: &str) -> Option<&'static [u8]> {
    None
}

pub(super) fn is_show_title(id: &str) -> bool {
    matches!(id, "DESK" | "LAST") || id.starts_with("UPDATE_")
}

dialogue! {
    QUIP, Pip, "Grandma, the press would like to know why Santa's on a motorbike.";
    BRAKES, Grandma, "Because it's got brakes.";
    NEXT, Grandma, "Next question.";
    ALASKA, Pip, "Last year the officers in Alaska asked for a brake light on the sleigh. Try the lever, Santa.";
    ROOF, Grandma, "Lovely. I can see it from my roof. The reindeer that ran me down last Christmas didn't even signal.";
    BUCKET, Pip, "Santa hired you to handle the press. What's the bucket of snowballs for?";
    DEPARTMENT, Grandma, "That's a different department.";
    GATE, Grandma, "The Sydney paper wants a picture of Santa and his clever bell. Maia wrote the letter. She says we can use her name or just play the bell. What goes to air?";
    CART, Grandma, "Santa opens a post office, says the Sydney paper. Funny. I saw Maia hitch the cart and three streets fill it. Who gets the headline?";
    FLY, Grandma, "Santa saves ferry concert, says the Sydney paper. You gave June a lift. Who deserves the credit for getting that first note out?";
    SING, Grandma, "Sydney says Santa turned a ferry round with one note. I counted three, and a lot of people. Who deserves the credit?";
    ID, Pip, "Channel 3000. 87.7 FM.", "Channel three thousand. Eighty-seven point seven F M.";
    DESK, Grandma, "Grandma's Parcel Desk.";
    UPDATE_FERRY, Grandma, "Grandma's Parcel Desk. The biscuits made it across Istanbul on the ferry. A blanket kept the tray steady and the family got it ashore. I make a point of tucking in the biscuits before I put out the lights.";
    UPDATE_ROOF, Grandma, "Grandma's Parcel Desk. In Nairobi, one lamp lit the kitchen and the roof. A mirror did the work and the aunties poured the tea. That's tonight's engineering report. The kettle had the final say.";
    UPDATE_MODEL, Grandma, "Grandma's Parcel Desk. A family in Istanbul gave their aunt a little ferry in a biscuit tin. Santa found the right door and the ferry stayed upright. The biscuits, I notice, were all off duty.";
    UPDATE_CARD, Grandma, "Grandma's Parcel Desk. A family in Nairobi folded pictures of their courtyard supper into a card for their aunt. They got the whole table into one envelope. I've never managed that, even with sandwiches.";
    MAIA, Grandma, "Maia of Auckland had a word with Santa. Now she can call Grandpa in from the garden with one brass bell. Santa supplied the hook.";
    FAMILY, Grandma, "A family in Auckland would like to keep their names out of the paper. They've given us two seconds of their Christmas.";
    FAMILY_TAG, Grandma, "That was everybody getting home.";
    MAIA_CART, Grandma, "Maia of Auckland has opened a post office on wheels. Her first customer was Grandpa. Her first employee was Santa.";
    STREETS, Grandma, "Three Auckland streets filled a little cart with letters. Someone put a stamp on a biscuit. It arrived in excellent condition.";
    AIR_JUNE, Grandma, "June flew out to the upper deck of a Sydney ferry and gave her choir its first note. Santa was the connecting flight.";
    AIR_DECK, Grandma, "The deck crew cleared a landing spot for a flying motorbike. June made the concert. The crew took a bow in life jackets.";
    AIR_QUAY, Grandma, "The singers on Circular Quay brought a ferry back for June. First prize for volume goes to the chip shop.";
    AIR_FERRY, Grandma, "A Sydney ferry crew heard three notes from the quay, turned back for June and gave the choir a second opening night.";
    LETTER, Pip, "London, Santa. Private line from the roof.";
    LADDER, Grandma, "Maia's cut your name out of the paper. Don't panic. She's stuck it on a little silver hook. She wants the last ten seconds of my show.";
    VISITOR, Grandma, "That family with the gate bell sent me a parcel. No names. I kept my word. Opened it on the roof and now the whole street's up.";
    PENSION, Grandma, "Maia's sent your first pay packet. I told her you were management. She put another biscuit in.";
    STAMPS, Grandma, "Those three streets made you a stamp. I asked for a sheet. They sent me an envelope that took both hands to lift.";
    TICKET, Grandma, "June's sent a ferry ticket. Just one. She wants to know who'll give the driver a lift home. I told her I'd arrange it.";
    JACKET, Grandma, "The deck crew want your measurements. I said I don't give those out. They asked if you're bigger than a lifeboat.";
    CHIPS, Grandma, "That chip shop on the quay has put a new item on the board. A portion of chips so big it takes a choir to finish it.";
    LOG, Grandma, "The ferry captain sent me a page from the ship's log. She's put the whole crew down for one more turn. Your name's in the margin.";
    SLOT, Grandma, "So I gave away your spot on the show. You can thank me later.";
    OFFER, Grandma, "I said yes. You weren't using those ten seconds for anything interesting.";
    LAST, Grandma, "Grandma's Parcel Desk. One last delivery, for Santa.";
    NAME, Grandma, "Maia writes, dear Santa, I've hung your name next to mine. Now the bell rings for you too. Thank you for putting the bell on the gate.";
    ANON, Grandma, "A family who shall remain nameless sent a little brass bell. They say, thank you for keeping Christmas ours. This one's for your front door.";
    WAGES, Grandma, "From Maia, your first week's wages. Two biscuits and a letter. Thank you for getting my post office rolling. Take Christmas Day off.";
    BAG, Grandma, "Three streets in Auckland put your stamp on every envelope. Each one says, thanks for bringing the post. Now it's your turn to get some.";
    FARE, Grandma, "June writes, my ticket's for you. Sit by the window. We'll sing you all the way home. Thank you for saving my place.";
    LIFE, Grandma, "Sydney's deck crew have made a life jacket in your size. They've sewn a note in the pocket. Thank you for bringing our first note back.";
    DINNER, Grandma, "From the singers on the quay, a parcel of hot chips and a note. Thank you for giving us a part. Come and sing with us again.";
    TURN, Grandma, "The captain's log reads, one extra turn of the harbour, in honour of Santa. Thank you for reminding us who we nearly left behind.";
    JOB, Grandma, "For the record, Santa did a good job tonight.";
    TOKYO_TRY, Grandma, "One correction from Tokyo. The claw machine did not win a toy Santa. It won the actual Santa, by his boot. Aki says he's keeping the photo.";
    TOKYO_PASS, Grandma, "Aki's brother used Santa's coin for a turn at the claw machine. He left without the toy, but with a plan to make his own. First improvement. The boots come off.";
    PRIVATE, Pip, "We're off the air, Grandma. I'll tell him.";
    SQUARE, Santa, "I heard that. So we’re square, then?";
    CLAIM, Grandma, "I said you did a good job, Santa. I didn't say I'd dropped the claim.";
    SHORT, Grandma, "Off the air, Santa. You gave away your headline. Best press you've had in years.";
}

#[cfg(all(test, feature = "kokoro"))]
#[test]
fn desk_performances_follow_the_checked_in_script() {
    let takes = crate::desk::takes();
    assert_eq!(
        serde_json::to_string_pretty(&takes).unwrap() + "\n",
        include_str!("../../desk/script.json").replace("\r\n", "\n")
    );
    for take in takes {
        if take.voice != "bm_fable" {
            assert!(audio(take.name).is_none());
            continue;
        }
        let bytes = audio(take.name).unwrap();
        assert!(
            crate::voices::wav_seconds(bytes).is_some_and(|s| s > 0.1),
            "{}",
            take.name
        );
    }
}
