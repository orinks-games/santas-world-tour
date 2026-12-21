//! Five short shelves. Players can jump directly between collections,
//! ask for one lead at a time, or put the current trip aside for a replay.
mod guide;
mod replay;

use crate::{
    art,
    audio::Playback,
    book,
    crossing::{Echo, Site},
    line,
    play::Play,
    progress::{Badge, Lamp},
    season::Stamp,
    City, Control, Ride,
};
use guide::{trails, Trail, STOPS};
use hearken::{audio::{Bus, Start}, visuals::Scene, Ctx, InputEvent, Key, Sound, State, UiSound};

enum Item {
    Practice,
    Empty(&'static str),
    Path(Trail),
    Letter(City, Vec<Stamp>),
    Stop(Site),
    Sound(Echo),
    Reply(crate::adventure::Card),
    Home(crate::home::Christmas),
    Lamp(Lamp),
}
struct Shelf {
    title: &'static str,
    items: Vec<Item>,
    at: usize,
}
impl Shelf {
    fn new(title: &'static str, items: impl Iterator<Item = Item>, empty: &'static str) -> Self {
        let mut items: Vec<_> = items.collect();
        if items.is_empty() {
            items.push(Item::Empty(empty));
        }
        Self {
            title,
            items,
            at: 0,
        }
    }
    fn selected(&self) -> &Item {
        &self.items[self.at]
    }
}
#[derive(Default)]
pub(crate) struct Workshop {
    in_journal: bool,
    shelves: Vec<Shelf>,
    shelf: usize,
    page: usize,
    sound: Playback,
    music: Option<Sound>,
}

impl Workshop {
    pub fn from_journal() -> Self {
        Self {
            in_journal: true,
            ..Self::default()
        }
    }
    fn stock(&mut self, ctx: &Ctx<Ride>) {
        let book = &ctx.game.book;
        let album = &book.album;
        // Inferring old deliveries for display must not migrate a save.
        let mut copy = book.clone();
        let mail = copy.history();
        let items = mail.served.iter().copied().map(|c| {
            Item::Letter(
                c,
                mail.stamps
                    .iter()
                    .rev()
                    .copied()
                    .filter(|s| s.city() == c)
                    .collect(),
            )
        });
        let stops = STOPS
            .into_iter()
            .filter(|s| album.echoes.iter().any(|e| e.site() == *s))
            .map(Item::Stop);
        let mut lamp = Shelf::new(
            "Landing lamp",
            album
                .lamps()
                .into_iter()
                .filter(|_| album.badges.contains(&Badge::FirstBell))
                .map(Item::Lamp),
            "Help Maia at the garden gate to unlock a lamp for the bike.",
        );
        lamp.at = lamp
            .items
            .iter()
            .position(|i| matches!(i,Item::Lamp(l) if l==&album.lamp))
            .unwrap_or(0);
        self.shelves=vec![
            Shelf::new("Where next",trails(mail,album).into_iter().map(Item::Path),
                "Every letter, picture, stop, reply and Christmas story is here. Happy Christmas, Santa."),
            Shelf::new("Letter box",items,"Finish a delivery to play it here whenever you like."),
            Shelf::new("Return visits",stops,"Finish a stop along the way to revisit it here."),
            Shelf::new("Keepsakes",album.christmas.into_iter().map(Item::Home).chain(album.echoes.iter().copied().rev().map(Item::Sound)).chain(book.errands.cards.iter().rev().copied().map(Item::Reply)),
                "Bring a sound home from an optional stop to play it here."),
            lamp,
            Shelf::new("Practice", std::iter::once(Item::Practice), ""),
        ];
    }
    fn current(&self) -> &Shelf {
        &self.shelves[self.shelf]
    }
    fn item(&self) -> &Item {
        self.current().selected()
    }
    fn title(&self, ctx: &Ctx<Ride>) -> String {
        let shelf = self.current();
        line(
            ctx,
            "{section}. Shelf {index} of {total}.",
            &[
                ("section", ctx.tr(shelf.title)),
                ("index", (self.shelf + 1).to_string()),
                ("total", self.shelves.len().to_string()),
            ],
        )
    }
    fn label(&self, ctx: &Ctx<Ride>) -> String {
        let shelf = self.current();
        let name = match self.item() {
            Item::Practice => ctx.tr("Auckland to Sydney practice ride"),
            Item::Empty(text) => return ctx.tr(text),
            Item::Path(p) => ctx.tr(p.title),
            Item::Letter(c, backs) => {
                let title = if self.page == 0 {
                    ctx.tr("First letter")
                } else {
                    ctx.tr(c.again().title)
                };
                let mut text = line(
                    ctx,
                    "{city}. {title}.",
                    &[("city", ctx.tr(c.name())), ("title", title)],
                );
                if !backs.is_empty() {
                    text.push(' ');
                    text.push_str(&line(
                        ctx,
                        "{v} turns this card.",
                        &[("v", ctx.control_name(Control::Read))],
                    ));
                }
                text
            }
            Item::Stop(s) => ctx.tr(s.name()),
            Item::Sound(e) => e.name(ctx),
            Item::Reply(c) => ctx.tr(c.name()),
            Item::Home(night) => line(
                ctx,
                "Last Christmas. {name}",
                &[("name", ctx.tr(night.ending.name()))],
            ),
            Item::Lamp(l) => {
                let a = &ctx.game.book.album;
                let name = l
                    .sound(a)
                    .map_or_else(|| ctx.tr("Lamp off"), |e| e.name(ctx));
                if *l == a.lamp {
                    line(ctx, "{name}. Selected", &[("name", name)])
                } else {
                    name
                }
            }
        };
        line(
            ctx,
            "{item}. {index} of {total}.",
            &[
                ("item", name.trim_end_matches('.').to_string()),
                ("index", (shelf.at + 1).to_string()),
                ("total", shelf.items.len().to_string()),
            ],
        )
    }
    fn detail(&self, ctx: &Ctx<Ride>) -> String {
        match self.item(){
            Item::Practice => ctx.tr("Try the first delivery and flight. Your saved trip stays as it is."),
            Item::Path(p) if self.page>0=>{
                let lead=p.leads[self.page-1];
                line(ctx,"Lead {index} of {total}. {text}",&[
                    ("index",self.page.to_string()),("total",p.leads.len().to_string()),("text",lead.detail(ctx))])
            }
            Item::Path(_)=>line(ctx,"{enter} gives one travel tip at a time.",&[("enter",ctx.control_name(Control::Choose))]),
            Item::Letter(city,backs)=>if self.page==0{line(ctx,"{text}.",&[("text",ctx.tr(city.place().feature))])}else{ctx.tr(backs[self.page-1].card())},
            Item::Stop(s)=>line(ctx,"{text}.",&[("text",ctx.tr(s.invitation()))]),
            Item::Sound(e)=>ctx.tr(e.story()),
            Item::Reply(c)=>ctx.tr(c.scene()),
            Item::Home(night) if self.page==1=>night.story(ctx),
            Item::Home(night)=>night.caption(ctx),
            Item::Lamp(_)=>ctx.tr("The lamp lights and plays your signal when it's time to land. Collect sounds at stops to add signals."),
            Item::Empty(_)=>String::new(),
        }
    }
    fn instructions(&self, ctx: &Ctx<Ride>) -> String {
        let pattern = match self.item() {
            Item::Practice | Item::Letter(..) | Item::Stop(_) => {
                "{enter} replays for fun. Your trip and collection stay as they are."
            }
            Item::Sound(_) | Item::Reply(_) => "{enter} plays the sound.",
            Item::Home(_) => "{enter} plays your homecoming. {v} plays just the music and sounds.",
            Item::Lamp(_) => "{v} previews. {enter} fits your choice.",
            _ => return String::new(),
        };
        line(
            ctx,
            pattern,
            &[
                ("enter", ctx.control_name(Control::Choose)),
                ("v", ctx.control_name(Control::Read)),
            ],
        )
    }
    fn say(&self, ctx: &mut Ctx<Ride>, shelf: bool, intro: bool) {
        let mut words = vec![];
        if intro {
            words.push(ctx.tr("Santa's workshop."))
        }
        if shelf {
            words.push(self.title(ctx))
        }
        words.push(self.label(ctx));
        if shelf || matches!(self.item(), Item::Letter(..) | Item::Stop(_)) {
            words.push(self.detail(ctx))
        }
        if shelf {
            words.push(self.instructions(ctx))
        }
        if intro {
            if let Some(city) = ctx.game.book.errands.first_pending() {
                words.push(line(
                    ctx,
                    "Waiting in {city}. {title}.",
                    &[
                        ("city", ctx.tr(city.name())),
                        ("title", ctx.tr(city.adventure())),
                    ],
                ))
            }
            words.push(self.navigation(ctx))
        }
        words.retain(|word| !word.is_empty());
        ctx.say(words.join(" "));
    }
    fn navigation(&self, ctx: &Ctx<Ride>) -> String {
        line(
            ctx,
            "{fly} opens City adventures. Change shelves with {up} and {down}. Browse with {left} and {right}. Escape goes back.",
            &[
                ("fly",ctx.control_name(Control::Fly)),
                ("up", ctx.control_name(Control::Faster)),
                ("down", ctx.control_name(Control::Slower)),
                ("left", ctx.control_name(Control::Previous)),
                ("right", ctx.control_name(Control::Next)),
            ],
        )
    }
    fn use_item(&mut self, ctx: &mut Ctx<Ride>, read: bool) {
        if let Some(music) = self.music {
            if matches!(self.item(), Item::Sound(_) | Item::Reply(_) | Item::Lamp(_) | Item::Home(_))
                || matches!(self.item(), Item::Letter(_, stamps) if read && !stamps.is_empty())
            {
                ctx.audio.pause(music);
            }
        }
        match self.item() {
            Item::Practice if !read => {
                let mut practice = crate::Book::default();
                practice.start(true);
                Play::revisit(ctx, practice);
            }
            Item::Path(path) => {
                self.page = self.page % path.leads.len() + 1;
                ctx.say(self.detail(ctx))
            }
            Item::Letter(c, backs) if !read => {
                let face = self.page.checked_sub(1).map(|i| backs[i]);
                Play::revisit(ctx, replay::letter(*c, face))
            }
            Item::Letter(_, backs) if !backs.is_empty() => {
                let next = (self.page + 1) % (backs.len() + 1);
                if next > 0 {
                    self.sound.receipt(ctx, backs[next - 1], 0.)
                }
                self.page = next;
                self.say(ctx, false, false)
            }
            Item::Stop(s) if !read => {
                Play::revisit(ctx, replay::stop(*s, &ctx.game.book.album.echoes))
            }
            Item::Home(night) => {
                let night = *night;
                // A listener can ask for the music on its own even before
                // the reader has finished announcing the shelf.
                ctx.stop_speech();
                self.sound.christmas(ctx, night, false);
                self.page = usize::from(!read);
                if !read {
                    let text = night.story(ctx);
                    if !crate::voices::story::play(
                        ctx,
                        crate::voices::story::Moment::Home,
                        &text,
                        String::new(),
                    ) {
                        ctx.say(text)
                    }
                }
            }
            Item::Reply(c) => {
                let c = *c;
                self.sound.reply(ctx, c);
                let text = ctx.tr(c.scene());
                if !crate::voices::story::play(
                    ctx,
                    crate::voices::story::Moment::Adventure,
                    &text,
                    String::new(),
                ) {
                    ctx.say(text);
                }
            }
            Item::Sound(e) => {
                let e = *e;
                self.sound.play(ctx, e);
                ctx.say(line(
                    ctx,
                    "{sound}. {story}",
                    &[("sound", e.name(ctx)), ("story", ctx.tr(e.story()))],
                ));
            }
            Item::Lamp(l) => {
                let l = *l;
                if !read {
                    ctx.game.book.album.lamp = l;
                    book::save(ctx);
                    ctx.play_ui(UiSound::Move);
                }
                if let Some(e) = l.sound(&ctx.game.book.album) {
                    self.sound.play(ctx, e)
                }
                ctx.say(self.label(ctx));
                if !read && ctx.game.save_failed {
                    ctx.say_queued("Saving unavailable.")
                }
            }
            _ => self.say(ctx, false, false),
        }
    }
}

impl State<Ride> for Workshop {
    fn name(&self) -> &'static str {
        "christmas_ride_workshop"
    }
    fn enter(&mut self, ctx: &mut Ctx<Ride>) {
        if !self.in_journal {
            ctx.audio.pause_all();
            ctx.pause_event_speech();
        }
        self.stock(ctx);
        self.music = Some(ctx.audio.start_with(
            crate::audio::music::PARCELS.0, Bus::MUSIC,
            Start { volume: 0.17, looping: true, ..Start::ONCE },
        ));
        self.say(ctx, true, true)
    }
    fn cover(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.stop_commentary();
        if let Some(music) = self.music {
            ctx.audio.pause(music);
        }
    }
    fn resume(&mut self, ctx: &mut Ctx<Ride>) {
        if let Some(music) = self.music {
            ctx.audio.resume(music);
        }
        let pages: Vec<_> = self.shelves.iter().map(|s| s.at).collect();
        self.stock(ctx);
        for (s, p) in self.shelves.iter_mut().zip(pages) {
            s.at = p.min(s.items.len() - 1)
        }
        self.say(ctx, true, false)
    }
    fn exit(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.stop_commentary();
        self.sound.stop(&mut ctx.audio);
        if let Some(music) = self.music.take() {
            ctx.audio.stop(music, 160);
        }
        if !self.in_journal {
            ctx.audio.resume_all();
            ctx.resume_event_speech();
        }
    }
    fn handle_input(&mut self, ctx: &mut Ctx<Ride>, event: &InputEvent) {
        use Control::*;
        if event.is_repeat() {
            return;
        }
        if event.pressed() == Some(Key::Escape) {
            ctx.pop();
            return;
        }
        let Some(action) = ctx.action_for(event) else {
            return;
        };
        self.sound.stop(&mut ctx.audio);
        if let Some(music) = self.music {
            if matches!(action, Faster | Slower | Next | Previous) {
                ctx.audio.resume(music);
            }
        }
        match action {
            Faster | Slower => {
                let n = self.shelves.len();
                self.shelf = (self.shelf + if action == Faster { n - 1 } else { 1 }) % n;
            }
            Next | Previous => {
                let s = &mut self.shelves[self.shelf];
                let n = s.items.len();
                s.at = (s.at + if action == Previous { n - 1 } else { 1 }) % n;
            }
            Choose | Read => return self.use_item(ctx, action == Read),
            Fly => return crate::adventure::Desk::open(ctx),
            Journal => return ctx.pop(),
            Repeat | Status => return self.say(ctx, true, false),
            _ => return,
        }
        self.page = 0;
        ctx.play_ui(UiSound::Move);
        self.say(ctx, matches!(action, Faster | Slower), false);
    }
    fn help(&self, ctx: &Ctx<Ride>) -> String {
        [
            self.instructions(ctx),
            self.navigation(ctx),
            ctx.tr("Find travel tips, letters, return visits, keepsakes, the landing lamp and a practice ride."),
        ]
        .join(" ")
    }
    fn lines(&self, ctx: &Ctx<Ride>) -> Vec<String> {
        [
            ctx.tr("Santa's workshop"),
            self.title(ctx),
            format!("> {}", self.label(ctx)),
            self.detail(ctx),
            self.instructions(ctx),
            self.navigation(ctx),
        ]
        .into_iter()
        .filter(|t| !t.is_empty())
        .collect()
    }
    fn visuals(&self, ctx: &Ctx<Ride>) -> Scene {
        let mut s = Scene::from_lines(self.lines(ctx));
        match self.item() {
            Item::Letter(_, backs) if self.page > 0 => {
                art::mail::card(&mut s, backs[self.page - 1])
            }
            Item::Letter(c, _) => art::letter(&mut s, *c),
            Item::Sound(e) => {
                art::stops::picture(&mut s, e.site(), None, Some(*e), 0, &ctx.game.book.run)
            }
            Item::Stop(site) => {
                art::stops::picture(&mut s, *site, None, None, 0, &ctx.game.book.run)
            }
            Item::Home(night) => art::homecoming(&mut s, *night, true),
            Item::Reply(c) => art::reply(&mut s, *c),
            Item::Lamp(l) => art::workshop(&mut s, 4, l.sound(&ctx.game.book.album)),
            _ => art::workshop(&mut s, self.shelf, ctx.game.book.album.signal()),
        };
        s
    }
}
