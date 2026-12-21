//! Short cues for the navigator. Gameplay instructions use the player's
//! speech channel and can be remapped independently of the voice cache.
use crate::{geography::WEATHER_CITIES, radio::Call, City, Page, Run};
use City::*;

pub const GREETING: &str = "Happy Christmas, Santa. Pip here, your Polar Intelligence Pilot. It's Christmas Eve in Auckland. The sleigh's axle has snapped.";
pub const BIKE: &str = "The elves made a motorbike from the sleigh. It steers itself. The runners fold out for flight. Checked twice, naturally.";
pub(crate) const CLEARANCE: &str = "Pip reporting. The quay is clear for takeoff.";

const RETURN: &str = "Evening, Santa. Pip here. Auckland again. I've checked the axle. The elves have thoughtfully removed it.";
const AGAIN: &str = "The motorbike still steers itself. Runners for flight, wheels for the road. I've put the mince pies somewhere flatter.";
const NORTH: &str = "Pip reporting for Christmas Eve, Santa. The northern runners are fitted. I've packed a bookmark, just in case.";
const GATE: &str = "Blue gate ahead. Do mind the beans. Grandpa counts them.";
const CRAWL: &str = "At this speed, Santa, I can read the names on the letterboxes.";
const FAST: &str = "Your hat is keeping up. Just.";
const BELL: &str = "Nell knows that bell. I think we've brought a little of Auckland with us.";
const LAMP: &str = "Two shadows in the fog. Good. For a moment I counted three.";
const ENGINE: &str = "Kai was right. The motor's a shade flat. Kindly keep that to yourself.";
const MAP: &str = "Maia found Vienna on the lid. Now we only need to find it under the clouds.";
const LABEL: &str = "A horse for a song. I do hope Otto still accepts that currency.";
const BOOK: &str = "There's a parcel on my chart marked urgent. It's Gran's next chapter.";
const CLOUD: &str = "A fine view from up here. Every cloud appears to have a matching lid.";
const LUNCH: &str = "A whale has just answered Kai. I believe we're both invited to lunch.";
const HOME: &str = "There's the garden. Grandpa's left the gate open for us this time.";
const AGAIN_SEA: &str = "Same sea, Santa. Different ferry. I've checked the timetable.";
const CANAL: &str = "The pilot below has flashed us a light. Do take your hat off the lamp.";
const TUNE: &str = "High, low, middle. I heard Nell whistling it all the way across Canada.";
const BIRD: &str = "Those are the carol ships. Nell's conducting them with a torch.";
const WIRE: &str = "I can hear Maia adjusting the aerial. And, I think, Grandpa making tea.";

const TWICE: &str = "Two knocks. I'd send two back. Three might be asking for a second cake.";
const ONCE: &str = "One long whistle, Santa. Just the one reply, please.";
const TILES: &str =
    "Match a mane with hooves, or a beak with wings. Either will bring the house down.";
const SHOW: &str = "The shadows match. Light the screen when you're ready. I'm saving you a seat.";
const LOFT: &str = "We have the spoon. Let's try the boathouse. Mind the wet paint.";
const BOWL: &str =
    "That's the boat sorted. I suspect the kitchen will need a volunteer to taste the pudding.";
const PRINT: &str =
    "Both rooms fit, Santa. It's a question of which memory Gran would like to see.";
const STRINGS: &str = "Those wheels are keeping excellent time. Add the fiddle from the parlour.";
const TRACK: &str = "That fiddler needs a rhythm section. Try the train on the platform.";
const REWIND: &str =
    "Three sounds, ready to send. We can still undo the last one. A luxury I wish we'd had last Tuesday.";

impl crate::crossing::Activity {
    pub fn hint(&self, site: crate::crossing::Site) -> &'static str {
        use crate::crossing::{Activity::*, Tone};
        match self {
            Jetty {
                answer: Some(Tone::Knock),
                ..
            } => TWICE,
            Jetty {
                answer: Some(_), ..
            } => ONCE,
            Screen { beak, wings, .. } if beak == wings => SHOW,
            Screen { retry: true, .. } | Screen { beak: true, .. } => TILES,
            Windows { seen: 1 } => LOFT,
            Windows { seen: 2 } => BOWL,
            Windows { seen: 3 } => PRINT,
            Dial {
                lead: Some(Tone::Rails),
                ..
            } => STRINGS,
            Dial { lead: Some(_), .. } => TRACK,
            Tape { notes } if notes.len() == 3 => REWIND,
            _ => site.pilot(),
        }
    }
}

impl Run {
    pub(crate) fn quay_clearance(&self) -> bool {
        self.page == Page::Runway && self.at == Auckland && self.visited.len() == 1
    }

    pub fn opening(&self) -> &'static str {
        match self.page {
            Page::Welcome if self.aurora => NORTH,
            Page::Welcome if self.seed > 1 => RETURN,
            Page::Welcome => GREETING,
            _ if self.seed > 1 => AGAIN,
            _ => BIKE,
        }
    }

    // A single, optional observation per stretch. The same reading is
    // available on demand if a radio call or slow reader took precedence.
    pub fn observation(&self) -> &'static str {
        let answer = |call| self.calls.iter().find(|m| m.call == call).map(|m| m.second);
        if self.page == Page::Road && self.returning() {
            return self.at.again().pip;
        }
        if self.page == Page::Road {
            return match (self.at, self.speed) {
                (_, 0) => CRAWL,
                (_, 4) => FAST,
                (Auckland, _) => GATE,
                (Vancouver, _) => BIRD,
                _ => "",
            };
        }
        if self.awaiting_site() && self.fraction() >= 0.5 {
            return self.chart.via.unwrap().pilot();
        }
        match self.target {
            Auckland if self.seed > 1 => HOME,
            Sydney if answer(Call::Beacon) == Some(true) => BELL,
            Sydney if answer(Call::Beacon) == Some(false) => LAMP,
            Sydney if self.seed > 1 => AGAIN_SEA,
            Tokyo | Manila if answer(Call::Tracker) == Some(true) => ENGINE,
            Istanbul if answer(Call::Garden).is_some() => WIRE,
            Vienna if answer(Call::Garden) == Some(false) => MAP,
            Vienna if answer(Call::Garden) == Some(true) => LABEL,
            Reykjavik if self.seed.is_multiple_of(2) => BOOK,
            Honolulu if answer(Call::Whales).is_some() => LUNCH,
            Vancouver if answer(Call::Atlantic) == Some(true) => TUNE,
            London if self.seed.is_multiple_of(2) => CANAL,
            _ if self.high && (self.visited.len() + self.seed as usize).is_multiple_of(3) => CLOUD,
            _ if self.speed == 4 && self.visited.len() == 1 => FAST,
            _ => flight_note(self.target),
        }
    }
}

pub fn flight_note(target: City) -> &'static str {
    match target {
        Auckland => "We have crossed the date line, Santa. You can open your presents.",
        Wellington => "Wind from the west. The wrapping paper is making its own arrangements.",
        Sydney => "There goes our wake. Rather good for a vehicle without a propeller.",
        Tokyo => "I've checked our clearance. Even the hat will fit.",
        Manila => "The lanterns are out. For once I can put the chart away.",
        Istanbul => "Two continents, one stop. Delightfully economical.",
        Vienna => "I have a tune stuck in my head. High, low, middle.",
        London => "I do hope nobody asks me to explain a cracker joke.",
        NewYork => "The tree is below us. Steer clear of the star. It's bigger than it looks.",
        Montreal => "A snowplough on Christmas duty. I know the feeling.",
        Vancouver => "Nell says the smallest boat is in front. Quite right too.",
        Honolulu => "Lunch at the end of the world. You've earned it, Santa.",
        Nairobi => "Amina has put a chair out for us. I shall try not to hover above it.",
        CapeTown => "Table Mountain ahead. That cloud is a good deal wider than our tablecloth.",
        Rio => "Joana says to leave her the air between the balconies.",
        BuenosAires => "The river is wide enough to look like the sea. Port in sight, Santa.",
        Reykjavik => "You can fit a surprising number of books in a stocking. Paperbacks, chiefly.",
    }
}

pub fn fixed_lines() -> Vec<(String, String)> {
    let mut lines = [
        ("welcome", GREETING),
        ("bike", BIKE),
        ("returning", RETURN),
        ("again", AGAIN),
        ("north", NORTH),
        ("gate", GATE),
        ("crawl", CRAWL),
        ("fast", FAST),
        ("bell", BELL),
        ("lamp", LAMP),
        ("engine", ENGINE),
        ("map", MAP),
        ("label", LABEL),
        ("book", BOOK),
        ("cloud", CLOUD),
        ("lunch", LUNCH),
        ("home", HOME),
        ("againsea", AGAIN_SEA),
        ("canal", CANAL),
        ("tune", TUNE),
        ("ships", BIRD),
        ("wire", WIRE),
        ("twice", TWICE),
        ("once", ONCE),
        ("tiles", TILES),
        ("show", SHOW),
        ("loft", LOFT),
        ("bowl", BOWL),
        ("print", PRINT),
        ("strings", STRINGS),
        ("track", TRACK),
        ("rewind", REWIND),
    ]
    .map(|(name, text)| (name.to_owned(), text.to_owned()))
    .to_vec();
    use crate::crossing::Site::*;
    for (id, site) in [
        ("jetty", Lagoon),
        ("theatre", Theatre),
        ("windows", Windows),
        ("station", Station),
        ("studio", Studio),
    ] {
        lines.push((id.to_owned(), site.pilot().to_owned()));
    }
    lines.extend(
        WEATHER_CITIES
            .into_iter()
            .filter(|city| !city.southern_delivery())
            .map(|city| {
                (
                    format!("{city:?}").to_lowercase(),
                    flight_note(city).to_owned(),
                )
            }),
    );
    lines.extend(
        WEATHER_CITIES
            .into_iter()
            .filter(|city| !city.southern_delivery())
            .map(|city| {
                (
                    format!("visit-{city:?}").to_lowercase(),
                    city.again().pip.to_owned(),
                )
            }),
    );
    lines.extend(
        WEATHER_CITIES
            .into_iter()
            .filter(|city| !city.southern_delivery())
            .map(|city| {
                (
                    format!("city-{city:?}").to_lowercase(),
                    crate::adventure::Adventure::new(city)
                        .scene()
                        .pip
                        .to_owned(),
                )
            }),
    );
    use crate::adventure::{CHORUS, ECHO, LOBBY, PENCIL, QUAY};
    for (id, line) in [
        ("greywater", QUAY),
        ("lobby", LOBBY),
        ("echo", ECHO),
        ("pencil", PENCIL),
        ("chorus", CHORUS),
    ] {
        lines.push((id.to_owned(), line.to_owned()));
    }
    lines
}
