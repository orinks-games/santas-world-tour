//! Optional errands occupy a single moment on approach. They have no access
//! to the weather service, itinerary, delivery stamps or radio decisions.
//! A short trail of accepted moves lets us validate and undo a puzzle without
//! serialising translated text, audio handles or a second copy of the tour.
mod atlantic;
pub(crate) use atlantic::trace;
mod desk;
mod greywater;
mod ledger;
mod screen;
pub(crate) use desk::Desk;
pub use ledger::Errands;
pub(crate) use screen::Outing;
mod pacific;
mod results;
mod side;
mod southern;
pub(crate) use side::SideStory;
pub use side::Extra;

use crate::City;
pub(crate) use greywater::{ECHO, LOBBY, PENCIL, QUAY};
pub(crate) use pacific::CHORUS;
pub use results::{Card, Model};
use serde::{Deserialize, Serialize};
use City::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub name: &'static str,
    pub obstacle: Option<&'static str>,
}

fn go(name: &'static str) -> Place {
    Place {
        name,
        obstacle: None,
    }
}
fn wait(name: &'static str, clue: &'static str) -> Place {
    Place {
        name,
        obstacle: Some(clue),
    }
}

/// A rig can be adjusted freely. Testing it points to one issue at a time.
#[derive(Clone, Copy, Debug)]
pub struct Dial {
    pub name: &'static str,
    pub settings: &'static [&'static str],
    right: u8,
    clue: &'static str,
}
fn dial(
    name: &'static str,
    settings: &'static [&'static str],
    right: u8,
    clue: &'static str,
) -> Dial {
    Dial {
        name,
        settings,
        right,
        clue,
    }
}

#[derive(Clone, Debug)]
pub enum Task {
    Choose(Vec<Place>),
    Map { across: u8, places: Vec<Place> },
    Rig(Vec<Dial>),
    Delivered(Card),
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub title: &'static str,
    pub story: &'static str,
    pub pip: &'static str,
    pub task: Task,
    start: u8,
}
fn choose(
    title: &'static str,
    story: &'static str,
    pip: &'static str,
    places: Vec<Place>,
) -> Scene {
    Scene {
        title,
        story,
        pip,
        task: Task::Choose(places),
        start: 0,
    }
}
fn rig(title: &'static str, story: &'static str, pip: &'static str, controls: Vec<Dial>) -> Scene {
    Scene {
        title,
        story,
        pip,
        task: Task::Rig(controls),
        start: 0,
    }
}
fn delivered(card: Card) -> Scene {
    Scene {
        title: card.name(),
        story: card.scene(),
        pip: "",
        task: Task::Delivered(card),
        start: 0,
    }
}

impl Scene {
    fn start_at(mut self, index: u8) -> Self {
        self.start = index;
        self
    }
    fn map(mut self, across: u8) -> Self {
        let Task::Choose(places) = self.task else {
            unreachable!()
        };
        assert!(across > 0 && places.len() % usize::from(across) == 0);
        self.task = Task::Map { across, places };
        self
    }
    pub fn count(&self) -> u8 {
        match &self.task {
            Task::Choose(p) | Task::Map { places: p, .. } => p.len() as u8,
            Task::Rig(r) => r.len() as u8,
            Task::Delivered(_) => 1,
        }
    }
    pub fn result(&self) -> Option<Card> {
        match self.task {
            Task::Delivered(c) => Some(c),
            _ => None,
        }
    }
    fn valid(&self, h: Hands) -> bool {
        h.at < self.count() && h.settings.iter().enumerate().all(|(i,&v)| {
            v==0 || matches!(&self.task,Task::Rig(d) if d.get(i).is_some_and(|a|usize::from(v)<a.settings.len()))
        })
    }
    fn objection(&self, h: Hands) -> Option<&'static str> {
        match &self.task {
            Task::Choose(p) | Task::Map { places: p, .. } => p[usize::from(h.at)].obstacle,
            Task::Rig(d) => d
                .iter()
                .enumerate()
                .find(|(i, d)| h.settings[*i] != d.right)
                .map(|(_, d)| d.clue),
            Task::Delivered(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Hands {
    at: u8,
    settings: [u8; 3],
}
#[derive(Clone, Copy, Debug)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Adventure {
    city: City,
    trail: Vec<Hands>,
    hands: Hands,
    tried: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    side: Option<SideStory>,
}

impl Adventure {
    pub fn new(city: City) -> Self {
        Self::start(city, None)
    }
    pub(super) fn side_story(side: SideStory) -> Self {
        Self::start(side.city(), Some(side))
    }
    fn start(city: City, side: Option<SideStory>) -> Self {
        let mut a = Self {
            city,
            trail: vec![],
            hands: Hands::default(),
            tried: false,
            side,
        };
        a.setup();
        a
    }
    pub fn city(&self) -> City {
        self.city
    }
    pub(crate) fn side(&self) -> Option<SideStory> {
        self.side
    }
    pub(super) fn restart(&self) -> Self {
        Self::start(self.city, self.side)
    }
    pub fn depth(&self) -> usize {
        self.trail.len()
    }
    pub fn choice(&self, i: usize) -> Option<u8> {
        self.trail.get(i).map(|h| h.at)
    }
    pub fn index(&self) -> usize {
        usize::from(self.hands.at)
    }
    pub fn setting(&self, i: usize) -> usize {
        usize::from(self.hands.settings[i])
    }
    pub fn scene(&self) -> Scene {
        let path: Vec<_> = self.trail.iter().map(|h| h.at).collect();
        self.script(&path)
    }
    fn script(&self, path: &[u8]) -> Scene {
        match self.side {
            Some(side) => side.script(path),
            None => script(self.city, path),
        }
    }
    pub fn feedback(&self) -> Option<&'static str> {
        if self.tried {
            self.scene().objection(self.hands)
        } else {
            None
        }
    }
    pub fn valid(&self) -> bool {
        if self.depth() > 12 || self.side.is_some_and(|side| side.city() != self.city) {
            return false;
        }
        let mut path = Vec::new();
        for &h in &self.trail {
            let s = self.script(&path);
            if s.result().is_some() || !s.valid(h) || s.objection(h).is_some() {
                return false;
            }
            path.push(h.at);
        }
        let s = self.script(&path);
        s.valid(self.hands) && (!self.tried || s.objection(self.hands).is_some())
    }
    fn setup(&mut self) {
        self.hands = Hands {
            at: self.scene().start,
            ..Hands::default()
        };
        self.tried = false;
    }
    /// Navigation wraps within the chosen row or column, never diagonally.
    pub fn steer(&mut self, direction: Direction) -> bool {
        use Direction::*;
        let s = self.scene();
        let up = matches!(direction, Up | Down);
        let forward = matches!(direction, Right | Down);
        let shift = |i: u8, n: u8, plus: bool| (i + if plus { 1 } else { n - 1 }) % n;
        let n = s.count();
        let h = &mut self.hands;
        let old = *h;
        match &s.task {
            Task::Map { across, .. } => {
                let width = *across;
                if up {
                    h.at = shift(h.at / width, n / width, forward) * width + h.at % width;
                } else {
                    h.at = h.at / width * width + shift(h.at % width, width, forward);
                }
            }
            Task::Rig(dials) if up => {
                let i = usize::from(h.at);
                let n = dials[i].settings.len() as u8;
                h.settings[i] = shift(h.settings[i], n, !forward);
            }
            _ if up || n <= 1 => return false,
            _ => h.at = shift(h.at, n, forward),
        }
        if old == *h {
            return false;
        }
        self.tried = false;
        true
    }
    /// A bad fit leaves the entire rig in the player's hands.
    pub fn act(&mut self) -> bool {
        let s = self.scene();
        if s.result().is_some() {
            return false;
        }
        self.tried = s.objection(self.hands).is_some();
        if self.tried {
            return false;
        }
        self.trail.push(self.hands);
        self.setup();
        true
    }
    pub fn undo(&mut self) -> bool {
        let Some(last) = self.trail.pop() else {
            return false;
        };
        self.hands = last;
        self.tried = false;
        true
    }
}

fn script(city: City, path: &[u8]) -> Scene {
    match city {
        Nairobi | CapeTown | Rio | BuenosAires => southern::script(city, path),
        Auckland => pacific::lunch(path),
        Wellington => pacific::kite(path),
        Sydney => pacific::singer(path),
        Tokyo => pacific::train(path),
        Manila => pacific::feast(path),
        Istanbul => atlantic::cats(path),
        Vienna => atlantic::snow(path),
        London => greywater::commission(path),
        Reykjavik => atlantic::shoes(path),
        NewYork => atlantic::lift(path),
        Montreal => atlantic::rink(path),
        Vancouver => pacific::boats(path),
        Honolulu => pacific::lei(path),
    }
}

impl City {
    pub fn adventure(self) -> &'static str {
        match self {
            Nairobi | CapeTown | Rio | BuenosAires => southern::outing(self).title,
            Auckland => "A table for the tide",
            Wellington => "The kite post",
            Sydney => "One singer short",
            Tokyo => "The last train",
            Manila => "The midnight table",
            Istanbul => "The cats of the arcade",
            Vienna => "Snow by the metre",
            London => "The Sound of Home",
            Reykjavik => "A row of shoes",
            NewYork => "The rooftop express",
            Montreal => "Ice calligraphy",
            Vancouver => "One more light",
            Honolulu => "The last bus home",
        }
    }
    pub fn errand(self) -> &'static str {
        match self {
            Nairobi | CapeTown | Rio | BuenosAires => southern::outing(self).invitation,
            Auckland => "Tow a Christmas picnic out to a working wharf.",
            Wellington => "Carry a kite letter up the Wellington wind.",
            Sydney => "A ferry left without the choir's last singer.",
            Tokyo => "Ride beside the last train with a mislaid parcel.",
            Manila => "Balance a feast for the night shift.",
            Istanbul => "Move two shop cats into winter quarters.",
            Vienna => "Make it snow inside a Christmas market stall.",
            London => "Deliver a working model of Greywater Quay to Wicket's games parlor.",
            Reykjavik => "Find a home for a very large Christmas shoe.",
            NewYork => "Run a rooftop lift for a party above Manhattan.",
            Montreal => "Draw a message on an outdoor rink with the runners.",
            Vancouver => "Find a family boat in the Christmas flotilla.",
            Honolulu => "Bring the last bus driver a lei from the whole line.",
        }
    }
}
