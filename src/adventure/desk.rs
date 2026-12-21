//! A direct way back to every city, even after a trip on an older build.
//! No new gate on the existing route or requirement to own other games.
use super::{Card, Outing};
use crate::{art, audio::Playback, line, City, Control, Ride};
use hearken::{visuals::Scene, Ctx, InputEvent, Key, State, UiSound};
use City::*;

const ORDER: [City; 17] = [
    Auckland,
    Wellington,
    Sydney,
    Tokyo,
    Manila,
    Istanbul,
    Vienna,
    London,
    Reykjavik,
    NewYork,
    Montreal,
    Vancouver,
    Honolulu,
    Nairobi,
    CapeTown,
    Rio,
    BuenosAires,
];
const GROUPS: [usize; 6] = [0, 3, 5, 9, 13, 15];
pub(crate) struct Desk {
    at: usize,
    sound: Playback,
    playing: Option<Card>,
}
impl Desk {
    pub fn open(ctx: &mut Ctx<Ride>) {
        let book = &ctx.game.book;
        let city = book
            .errands
            .first_pending()
            .or_else(|| book.run.offer())
            .unwrap_or(Auckland);
        let at = ORDER.iter().position(|c| *c == city).unwrap();
        ctx.push(Self {
            at,
            sound: Playback::default(),
            playing: None,
        });
    }
    fn nameplate(&self, ctx: &Ctx<Ride>) -> String {
        let c = ORDER[self.at];
        line(
            ctx,
            "{city}. {title}. {index} of {total}.",
            &[
                ("city", ctx.tr(c.name())),
                ("title", ctx.tr(c.adventure())),
                ("index", (self.at + 1).to_string()),
                ("total", ORDER.len().to_string()),
            ],
        )
    }
    fn detail(&self, ctx: &Ctx<Ride>) -> String {
        if let Some(card) = self.playing {
            return ctx.tr(card.scene());
        }
        let c = ORDER[self.at];
        let e = &ctx.game.book.errands;
        let action = if e.pending(c).is_some() {
            "{enter} resumes."
        } else if e.played(c) {
            "{enter} plays again."
        } else {
            "{enter} starts."
        };
        let mut t = vec![
            ctx.tr(c.errand()),
            line(ctx, action, &[("enter", ctx.control_name(Control::Choose))]),
        ];
        if e.played(c) {
            t.push(line(
                ctx,
                "{v} plays a reply.",
                &[("v", ctx.control_name(Control::Read))],
            ))
        }
        t.push(ctx.tr("The workshop shares your puzzle progress and keeps the collectible. Finish on approach to carry the city's reply into your trip."));
        t.join(" ")
    }
    fn say(&self, ctx: &mut Ctx<Ride>, intro: bool) {
        let mut bits = vec![];
        if intro {
            bits.push(ctx.tr("City adventures. Your tour can wait."))
        }
        bits.push(self.nameplate(ctx));
        bits.push(self.detail(ctx));
        if intro {
            bits.push(self.help(ctx))
        }
        ctx.say(bits.join(" "))
    }
}
impl State<Ride> for Desk {
    fn name(&self) -> &'static str {
        "christmas_ride_cities"
    }
    fn phase(&self) -> Option<&'static str> {
        Some("cities")
    }
    fn enter(&mut self, ctx: &mut Ctx<Ride>) {
        self.say(ctx, true)
    }
    fn exit(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.stop_speech();
        self.sound.stop(&mut ctx.audio)
    }
    fn resume(&mut self, ctx: &mut Ctx<Ride>) {
        self.say(ctx, false)
    }
    fn handle_input(&mut self, ctx: &mut Ctx<Ride>, event: &InputEvent) {
        use Control::*;
        if event.is_repeat() {
            return;
        }
        if event.pressed() == Some(Key::Escape) {
            return ctx.pop();
        }
        let Some(a) = ctx.action_for(event) else {
            return;
        };
        ctx.stop_speech();
        let city = ORDER[self.at];
        let group = GROUPS.iter().rposition(|i| *i <= self.at).unwrap();
        match a {
            Next => self.at = (self.at + 1) % ORDER.len(),
            Previous => self.at = (self.at + ORDER.len() - 1) % ORDER.len(),
            Faster => self.at = GROUPS[(group + GROUPS.len() - 1) % GROUPS.len()],
            Slower => self.at = GROUPS[(group + 1) % GROUPS.len()],
            Fly | Journal => return ctx.pop(),
            Repeat | Status => return self.say(ctx, true),
            Read => {
                let cards = &ctx.game.book.errands.cards;
                let mut choices = cards
                    .iter()
                    .rev()
                    .filter(|c| c.city() == city)
                    .copied()
                    .cycle();
                if let Some(old) = self.playing {
                    choices.find(|c| *c == old);
                }
                if let Some(card) = choices.next() {
                    self.playing = Some(card);
                    self.sound.reply(ctx, card);
                    let text = ctx.tr(card.scene());
                    if !crate::voices::story::play(
                        ctx,
                        crate::voices::story::Moment::Adventure,
                        &text,
                        String::new(),
                    ) {
                        ctx.say(text);
                    }
                } else {
                    ctx.say(ctx.tr(city.errand()))
                }
                return;
            }
            Choose => {
                self.playing = None;
                self.sound.stop(&mut ctx.audio);
                return Outing::open(ctx, city, false);
            }
            _ => return,
        }
        self.playing = None;
        self.sound.stop(&mut ctx.audio);
        ctx.play_ui(UiSound::Move);
        self.say(ctx, false)
    }
    fn help(&self, ctx: &Ctx<Ride>) -> String {
        line(ctx,"{left} and {right} browse cities. {up} and {down} jump between regions. Escape returns to the shelves.",&[
            ("left",ctx.control_name(Control::Previous)),("right",ctx.control_name(Control::Next)),
            ("up",ctx.control_name(Control::Faster)),("down",ctx.control_name(Control::Slower))])
    }
    fn lines(&self, ctx: &Ctx<Ride>) -> Vec<String> {
        vec![
            ctx.tr("City adventures"),
            format!("> {}", self.nameplate(ctx)),
            self.detail(ctx),
            self.help(ctx),
        ]
    }
    fn visuals(&self, ctx: &Ctx<Ride>) -> Scene {
        let mut s = Scene::from_lines(self.lines(ctx));
        if let Some(card) = self.playing {
            art::reply(&mut s, card)
        } else {
            art::outing(&mut s, &super::Adventure::new(ORDER[self.at]), 0.)
        }
        s
    }
}
