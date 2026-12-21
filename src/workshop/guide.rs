//! Directions lead to a decision, never to its result. The desk always
//! gives priority to missed stories over alternate versions of one story.
use crate::{
    crossing::Site,
    geography::WEATHER_CITIES,
    line,
    progress::{Album, Ending},
    radio::Call,
    season::Archive,
    City, Ctx, Ride,
};
use City::*;

pub(super) const STOPS: [Site; 6] = [
    Site::Lagoon,
    Site::Theatre,
    Site::Windows,
    Site::Station,
    Site::Studio,
    Site::Polar,
];

fn route(city: City) -> &'static str {
    match city {
        Auckland => "Choose New game at the title.",
        Wellington => "Take the Wellington route from Auckland.",
        Sydney => "Continue from the chapter or fly to Sydney on the world tour.",
        Tokyo => "From Sydney fly to Tokyo.",
        Manila => "Choose Manila in Sydney or Tokyo.",
        Istanbul => "Choose the northern route from Tokyo or Manila.",
        Nairobi => "Choose the southern route from Tokyo or Manila.",
        CapeTown => "Leave Nairobi for Cape Town.",
        Rio => "Cross the South Atlantic from Cape Town.",
        BuenosAires => "Follow the coast from Rio de Janeiro.",
        Vienna => "Choose Vienna on leaving Istanbul.",
        London => "Both routes from Istanbul lead to London.",
        Reykjavik => "Finish a world tour, then look for Reykjavík in London.",
        NewYork => "Choose New York in London or Reykjavík.",
        Montreal => "Take the Montréal route before Vancouver.",
        Vancouver => "Both North American routes visit Vancouver.",
        Honolulu => "Fly on from Vancouver or Buenos Aires to Honolulu.",
    }
}
fn crossing(site: Site) -> &'static str {
    match site {
        Site::Lagoon => "On a world tour, compare the plans just before takeoff for Sydney.",
        Site::Theatre => "Compare the plans just before takeoff for Istanbul.",
        Site::Windows => "After your first tour, compare the plans for the flight to Reykjavík.",
        Site::Station => "Look at the plans for a flight across the Atlantic to North America.",
        Site::Polar => "Compare the plans at Buenos Aires before leaving for Honolulu.",
        Site::Studio => "Compare the plans in Vancouver before flying to Honolulu.",
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Lead {
    First(City),
    Second(City),
    Picture(City),
    Stop(Site),
    Radio(Call),
    Ending(Ending),
}

impl Lead {
    pub fn detail(self, ctx: &Ctx<Ride>) -> String {
        let caption = |place: &str, hint: &str| {
            line(
                ctx,
                "{name}. {text}",
                &[("name", ctx.tr(place)), ("text", ctx.tr(hint))],
            )
        };
        match self {
            Self::First(c) => caption(c.name(), route(c)),
            Self::Second(c) => line(
                ctx,
                "{city}. On a later tour, accept the next letter. {text}",
                &[("city", ctx.tr(c.name())), ("text", ctx.tr(route(c)))],
            ),
            Self::Picture(c) => caption(
                c.name(),
                if matches!(c, Vienna | Vancouver) {
                    "Send a different postmark from Auckland on a tour. The first letter also has its own mark."
                } else {
                    "At the second thank-you, try another version before you leave."
                },
            ),
            Self::Stop(s) => caption(s.name(), crossing(s)),
            Self::Radio(call) => {
                let script = call.script();
                let hint=match call {
                    Call::Beacon=>"Start in Auckland on a world tour and listen on the way to Sydney.",
                    Call::Tracker=>"Listen for a tracking call after Sydney.",
                    Call::Garden=>"Pack the long wire aerial and listen on the way to Istanbul.",
                    Call::SouthernGarden=>"Pack the long wire aerial and choose Nairobi. Maia calls as you cross toward Kenya.",
                    Call::Toymaker=>"Listen after leaving Istanbul.",
                    Call::Atlantic=>"Listen on the flight across the North Atlantic.",
                    Call::Whales|Call::Kite=>"On the Vancouver to Honolulu flight, Kai alternates between two calls on successive trips.",
                    Call::Aurora=>"Listen on the way to Reykjavík after your first world tour.",
                };
                let mut text = caption(script.who, hint);
                if let Some(heard) = ctx.game.book.album.memories.iter().find(|m| m.call == call) {
                    text.push(' ');
                    text.push_str(&line(
                        ctx,
                        "Try the other reply. You have heard {name}.",
                        &[("name", ctx.tr(heard.name()))],
                    ));
                }
                text
            }
            Self::Ending(e) => ctx.tr(match e {
                Ending::Maker => {
                    "Hear Maia's private broadcast before Vienna, or help her plan a repair bench on the way to Nairobi."
                }
                Ending::Keeper => {
                    "Travel with the ribbon. A ship on the Atlantic would love some music."
                }
                Ending::Choir => {
                    "Finish a southern tour with the ribbon or tell Maia you'd like the neighbours to ring. On the northern route, try the ribbon and send the garden bell across the Atlantic."
                }
            }),
        }
    }
}

pub(super) struct Trail {
    pub title: &'static str,
    pub leads: Vec<Lead>,
}
pub(super) fn trails(a: &Archive, album: &Album) -> Vec<Trail> {
    let mut paths = Vec::new();
    let mut add = |title, leads: Vec<Lead>| {
        if !leads.is_empty() {
            paths.push(Trail { title, leads });
        }
    };
    add(
        "First deliveries",
        WEATHER_CITIES
            .into_iter()
            .filter(|c| !a.served.contains(c))
            .map(Lead::First)
            .collect(),
    );
    add(
        "Second letters",
        a.served
            .iter()
            .copied()
            .filter(|c| a.latest(*c).is_none())
            .map(Lead::Second)
            .collect(),
    );
    add(
        "More pictures",
        a.served
            .iter()
            .copied()
            .filter(|c| {
                let n = a.stamps.iter().filter(|s| s.city() == *c).count();
                let total = match c {
                    Auckland | Wellington | Manila | London | Montreal | Honolulu | Reykjavik => 2,
                    Vienna | Vancouver => 3,
                    _ => 1,
                };
                n > 0 && n < total
            })
            .map(Lead::Picture)
            .collect(),
    );
    let count = |s: Site| album.echoes.iter().filter(|e| e.site() == s).count();
    add(
        "Stops to finish",
        STOPS
            .into_iter()
            .filter(|s| count(*s) == 0)
            .map(Lead::Stop)
            .collect(),
    );
    add(
        "Other stop sounds",
        STOPS
            .into_iter()
            .filter(|s| *s != Site::Studio && count(*s) == 1)
            .map(Lead::Stop)
            .collect(),
    );
    use Call::*;
    add(
        "Radio discoveries",
        [
            Beacon, Tracker, Garden, Toymaker, Atlantic, Whales, Kite, Aurora, SouthernGarden,
        ]
        .into_iter()
        .filter(|c| album.memories.iter().filter(|m| m.call == *c).count() < 2)
        .map(Lead::Radio)
        .collect(),
    );
    add(
        "Christmas endings",
        [Ending::Choir, Ending::Keeper, Ending::Maker]
            .into_iter()
            .filter(|e| !album.endings.contains(e))
            .map(Lead::Ending)
            .collect(),
    );
    paths
}
