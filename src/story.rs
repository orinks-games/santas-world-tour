//! The text panel, braille and narration share one description of the scene.
use crate::radio::{Kit, Memory};
use crate::{line, Book, City, Control, Page, Ride, Run};
use hearken::Ctx;

use crate::{
    geography::{clock, date, HOME, ROAD_MINUTES},
    weather::Weather,
};
const GIFTS: [&str; 3] = ["A woollen scarf", "A brass bell", "A toy boat"];
const PLACES: [&str; 3] = [
    "On the kitchen table",
    "On Grandpa's spade",
    "On the garden gate",
];
const GIFT_HINTS: [&str; 3] = [
    "Maia says, Grandpa would be warm, but how would he know we were here?",
    "",
    "Maia says, He loves boats. Could we give him something he can hear from the beans?",
];
const PLACE_HINTS: [&str; 3] = [
    "Maia says, Nobody goes inside first. What moves when we come in?",
    "Maia says, He digs in the mornings. We come after tea. We need to ring it ourselves.",
    "",
];

impl Run {
    pub(crate) fn tasman_signal(&self) -> bool {
        self.page == Page::Flight
            && self.at == City::Auckland
            && self.target == City::Sydney
            && self.delivered.contains(&City::Auckland)
    }

    pub fn guarded_choice(&self) -> bool {
        matches!(
            self.page,
            Page::Pack | Page::Radio | Page::Route | Page::SantaMoment | Page::Promise | Page::Home
        ) || self.page == Page::Press && matches!(self.desk, Some(crate::desk::Desk::Credit(_)))
    }

    pub fn options(&self) -> Vec<&'static str> {
        match self.page {
            Page::SantaMoment | Page::Promise => self.santa_options().to_vec(),
            Page::Press => match self.desk {
                Some(crate::desk::Desk::Credit(lead)) => lead.options().to_vec(),
                _ => vec![],
            },
            Page::Runway if self.offered().is_some() => {
                vec!["Direct", self.offered().unwrap().name()]
            }
            Page::Encounter => self
                .chart
                .activity
                .as_ref()
                .unwrap()
                .options(&self.samples()),
            Page::Pack => Kit::CHOICES.to_vec(),
            Page::Home => self.invitation(),
            Page::Radio => self
                .call
                .map_or_else(Vec::new, |c| c.script().options.to_vec()),
            Page::DeliveryFinish => self.delivery_finish_choices().to_vec(),
            Page::Gift => GIFTS.to_vec(),
            Page::Place => PLACES.to_vec(),
            Page::Route => self.routes().iter().map(|c| c.name()).collect(),
            Page::Delivery if self.returning() => {
                self.round.job.as_ref().unwrap().options().to_vec()
            }
            Page::Delivery => self
                .at
                .task()
                .map_or_else(Vec::new, |task| task.options(self.work).to_vec()),
            _ => vec![],
        }
    }
    pub fn label(&self, ctx: &Ctx<Ride>, i: usize) -> String {
        match self.page {
            Page::Runway => self.preview(ctx, i),
            Page::Delivery if self.returning() => self.round.job.as_ref().unwrap().label(ctx, i),
            Page::Delivery => self.at.task().unwrap().label(ctx, self.work, i),
            Page::Route => {
                let to = self.routes()[i];
                let visit = line(
                    ctx,
                    "{city}, {country}, {km} kilometres.",
                    &[
                        ("city", ctx.tr(to.name())),
                        ("country", ctx.tr(to.country())),
                        ("km", self.at.km(to).to_string()),
                    ],
                );
                let visit = match to {
                    City::Nairobi => line(ctx, "{visit} Southern route.", &[("visit", visit)]),
                    City::Istanbul => line(ctx, "{visit} Northern route.", &[("visit", visit)]),
                    _ => visit,
                };
                if ctx.game.book.album.compass {
                    if matches!(to, City::Nairobi | City::Istanbul) {
                        return line(
                            ctx,
                            "{visit} Bearing {degrees} degrees.",
                            &[
                                ("visit", visit),
                                ("degrees", self.at.bearing(to).to_string()),
                            ],
                        );
                    }
                    line(ctx,"{visit} Bearing {degrees} degrees. {distance} kilometres to Honolulu by the shortest route.",&[
                        ("visit",visit),("degrees",self.at.bearing(to).to_string()),
                        ("distance",(self.at.km(to)+to.remaining()).to_string())
                    ])
                } else {
                    visit
                }
            }
            _ => ctx.tr(self.options()[i]),
        }
    }

    pub fn message(&self, ctx: &Ctx<Ride>) -> String {
        use Page::*;
        let text=match self.page {
            SantaMoment | SantaReply | Porch | Promise => return self.santa_message(ctx),
            Press=>return self.desk.unwrap().text(ctx),
            Pack=>"One clip left on the handlebars, Santa. Which extra shall we take for this trip?",
            Radio=>self.call.unwrap().script().words,
            Reply=>self.calls.last().unwrap().reply(),
            Encounter=>return self.chart.activity.as_ref().unwrap().prompt(ctx,self),
            Souvenir=>{
                let echo = *self.echoes.last().unwrap();
                if ctx.game.touring.is_some(){
                    return line(ctx,"{sound}. {story}",&[("sound",echo.name(ctx)),("story",ctx.tr(echo.story()))]);
                }
                return line(ctx,"{reply} In the journal. {sound}.", &[("reply",ctx.tr(echo.story())),("sound",echo.name(ctx))])
            }
            DeliveryFinish => return self.delivery_finish_text(ctx),
            Delivery if self.returning()=>return self.round.job.as_ref().unwrap().prompt(ctx,self.round.guide(),false),
            Delivery=>return self.at.task().unwrap().prompt(ctx,self.work),
            Route if self.at==City::Auckland && self.returning()=>"Maia buckles the cart into the side pannier. Who gets the first collection?",
            Route=>if self.at==City::Auckland { "Grandpa hugs the whole family at once. Maia slips you a spare bell. Where to first?" } else { "Where shall we go next, Santa?" },
            Thanks=>{
                let reply=self.round.stamp(self.at).map_or(self.at.place().solved,|s|s.scene());
                let extra=if self.returning(){None}else{self.callback()};
                let handoff = self.delivery_story.and_then(|story| story.outro(self.at));
                let envelope = (self.at == City::Honolulu && handoff.is_some()).then_some("Kai. One last thing came for you. Pip. Shall I read it? Santa. No, thank you. I know that handwriting.");
                return [Some(reply),handoff,envelope,extra,self.payoff().map(|e|e.payoff())].into_iter().flatten().map(|s|ctx.tr(s)).collect::<Vec<_>>().join(" ");
            }
            Home=>return [self.santa.callback().map(|words| ctx.tr(words)), Some(self.at_gate(ctx))].into_iter().flatten().collect::<Vec<_>>().join(" "),
            Parked=>"",
            Welcome|Bike=>self.opening(),
            Road if self.returning()=>self.at.again().road,
            Road=>self.at.place().road,
            Letter=>return self.letter(ctx,self.at),
            Gift|Place=>{
                let (question,hints) = if self.page==Gift { ("What would help Grandpa hear the family arrive?", GIFT_HINTS) } else { ("Where will you hang the brass bell?",PLACE_HINTS) };
                return self.hint.map_or_else(||ctx.tr(question),|i|line(ctx, "{clue} {question}", &[("clue",ctx.tr(hints[i])),("question",ctx.tr(question))]));
            }
            Reunion => return [
                Some("Maia runs up the path. The gate swings in. Grandpa drops his trowel. He's at the gate before she can call his name."),
                self.delivery_story.and_then(|story| story.outro(self.at)),
            ].into_iter().flatten().map(|s| ctx.tr(s)).collect::<Vec<_>>().join(" "),
            Runway=>{
                let brief = self.runway_brief(ctx);
                if self.quay_clearance() {
                    return [ctx.tr(crate::pip::CLEARANCE), brief].join(" ");
                }
                return brief;
            }
            Lift if self.visited.len()==1=>"The tyres leave the pavement. Silver runners unfold. The motor climbs a fifth. The waves shrink to stitches below.",
            Lift=>"The runners lock. Rooftops slip away.",
            Flight if self.awaiting_site()=>{
                let site=self.chart.via.unwrap();
                let mut news=line(ctx,"Bound for {site}. {invitation}. Then on to {city}.",&[
                    ("site",ctx.tr(site.name())),("invitation",ctx.tr(site.invitation())),("city",ctx.tr(self.target.name()))]);
                if let Some(story)=site.news(ctx) {
                    news.push(' ');
                    news.push_str(&ctx.tr(story));
                }
                return news
            }
            Flight if self.chart.passed=>return self.eta(ctx),
            Flight if self.fraction()>=0.5=>if self.high {"The clouds form a silver floor beneath the runners."} else {"Back on course. The lights ahead are getting closer."},
            Flight if self.at == City::NewYork && self.target == City::Montreal => "North along the Hudson. The valley narrows and the city lights give way to snow.",
            Flight=>self.target.airspace(self.at),
            Approach=>{
                let approach = ctx.tr(self.target.place().approach);
                if let Some(echo) = ctx.game.book.album.signal() {
                    return line(ctx,"{text} Landing lamp. {sound}.",&[("text",approach),("sound",echo.name(ctx))])
                }
                return approach;
            }
            Landing=>"The runners fold in. The wheels meet the ground and the bike rolls to a stop.",
            Postcard=>{
                let mut text=if self.returning(){
                    line(ctx,"{picture} Waiting for you. {title}.",&[
                        ("picture",ctx.tr(self.round.last(self.at).map_or(self.at.card(),|s|s.card()))),
                        ("title",ctx.tr(self.at.again().title))])
                }else{ctx.tr(self.at.card())};
                if let Some(reply)=self.reply(self.at){
                    text.push(' ');
                    text.push_str(&ctx.tr(reply.reply()));
                }
                return text;
            }
            End if self.chapter=>"Maia on the radio. Grandpa's gone back to his beans. He says now he can look down without missing anyone. Merry Christmas, Santa.",
            End if ctx.game.book.album.christmas.is_some()=>{
                let concert=ctx.game.book.album.christmas.unwrap();
                return line(ctx,"{story} {totals} Merry Christmas, Santa.",&[("story",concert.story(ctx)),("totals",self.totals(ctx))])
            },
            End=>return line(ctx,"{ending} {count} deliveries, {km} kilometres. Pip reporting. Every parcel accounted for, and a new axle on order. Merry Christmas, Santa.",&[
                ("ending",ctx.tr(self.last_page())),
                ("count",self.delivered.len().to_string()),("km",self.kilometres.to_string())
            ]),
        };
        ctx.tr(text)
    }

    pub(crate) fn runway_brief(&self, ctx: &Ctx<Ride>) -> String {
        if self.chapter {
            ctx.tr("Grandpa hugs the whole family at once. Maia slips you a spare bell.")
        } else {
            self.bulletin(ctx, self.target)
        }
    }
    pub fn local_text(&self, ctx: &Ctx<Ride>) -> String {
        if self.on_site() {
            return self.site_clock(ctx, self.chart.via.unwrap());
        }
        let city = self.location();
        let local = city.local(self.time());
        line(
            ctx,
            if !self.chapter
                && matches!(
                    self.page,
                    Page::Runway | Page::Flight | Page::Radio | Page::Reply
                )
            {
                "{city} time. {day} December, {time}. Sunrise {rise}."
            } else {
                "{day} December, {time}. Sunrise {rise}."
            },
            &[
                ("city", ctx.tr(city.name())),
                ("time", clock(local)),
                ("day", date(local).to_string()),
                ("rise", clock(city.sunlight().0)),
            ],
        )
    }

    pub(crate) fn totals(&self, ctx: &Ctx<Ride>) -> String {
        line(
            ctx,
            "{count} deliveries, {km} kilometres.",
            &[
                ("count", self.delivered.len().to_string()),
                ("km", self.kilometres.to_string()),
            ],
        )
    }
    pub fn status(&self, ctx: &Ctx<Ride>) -> String {
        let mut facts = vec![
            self.heading(ctx),
            self.local_text(ctx),
            self.instruction(ctx),
        ];
        if self.page == Page::End {
            facts.push(self.totals(ctx));
        }
        if self.moving() {
            facts.push(self.speed_text(ctx));
            if let Some(mark) = self.landmark() {
                facts.push(ctx.tr(mark.description()));
            }
        }
        if matches!(self.page, Page::Lift | Page::Landing) {
            if let Some(cue) = self.cue_caption() {
                facts.push(ctx.tr(cue));
            }
        }
        if self.page == Page::Press {
            facts.push(self.focus(ctx));
        } else if self.at_desk() {
            facts.push(self.message(ctx));
            facts.push(self.focus(ctx));
        } else if self.page == Page::Route {
            let city = self.routes()[self.cursor];
            facts.push(self.focus(ctx));
            facts.push(self.bulletin(ctx, city));
            facts.push(ctx.tr("An optional city adventure is available on approach."));
        } else if self.page == Page::Runway && !self.chapter {
            facts.push(self.bulletin(ctx, self.target));
            facts.push(self.focus(ctx));
        } else if self.on_site() || self.page == Page::DeliveryFinish {
            facts.push(self.message(ctx));
            facts.push(self.focus(ctx));
            if self.on_site() { facts.push(self.eta(ctx)); }
        } else {
            if self.page == Page::Flight {
                let km = (self.flight_km() as f64 * (1. - self.progress())).round() as i32;
                facts.push(self.eta(ctx));
                facts.push(line(
                    ctx,
                    "{km} kilometres to {city}.",
                    &[("km", km.to_string()), ("city", ctx.tr(self.target.name()))],
                ));
            }
            facts.push(Weather::describe(ctx, self.location()));
        }
        facts.join(" ")
    }

    pub fn objective(&self) -> &'static str {
        use Page::*;
        match self.page {
            SantaMoment | SantaReply => self.santa_title(),
            Porch => "A quiet stretch over the Pacific",
            Promise => "A promise to Maia",
            Press => self.desk.unwrap().heading(),
            Pack => "Choose one extra",
            Radio | Reply => self.call.unwrap().script().who,
            Encounter => self.chart.activity.as_ref().unwrap().title(),
            Souvenir => "A sound to take home",
            Parked => "At the title",
            Welcome => "Meet Pip",
            Bike => "Start the bike",
            Road | Delivery if self.returning() => self.at.again().title,
            Road => self.at.place().feature,
            Letter if self.returning() => "The next letter",
            Letter if self.at_letters() => "The first letter",
            Letter => "Open letter",
            Gift => "Choose a gift",
            Place => "Hang the bell",
            Reunion => "At the garden gate",
            Route => "Choose a destination",
            Delivery | DeliveryFinish => self.at.place().feature,
            Thanks => "Delivery complete",
            Runway => "Ready for takeoff",
            Lift => "Climbing",
            Flight => "In flight",
            Approach => "Clear to land",
            Landing => "Landing",
            Postcard if self.returning() => "Back in town",
            Postcard => "Postcard collected",
            Home => "Home for Christmas",
            End if self.chapter => "Chapter complete",
            End => "World tour complete",
        }
    }

    pub fn instruction(&self, ctx: &Ctx<Ride>) -> String {
        use Control::*;
        let format = match self.page {
            Page::SantaMoment | Page::Promise => "{left} and {right} choose. {enter} confirms. {read} replays.",
            Page::DeliveryFinish => "{left} and {right} choose. {enter} acts. {read} replays the request.",
            Page::SantaReply | Page::Porch => "{enter} continues. {read} replays.",
            Page::Press if !self.options().is_empty() => "{left} and {right} choose the story. {enter} confirms. {read} replays the call.",
            Page::Press => "{enter} continues. {read} replays.",
            Page::Letter if ctx.game.touring.is_some()=>"{enter} starts this replay. Escape returns without saving.",
            Page::Thanks if ctx.game.touring.is_some() && self.has_encore()=>"{enter} returns to the workshop. {fly} tries another version. {read} replays the scene.",
            Page::Thanks if ctx.game.touring.is_some()=>"{enter} returns to the workshop.",
            Page::Reunion if ctx.game.touring.is_some() && !self.chapter=>"{enter} returns to the workshop.",
            Page::Souvenir if ctx.game.touring.is_some()=>"{read} plays the sound. {enter} returns to the workshop.",
            Page::Letter if self.at_letters()=>"{left} or {right} switches letters. {enter} starts this one.",
            Page::Delivery if self.returning()=>"{left} and {right} choose. {enter} acts. {read} asks Pip. {journal} reads the letter.",
            Page::Thanks if self.has_encore()=>"{enter} continues. {fly} tries another version and keeps both pictures. {journal} opens the card. {read} replays the scene.",
            Page::Thanks if self.returning()=>"{read} replays the scene. {journal} shows the postcard. {enter} continues.",
            Page::Route => "{repeat} reviews. {enter} confirms. {left} or {right} moves.",
            Page::Pack | Page::Radio | Page::Gift | Page::Place | Page::Delivery => {
                "{left} and {right} change your choice. {enter} confirms."
            }
            Page::Runway if self.offered().is_some() => {
                "{left} and {right} compare direct and via {site}. {fly} takes off."
            }
            Page::Encounter => {
                "{left} and {right} choose. {enter} acts. {read} asks Pip. {fly} leaves the stop."
            }
            Page::Souvenir => "{read} plays the sound again. {enter} continues.",
            Page::Runway => "{fly} takes off.",
            Page::Approach if ctx.game.book.album.signal().is_some() => "{fly} lands. {read} replays your lamp.",
            Page::Approach => "{fly} lands.",
            Page::Landing => "{enter} skips the landing.",
            Page::Road | Page::Flight => {
                "{up} speeds up and {down} slows down. {enter} skips travel."
            }
            Page::Reunion if ctx.game.book.album.glass=>"{enter} skips the reunion.",
            Page::Lift if self.visited.len() > 1 || ctx.game.book.album.glass => "{enter} skips the climb.",
            Page::Reunion | Page::Lift => "",
            Page::Home=>"{left} and {right} choose. {read} previews. {enter} starts the song.",
            Page::End if !self.chapter && ctx.game.book.album.christmas.is_some()=>"{read} replays your song. {enter} returns to the title.",
            Page::End if ctx.game.touring.is_some() => "{enter} returns to the workshop.",
            Page::End if self.chapter => "{fly} starts the world tour here in Sydney. {enter} returns to the title.",
            Page::End => "{enter} returns to the title.",
            _ => "{enter} continues.",
        };
        let mut text = line(
            ctx,
            format,
            &[
                ("left", ctx.control_name(Previous)),
                ("right", ctx.control_name(Next)),
                ("enter", ctx.control_name(Choose)),
                ("fly", ctx.control_name(Fly)),
                ("read", ctx.control_name(Read)),
                ("journal", ctx.control_name(Journal)),
                (
                    "site",
                    self.offered()
                        .map_or_else(String::new, |s| ctx.tr(s.name())),
                ),
                ("up", ctx.control_name(Faster)),
                ("down", ctx.control_name(Slower)),
                ("repeat", ctx.control_name(Repeat)),
            ],
        );
        if self.guarded_choice() && self.page != Page::Route {
            text.push(' ');
            text.push_str(&line(
                ctx,
                "{repeat} reviews the highlighted choice so you can confirm it without moving.",
                &[("repeat", ctx.control_name(Repeat))],
            ));
        }
        if self.tasman_signal() {
            text.push(' ');
            text.push_str(&line(
                ctx,
                "Ring back anytime with {fly}.",
                &[("fly", ctx.control_name(Fly))],
            ));
        }
        if self.aurora && self.page == Page::Flight {
            let phrase = if self.high {
                " {key} returns to low flight."
            } else {
                " {key} climbs above the clouds."
            };
            text.push_str(&line(ctx, phrase, &[("key", ctx.control_name(Level))]));
        }
        if let Some(invitation) = self.invite(ctx) {
            text.push(' ');
            text.push_str(&invitation);
        }
        if let Some(side) = crate::adventure::SideStory::available(ctx) {
            text.push(' ');
            text.push_str(&side.invitation(ctx));
        }
        if let Some(ch) = text.get_mut(..1) {
            ch.make_ascii_uppercase();
        }
        text
    }

    pub fn speed_text(&self, ctx: &Ctx<Ride>) -> String {
        line(
            ctx,
            "Cruise {speed} of 5.",
            &[("speed", (self.speed + 1).to_string())],
        )
    }

    pub fn heading(&self, ctx: &Ctx<Ride>) -> String {
        if self.page == Page::Press {
            return line(
                ctx,
                "{city}. {call}",
                &[
                    ("city", ctx.tr(self.at.name())),
                    ("call", ctx.tr(self.objective())),
                ],
            );
        }
        if matches!(self.page, Page::Radio | Page::Reply) {
            return line(ctx, "{speaker}.", &[("speaker", ctx.tr(self.objective()))]);
        }
        if self.on_site() {
            return line(
                ctx,
                "{city}. {goal}.",
                &[
                    ("city", ctx.tr(self.chart.via.unwrap().name())),
                    ("goal", ctx.tr(self.objective())),
                ],
            );
        }
        if self.page == Page::Flight {
            return line(
                ctx,
                "{from} to {to}.",
                &[
                    ("from", ctx.tr(self.at.name())),
                    ("to", ctx.tr(self.target.name())),
                ],
            );
        }
        if self.page == Page::End && !self.chapter {
            if let Some(ending) = self.ending {
                return line(
                    ctx,
                    "{goal}. {name}.",
                    &[
                        ("goal", ctx.tr(self.objective())),
                        ("name", ctx.tr(ending.name())),
                    ],
                );
            }
        }
        let city = self.location();
        line(
            ctx,
            "{city}. {goal}.",
            &[
                ("city", ctx.tr(city.name())),
                ("goal", ctx.tr(self.objective())),
            ],
        )
    }

    pub fn focus(&self, ctx: &Ctx<Ride>) -> String {
        self.options()
            .get(self.cursor)
            .map_or_else(String::new, |_| {
                line(
                    ctx,
                    "{item}. {index} of {total}.",
                    &[
                        (
                            "item",
                            self.label(ctx, self.cursor)
                                .trim_end_matches('.')
                                .to_owned(),
                        ),
                        ("index", (self.cursor + 1).to_string()),
                        ("total", self.options().len().to_string()),
                    ],
                )
            })
    }
}

impl Book {
    fn departure(&mut self) -> Page {
        let r = &mut self.run;
        r.chart = Default::default();
        if r.chapter {
            r.target = City::Sydney;
            return Page::Runway;
        }
        match r.routes() {
            [] => {
                r.target = HOME;
                Page::Runway
            }
            [city] => {
                r.target = *city;
                Page::Runway
            }
            _ => Page::Route,
        }
    }
    pub fn advance(&mut self) {
        use Page::*;
        let r = &mut self.run;
        let next = match r.page {
            Welcome => Bike,
            Bike => r.contact(crate::desk::Desk::Brakes),
            Press => match r.answer() {
                Some(next) => next,
                None => self.departure(),
            },
            Pack => {
                r.kit = if r.cursor == 0 {
                    Kit::Tailwind
                } else {
                    Kit::Aerial
                };
                Road
            }
            Radio => {
                let m = Memory {
                    call: r.call.unwrap(),
                    second: r.cursor == 1,
                };
                r.calls.push(m);
                self.album.remember(m);
                Reply
            }
            Reply => {
                r.resume_at(0.5);
                r.call = None;
                return;
            }
            Encounter => {
                let sounds = r.samples();
                let found = r.chart.activity.as_mut().unwrap().choose(r.cursor, &sounds);
                r.cursor = 0;
                let Some(echo) = found else { return };
                r.echoes.push(echo);
                self.album.keep(echo);
                r.chart.activity = None;
                Souvenir
            }
            Souvenir => {
                r.leave_site();
                return;
            }
            Road => {
                r.utc += ROAD_MINUTES;
                Letter
            }
            Letter if r.returning() => {
                r.work = Default::default();
                r.round.job = Some(crate::season::Job::new(r.at));
                Delivery
            }
            Letter if r.at == City::Auckland => Gift,
            Letter => {
                r.work = Default::default();
                Delivery
            }
            Gift if r.cursor == 1 => Place,
            Place if r.cursor == 2 && r.has_delivery_finish() => DeliveryFinish,
            Place if r.cursor == 2 => {
                r.delivered.push(r.at);
                Reunion
            }
            Gift | Place => {
                r.hint = Some(r.cursor);
                return;
            }
            Delivery if r.returning() => {
                if !r.deliver_return() {
                    return;
                }
                Thanks
            }
            DeliveryFinish => {
                let Some(page) = r.finish_delivery() else {
                    return;
                };
                r.delivered.push(r.at);
                page
            }
            Delivery => {
                let task = r.at.task().unwrap();
                let old = r.work.step;
                if !task.choose(&mut r.work, r.cursor) {
                    if r.work.step != old {
                        r.cursor = 0;
                    }
                    return;
                }
                if r.has_delivery_finish() {
                    DeliveryFinish
                } else {
                    r.delivered.push(r.at);
                    Thanks
                }
            }
            Thanks if r.news().is_some() => r.contact(r.news().unwrap()),
            Reunion | Thanks => self.departure(),
            Route => {
                r.target = r.routes()[r.cursor];
                Runway
            }
            Runway => {
                r.chart.via = r.chosen_site();
                r.high = r.target == City::Reykjavik;
                Lift
            }
            Lift if !r.chapter
                && r.target == HOME
                && r.at == City::Honolulu
                && r.santa.promise.is_none() =>
            {
                Porch
            }
            Porch => Promise,
            Promise => {
                r.santa.promise = Some(r.cursor == 1);
                Flight
            }
            Lift => Flight,
            Flight => {
                if let Some(call) = r.next_call() {
                    r.call = Some(call);
                    r.change(Radio);
                    return;
                }
                if let Some(site) = r.chart.via.filter(|_| !r.chart.passed) {
                    r.chart.activity = Some(crate::crossing::Activity::new(site));
                    r.change(Encounter);
                    return;
                }
                r.kilometres += r.flight_km();
                r.utc += r.flight_minutes(r.target);
                Approach
            }
            Approach => Landing,
            Landing => {
                r.chart.via = None;
                r.chart.passed = false;
                r.at = r.target;
                r.visited.push(r.at);
                if r.at == HOME {
                    Home
                } else {
                    Postcard
                }
            }
            Postcard if r.at == City::Sydney && r.desk.is_some() => r.credit(),
            Postcard if !r.chapter && r.has_santa_moment() => {
                r.chart = Default::default();
                SantaMoment
            }
            SantaMoment => {
                r.santa.indulged = Some(r.cursor == 0);
                if r.at == City::Tokyo {
                    r.santa.tokyo = r.santa.indulged;
                }
                SantaReply
            }
            SantaReply => {
                r.santa.indulged = None;
                Road
            }
            Postcard if !r.chapter => {
                r.chart = Default::default();
                Road
            }
            Postcard | Home => {
                if r.page == Home {
                    self.album.christmas = Some(r.homecoming(r.cursor));
                }
                r.chart = Default::default();
                End
            }
            End => Parked,
            Parked => return,
        };
        self.run.change(next);
        match next {
            Thanks | Reunion => {
                self.mark_delivery();
                self.album.delivery(self.run.at);
                self.collect(self.run.at);
            }
            Postcard => self.collect(self.run.at),
            End => self.complete(),
            _ => {}
        }
    }
}
