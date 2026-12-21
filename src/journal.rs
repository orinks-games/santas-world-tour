use crate::{art, line, season::Stamp, City, Control, Page, Ride};
use hearken::{visuals::Scene, Ctx, InputEvent, Key, State};

struct Leaf {
    section: &'static str,
    name: String,
    text: String,
    picture: Option<City>,
    echo: Option<crate::crossing::Echo>,
    reply: Option<crate::adventure::Card>,
    press: Option<usize>,
}
#[derive(Default)]
pub struct Journal {
    index: usize,
    face: usize,
    leaves: Vec<Leaf>,
    playback: crate::audio::Playback,
    categories_from: Option<(usize, usize)>,
}

impl Journal {
    fn fill(&mut self, ctx: &Ctx<Ride>) {
        self.leaves.clear();
        let b = &ctx.game.book;
        let r = &b.run;
        let album = &b.album;
        let mut add = |section, name, text, picture| {
            self.leaves.push(Leaf {
                section,
                name,
                text,
                picture,
                echo: None,
                reply: None,
                press: None,
            })
        };
        add("Travel journal",ctx.tr("Collection summary"),line(ctx,"Postcards, {count} of {cities}. World tours, {tours}. Discoveries, {finds}. Endings, {endings} of 3.",&[
            ("count",b.cards.len().to_string()),("tours",album.tours.to_string()),
            ("cities",crate::geography::WEATHER_CITIES.len().to_string()),
            ("finds",(album.memories.len()+album.echoes.len()).to_string()),("endings",album.endings.len().to_string())
        ]),None);
        for &city in &b.cards {
            add(
                "Postcards", ctx.tr(city.name()),
                line(
                    ctx,
                    "{city}. {text}",
                    &[("city", ctx.tr(city.name())), ("text", ctx.tr(city.card()))],
                ),
                Some(city),
            );
        }
        if !r.visited.is_empty() {
            let mut log = line(
                ctx,
                "{cities}. {km} kilometres.",
                &[
                    (
                        "cities",
                        r.visited
                            .iter()
                            .map(|c| ctx.tr(c.name()))
                            .collect::<Vec<_>>()
                            .join(", "),
                    ),
                    ("km", r.kilometres.to_string()),
                ],
            );
            if !r.chapter
                && !matches!(r.page, Page::Welcome | Page::Pack | Page::Bike)
                && !(r.page == Page::Press && matches!(r.desk, Some(crate::desk::Desk::Brakes)))
            {
                log.push(' ');
                log.push_str(&ctx.tr(r.kit.description()));
            }
            if !r.echoes.is_empty() {
                let sites = r
                    .echoes
                    .iter()
                    .map(|e| ctx.tr(e.site().name()))
                    .collect::<Vec<_>>()
                    .join(", ");
                log.push(' ');
                log.push_str(&line(
                    ctx,
                    "Sounds collected at {sites}.",
                    &[("sites", sites)],
                ));
            }
            if r.visited.contains(&City::Nairobi) || r.target == City::Nairobi {
                log.push(' ');
                log.push_str(&ctx.tr("Southern route. The other branch is available on a later tour."));
            } else if r.visited.contains(&City::Istanbul) || r.target == City::Istanbul {
                log.push(' ');
                log.push_str(&ctx.tr("Northern route. The other branch is available on a later tour."));
            }
            add("Travel log", ctx.tr("This trip"), log, None);
        }
        let reading = matches!(
            r.page,
            Page::Letter | Page::Delivery | Page::DeliveryFinish | Page::Gift | Page::Place
        );
        for &city in &b.cards {
            if r.delivered.contains(&city) || (reading && city == r.at) {
                add(
                    "Letters", ctx.tr(city.name()),
                    line(
                        ctx,
                        "{city}. {letter}",
                        &[
                            ("city", ctx.tr(city.name())),
                            ("letter", r.letter(ctx, city)),
                        ],
                    ),
                    Some(city),
                );
            }
        }
        if reading && !b.cards.contains(&r.at) {
            add("Letters", ctx.tr(r.at.name()), r.letter(ctx, r.at), Some(r.at));
        }
        for m in &album.memories {
            add(
                "Radio discoveries", ctx.tr(m.name()),
                line(
                    ctx,
                    "{name}. {who}. {reply}",
                    &[
                        ("name", ctx.tr(m.name())),
                        ("who", ctx.tr(m.call.script().who)),
                        ("reply", ctx.tr(m.reply())),
                    ],
                ),
                None,
            );
        }
        for badge in &album.badges {
            add("Achievements", ctx.tr(badge.name()), ctx.tr(badge.name()), None);
        }
        for item in album.workshop() {
            add("Workshop", ctx.tr(item), ctx.tr(item), None);
        }
        for end in &album.endings {
            add(
                "Christmas stories", ctx.tr(end.name()),
                line(
                    ctx,
                    "{name}. {text}",
                    &[("name", ctx.tr(end.name())), ("text", ctx.tr(end.story()))],
                ),
                None,
            );
        }
        if let Some(desk) = r.desk {
            for (i, d) in desk.history().into_iter().enumerate() {
                if r.page == Page::Press {
                    self.index = self.leaves.len()
                }
                self.leaves.push(Leaf {
                    section: "Grandma's Parcel Desk",
                    name: ctx.tr(d.heading()),
                    text: [ctx.tr(d.heading()), d.text(ctx)].join(" "),
                    picture: None,
                    echo: None,
                    reply: None,
                    press: Some(i),
                })
            }
        }
        for &echo in &album.echoes {
            self.leaves.push(Leaf {
                section: "Sounds to take home",
                name: echo.name(ctx),
                text: line(
                    ctx,
                    "{site}. {sound}. {story}",
                    &[
                        ("site", ctx.tr(echo.site().name())),
                        ("sound", echo.name(ctx)),
                        ("story", ctx.tr(echo.story())),
                    ],
                ),
                picture: None,
                echo: Some(echo),
                reply: None,
                press: None,
            });
        }
        for &card in b.errands.cards.iter().chain(&b.errands.side_cards) {
            self.leaves.push(Leaf {
                section: if card.side().is_some() { "Side stories" } else { "City adventures" },
                name: format!("{}. {}", ctx.tr(card.city().name()), ctx.tr(card.name())),
                text: line(
                    ctx,
                    "{city}. {title}. {news} {v} plays this reply.",
                    &[
                        ("city", ctx.tr(card.city().name())),
                        ("title", ctx.tr(card.name())),
                        ("news", ctx.tr(card.reply())),
                        ("v", ctx.control_name(Control::Read)),
                    ],
                ),
                picture: None,
                echo: None,
                reply: Some(card),
                press: None,
            });
        }
        if r.at_receipt() {
            self.index = self
                .leaves
                .iter()
                .position(|p| p.section == "Postcards" && p.picture == Some(r.at))
                .unwrap_or(0);
            self.face = 1;
        } else if r.page == Page::Souvenir {
            self.index = self
                .leaves
                .iter()
                .position(|p| p.echo.as_ref() == r.echoes.last())
                .unwrap_or(0);
        } else if reading {
            self.index = self
                .leaves
                .iter()
                .position(|p| p.section == "Letters" && p.picture == Some(r.at))
                .unwrap_or(0);
        }
    }
    fn pictures(&self, ctx: &Ctx<Ride>) -> Vec<Stamp> {
        let page = &self.leaves[self.index];
        if page.section != "Postcards" {
            return Vec::new();
        }
        ctx.game
            .book
            .album
            .archive
            .iter()
            .flat_map(|a| a.stamps.iter().rev().copied())
            .filter(|s| Some(s.city()) == page.picture)
            .collect()
    }
    fn announce(&self, ctx: &mut Ctx<Ride>, intro: bool) {
        let lines = self.lines(ctx);
        ctx.say(lines[..if intro { 3 } else { 2 }].join(" "));
    }

    fn bounds(&self) -> (usize, usize) {
        let current = self.leaves[self.index].section;
        let start = self.leaves[..self.index].iter().rposition(|leaf| leaf.section != current).map_or(0, |i| i + 1);
        let end = self.leaves[self.index..].iter().position(|leaf| leaf.section != current).map_or(self.leaves.len(), |i| self.index + i);
        (start, end)
    }

    fn position(&self) -> (&'static str, usize) {
        (self.leaves[self.index].section, self.index - self.bounds().0)
    }

    fn restore(&mut self, (name, position): (&str, usize)) {
        if let Some(first) = self.leaves.iter().position(|leaf| leaf.section == name) {
            self.index = first;
            self.index += position.min(self.bounds().1 - first - 1);
        }
    }

    fn announce_title(&self, ctx: &mut Ctx<Ride>) {
        let lines = self.lines(ctx);
        let speech = if self.categories_from.is_some() {
            [lines[0].as_str(), lines[1].as_str()].join(" ")
        } else {
            [lines[0].as_str(), self.leaves[self.index].name.as_str()].join(" ")
        };
        ctx.say(speech);
    }
    fn section(&mut self, forward: bool) {
        let current = self.leaves[self.index].section;
        let n = self.leaves.len();
        for _ in 0..n {
            self.index = (self.index + if forward { 1 } else { n - 1 }) % n;
            if self.leaves[self.index].section != current {
                break;
            }
        }
        while self.index > 0
            && self.leaves[self.index - 1].section == self.leaves[self.index].section
        {
            self.index -= 1;
        }
    }
}
impl State<Ride> for Journal {
    fn name(&self) -> &'static str {
        "christmas_ride_journal"
    }
    fn enter(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.audio.pause_all();
        ctx.pause_event_speech();
        self.fill(ctx);
        if self.index == 0 {
            if let Some(position) = ctx.game.journal_position {
                self.restore(position);
            }
        }
        self.announce(ctx, true);
    }
    fn resume(&mut self, ctx: &mut Ctx<Ride>) {
        let (position, face) = (self.position(), self.face);
        self.fill(ctx);
        self.restore(position);
        self.face = face.min(if self.leaves[self.index].reply.is_some() { 1 } else { self.pictures(ctx).len() });
        self.announce(ctx, false);
    }
    fn exit(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.game.journal_position = Some(self.position());
        ctx.stop_commentary();
        self.playback.stop(&mut ctx.audio);
        ctx.audio.resume_all();
        ctx.resume_event_speech();
    }
    fn handle_input(&mut self, ctx: &mut Ctx<Ride>, event: &InputEvent) {
        if event.is_repeat() {
            return;
        }
        if self.leaves[self.index].press.is_some() && ctx.action_for(event).is_some() {
            ctx.stop_commentary();
        }
        let action = ctx.action_for(event);
        if let Some(from) = self.categories_from {
            match action {
                Some(Control::Next | Control::Slower) => self.section(true),
                Some(Control::Previous | Control::Faster) => self.section(false),
                Some(Control::Choose) => self.categories_from = None,
                Some(Control::Status) | None if event.pressed() == Some(Key::Escape) || action == Some(Control::Status) => {
                    (self.index, self.face) = from;
                    self.categories_from = None;
                }
                Some(Control::Repeat) => (),
                _ => return,
            }
            self.announce_title(ctx);
            return;
        }
        if event.pressed() == Some(Key::Escape) {
            ctx.pop();
            return;
        }
        let n = self.leaves.len();
        match action {
            Some(Control::Next) => self.index = (self.index + 1) % n,
            Some(Control::Previous) => self.index = (self.index + n - 1) % n,
            Some(Control::Faster) => self.section(false),
            Some(Control::Slower) => self.section(true),
            Some(Control::Status) => {
                self.playback.stop(&mut ctx.audio);
                self.categories_from = Some((self.index, self.face));
                self.index = self.bounds().0;
                self.face = 0;
                self.announce_title(ctx);
                return;
            }
            Some(Control::Choose | Control::Journal) => {
                ctx.pop();
                return;
            }
            Some(Control::Fly) => {
                self.playback.stop(&mut ctx.audio);
                ctx.push(crate::workshop::Workshop::from_journal());
                return;
            }
            Some(Control::Read) => {
                if let Some(i) = self.leaves[self.index].press {
                    if !crate::voices::parcel(ctx, Some(i)) {
                        self.announce(ctx, false)
                    }
                } else if let Some(card) = self.leaves[self.index].reply {
                    self.face = 1;
                    self.playback.reply(ctx, card);
                    ctx.say(ctx.tr(card.scene()));
                } else if let Some(echo) = self.leaves[self.index].echo {
                    self.playback.play(ctx, echo);
                    ctx.say(echo.name(ctx));
                } else {
                    let n = self.pictures(ctx).len();
                    if n > 0 {
                        self.face = (self.face + 1) % (n + 1);
                        if self.face == 0 {
                            self.playback.stop(&mut ctx.audio)
                        } else {
                            let stamp = self.pictures(ctx)[self.face - 1];
                            self.playback.receipt(ctx, stamp, 0.);
                        }
                        self.announce(ctx, false);
                    } else {
                        self.announce(ctx, false);
                    }
                }
                return;
            }
            Some(Control::Repeat) => {
                self.announce(ctx, false);
                return;
            }
            _ => return,
        }
        self.face = 0;
        self.playback.stop(&mut ctx.audio);
        self.announce_title(ctx);
    }
    fn lines(&self, ctx: &Ctx<Ride>) -> Vec<String> {
        let leaf = &self.leaves[self.index];
        let (start, end) = self.bounds();
        if self.categories_from.is_some() {
            return vec![ctx.tr("Journal categories"), line(ctx, "{category}. {count} entries.", &[
                ("category", ctx.tr(leaf.section)), ("count", (end - start).to_string()),
            ]), self.help(ctx)];
        }
        let pictures = self.pictures(ctx);
        let mut heading = line(
            ctx,
            "{section}. {page} of {pages}.",
            &[
                ("section", ctx.tr(leaf.section)),
                ("page", (self.index - start + 1).to_string()),
                ("pages", (end - start).to_string()),
            ],
        );
        let description = if self.face == 0 {
            leaf.text.clone()
        } else if let Some(reply) = leaf.reply {
            [leaf.text.clone(), ctx.tr(reply.scene())].join(" ")
        } else {
            let stamp = pictures[self.face - 1];
            line(
                ctx,
                "{city}. {text}",
                &[
                    ("city", ctx.tr(stamp.city().name())),
                    ("text", ctx.tr(stamp.card())),
                ],
            )
        };
        if !pictures.is_empty() {
            heading.push(' ');
            heading.push_str(&line(
                ctx,
                "Picture {index} of {total}. {v} turns this card.",
                &[
                    ("index", (self.face + 1).to_string()),
                    ("total", (pictures.len() + 1).to_string()),
                    ("v", ctx.control_name(Control::Read)),
                ],
            ));
        }
        vec![heading, description, self.help(ctx)]
    }
    fn help_pressed(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.stop_speech();
        ctx.say(self.help(ctx));
    }
    fn help(&self, ctx: &Ctx<Ride>) -> String {
        if self.categories_from.is_some() {
            return line(ctx, "{up} and {down} choose a category. {choose} opens it. Escape returns to the previous page.", &[
                ("up", ctx.control_name(Control::Faster)), ("down", ctx.control_name(Control::Slower)), ("choose", ctx.control_name(Control::Choose)),
            ]);
        }
        let intro = line(ctx, "{status} lists categories. {repeat} reads the full entry.", &[
            ("status", ctx.control_name(Control::Status)), ("repeat", ctx.control_name(Control::Repeat)),
        ]);
        format!("{} {}", intro, self.entry_help(ctx))
    }
    fn visuals(&self, ctx: &Ctx<Ride>) -> Scene {
        self.picture(ctx)
    }
}

impl Journal {
    fn entry_help(&self, ctx: &Ctx<Ride>) -> String {
        if self.leaves[self.index].press.is_some() {
            return line(ctx,"{v} replays this entry. {left} and {right} browse. {up} and {down} change sections. F2 stops playback. Escape closes the journal.",&[
                ("v",ctx.control_name(Control::Read)),("left",ctx.control_name(Control::Previous)),("right",ctx.control_name(Control::Next)),
                ("up",ctx.control_name(Control::Faster)),("down",ctx.control_name(Control::Slower))]);
        }
        if self.leaves[self.index].echo.is_some() {
            return line(ctx,"{v} replays this sound. {left} and {right} turn pages. {up} and {down} change sections. {fly} opens the workshop. Escape closes the journal.",&[
                ("v",ctx.control_name(Control::Read)),("left",ctx.control_name(Control::Previous)),
                ("right",ctx.control_name(Control::Next)),("up",ctx.control_name(Control::Faster)),("down",ctx.control_name(Control::Slower)),("fly",ctx.control_name(Control::Fly))]);
        }
        line(ctx,"{left} and {right} turn pages. {up} and {down} change sections. {fly} opens the workshop. Escape closes the journal.",&[
            ("left",ctx.control_name(Control::Previous)),("right",ctx.control_name(Control::Next)),
            ("up",ctx.control_name(Control::Faster)),("down",ctx.control_name(Control::Slower)),("fly",ctx.control_name(Control::Fly))])
    }
    fn picture(&self, ctx: &Ctx<Ride>) -> Scene {
        let mut lines = self.lines(ctx);
        // The renderer resets scroll when the focused row changes.
        lines[usize::from(self.categories_from.is_some())].insert_str(0, "> ");
        let mut s = Scene::from_lines(lines);
        if self.categories_from.is_some() {
            return s;
        }
        let leaf = &self.leaves[self.index];
        if let Some(d) = leaf
            .press
            .and_then(|i| ctx.game.book.run.desk?.history().get(i).copied())
        {
            art::press::draw(&mut s, d, 0);
        } else if let Some(card) = leaf.reply {
            art::reply(&mut s, card)
        } else if let Some(echo) = leaf.echo {
            art::stops::picture(&mut s, echo.site(), None, Some(echo), 0, &ctx.game.book.run);
        } else if let Some(city) = leaf.picture {
            let round = &ctx.game.book.run.round;
            if self.face > 0 {
                art::mail::card(&mut s, self.pictures(ctx)[self.face - 1]);
            } else if leaf.section == "Letters" && round.follow_up(city) {
                art::mail::letter(&mut s, city, round.guide());
            } else if leaf.section == "Letters" {
                art::letter(&mut s, city);
            } else {
                art::postcard(&mut s, city);
            }
        } else {
            art::title(&mut s);
        }
        s
    }
}
