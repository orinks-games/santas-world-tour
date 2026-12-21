use crate::{art, audio::Mix, book, line, session, Control, Page, Ride};
use hearken::{visuals::Scene, Ctx, InputEvent, Key, Phases, State, TouchMode, UiSound};

pub struct Play {
    phases: Phases<Page>,
    mix: Mix,
    checkpoint: f64,
    requested_note: Option<&'static str>,
    reading_on_the_move: bool,
    choice_ready: bool,
}

impl Play {
    pub fn from_book(ctx: &Ctx<Ride>) -> Self {
        Self {
            phases: Phases::new(ctx.game.book.run.page),
            mix: Mix::default(),
            checkpoint: 0.,
            requested_note: None,
            reading_on_the_move: false,
            choice_ready: false,
        }
    }

    pub(crate) fn revisit(ctx: &mut Ctx<Ride>, scene: crate::Book) {
        if ctx.game.touring.is_some() {
            return;
        }
        ctx.game.touring = Some(std::mem::replace(&mut ctx.game.book, scene));
        ctx.push(Self::from_book(ctx));
    }

    fn announce(&self, ctx: &mut Ctx<Ride>, queued: bool) {
        let r = &ctx.game.book.run;
        let text = [
            r.heading(ctx),
            r.message(ctx),
            crate::voices::exchanges::caption(ctx).unwrap_or_default(),
            r.focus(ctx),
            r.instruction(ctx),
            book::save_status(ctx).unwrap_or_default(),
        ];
        let text = text
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        if queued {
            ctx.say_queued(text);
        } else {
            ctx.say(text);
        }
    }

    fn advance(&mut self, ctx: &mut Ctx<Ride>, automatic: bool, leave: bool) {
        self.choice_ready = false;
        if automatic {
            // A timed arrival mustn't interrupt a reader's status or help.
            // Cancel only optional speech, including unfinished synthesis.
            ctx.pause_event_speech();
            ctx.resume_event_speech();
        }
        let badges = ctx.game.book.album.badges.len();
        let finds = ctx.game.book.album.memories.len();
        let glass = ctx.game.book.album.glass;
        let runners = ctx.game.book.album.runners;
        Mix::interact(ctx);
        let run = &ctx.game.book.run;
        let handling = run.at_desk();
        let pressed = run.cursor;
        let action = run
            .chart
            .activity
            .as_ref()
            .map(|activity| activity.sound(run.cursor, &run.samples()));
        let sounds = ctx.game.book.album.echoes.len();
        if leave && run.page == Page::End && run.chapter {
            ctx.game.book.onward();
        } else if leave && ctx.game.book.run.has_encore() {
            ctx.game.book.run.encore();
        } else if leave && ctx.game.book.run.page == Page::Encounter {
            ctx.game.book.run.leave_site();
        } else {
            ctx.game.book.advance();
        }
        crate::crossing::Chart::prepare(ctx);
        let page = ctx.game.book.run.page;
        if page == Page::Parked {
            session::title(ctx);
            return;
        }
        if page == Page::Lift {
            self.requested_note = None;
        }
        let changed = self.phases.set(ctx, page);
        if changed {
            self.mix.enter(ctx);
            if ctx.game.touring.is_none() && ctx.game.book.album.memories.len() > finds {
                self.mix.discovery(ctx);
            } else if ctx.game.touring.is_none() && ctx.game.book.album.echoes.len() > sounds {
                self.mix.new_sound(ctx);
            }
        } else if let Some(tone) = action {
            // A finished activity plays its answer on the souvenir page.
            self.mix.action(ctx, tone);
        }
        if handling && page == Page::Delivery {
            self.mix.manipulate(ctx, pressed);
            let r = &ctx.game.book.run;
            let words = r
                .round
                .job
                .as_ref()
                .unwrap()
                .prompt(ctx, r.round.guide(), true);
            ctx.say([words, r.focus(ctx)].join(" "));
        } else if !changed
            && matches!(
                page,
                Page::Gift | Page::Place | Page::Delivery | Page::DeliveryFinish | Page::Encounter
            )
        {
            // During a multi-step task, keep the new evidence and selection
            // together. The player can still request all the controls.
            let r = &ctx.game.book.run;
            let feedback = if page == Page::Delivery {
                r.at.task().and_then(|task| task.switch_feedback(ctx, r.work, pressed))
            } else {
                None
            };
            if let Some(words) = feedback {
                ctx.say(words);
            } else if action.is_some() || !crate::voices::play_world_story(ctx) {
                let r = &ctx.game.book.run;
                ctx.say([r.message(ctx), r.focus(ctx)].join(" "));
            }
        } else if crate::voices::introduce(ctx) {
            self.reading_on_the_move = matches!(page, Page::Road | Page::Reunion);
        } else {
            self.announce(ctx, automatic);
        }
        if ctx.game.touring.is_some() {
            return;
        }
        if page == Page::End && !ctx.game.book.run.chapter && !runners {
            ctx.say_queued("Reykjavík is open. Find your fittings in the journal and your song in Santa's workshop.");
        } else {
            let rewards = ctx.game.book.album.badges[badges..].to_vec();
            for badge in rewards {
                ctx.say_queued(line(
                    ctx,
                    if badge == crate::progress::Badge::FirstBell {
                        "Achievement. {name} Your landing lamp is ready in Santa's workshop."
                    } else {
                        "Achievement. {name}"
                    },
                    &[("name", ctx.tr(badge.name()))],
                ));
            }
            if !glass && ctx.game.book.album.glass {
                ctx.say_queued("Weather glass fitted. Future flight plans include a forecast.");
            }
        }
        self.checkpoint = 0.;
        book::save(ctx);
    }

    fn adjust(&mut self, ctx: &mut Ctx<Ride>, control: Control) {
        use Control::*;
        let r = &mut ctx.game.book.run;
        let n = r.options().len();
        match control {
            Next | Previous if r.at_letters() => {
                r.round.toggle(r.at);
                self.mix.enter(ctx);
                ctx.play_ui(UiSound::Move);
                self.announce(ctx, false);
            }
            Next | Previous if n > 0 => {
                self.choice_ready = true;
                r.cursor = (r.cursor + if control == Next { 1 } else { n - 1 }) % n;
                ctx.play_ui(UiSound::Move);
                self.mix.preview(ctx);
                ctx.say(ctx.game.book.run.focus(ctx));
            }
            Faster | Slower if r.moving() => {
                let old = r.speed;
                r.speed = if control == Faster {
                    (r.speed + 1).min(4)
                } else {
                    r.speed.saturating_sub(1)
                };
                self.mix.shift(ctx, old);
                ctx.say(ctx.game.book.run.speed_text(ctx));
            }
            _ => return,
        }
        book::save(ctx);
    }
}

impl State<Ride> for Play {
    fn name(&self) -> &'static str {
        "christmas_ride_play"
    }
    fn touch_mode(&self) -> TouchMode {
        TouchMode::Play
    }
    fn phase(&self) -> Option<&'static str> {
        Some(self.phases.name())
    }

    fn enter(&mut self, ctx: &mut Ctx<Ride>) {
        crate::crossing::Chart::prepare(ctx);
        self.mix.enter(ctx);
        if let Some(side) = ctx.game.book.errands.open_side {
            crate::adventure::Outing::open_side(ctx, side);
            return;
        }
        if let Some(city) = ctx.game.book.errands.open {
            crate::adventure::Outing::open(ctx, city, true);
            return;
        }
        if crate::voices::introduce(ctx) {
            self.reading_on_the_move = matches!(ctx.game.book.run.page, Page::Road | Page::Reunion);
        } else {
            self.announce(ctx, false);
        }
        book::save(ctx);
    }
    fn cover(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.stop_commentary();
        if !ctx.game.save_failed {
            book::save(ctx);
        }
    }
    fn exit(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.stop_commentary();
        self.mix.stop(ctx);
        if let Some(tour) = ctx.game.touring.take() {
            ctx.game.book = tour;
        }
    }
    fn resume(&mut self, ctx: &mut Ctx<Ride>) {
        self.choice_ready = false;
        self.mix.resume_approach(ctx);
        self.announce(ctx, false);
    }

    fn handle_input(&mut self, ctx: &mut Ctx<Ride>, event: &InputEvent) {
        use Control::*;
        if event.is_repeat() {
            return;
        }
        if event.pressed() == Some(Key::Escape) {
            if ctx.game.touring.is_some() {
                ctx.pop();
            } else {
                ctx.push(session::Pause::new());
            }
            return;
        }
        let Some(action) = ctx.action_for(event) else {
            return;
        };
        if action == Fly && ctx.game.book.run.tasman_signal() {
            self.mix.answer_bell(ctx);
            ctx.say("Your bell rings. A softer bell answers across the water.");
            return;
        }
        let r = &ctx.game.book.run;
        if ctx.game.touring.is_some() {
            if (action == Choose && (matches!(r.page, Page::Souvenir | Page::Thanks | Page::End)
                || r.page == Page::Reunion && !r.chapter))
                || (action == Fly && r.page == Page::Encounter)
            {
                ctx.pop();
                return;
            }
            if action == Journal {
                ctx.stop_speech();
                let r = &ctx.game.book.run;
                if r.on_site() {
                    self.announce(ctx, false)
                } else {
                    ctx.say(r.letter(ctx, r.at))
                }
                return;
            }
        }
        if action == Level {
            if let Some(side) = crate::adventure::SideStory::available(ctx) {
                crate::adventure::Outing::open_side(ctx, side);
                return;
            }
        }
        if action == Choose && ctx.game.touring.is_none() {
            if let Some(city) = r.offer() {
                crate::adventure::Outing::open(ctx, city, true);
                return;
            }
        }
        // A key with no effect in this scene must not silence the speaker.
        let handled = match action {
            Choose => match r.page {
                Page::Lift => r.visited.len() > 1 || ctx.game.book.album.glass,
                Page::Reunion => ctx.game.book.album.glass,
                Page::Runway | Page::Approach => false,
                _ => true,
            },
            Fly => {
                (r.page == Page::End && r.chapter && ctx.game.touring.is_none())
                    || r.has_encore()
                    || matches!(r.page, Page::Runway | Page::Approach | Page::Encounter)
            }
            Faster | Slower => r.moving(),
            Next | Previous => r.at_letters() || !r.options().is_empty(),
            Level => r.aurora && r.page == Page::Flight,
            _ => true,
        };
        if !handled {
            return;
        }
        let needs_choice = action == Choose && r.guarded_choice() && !self.choice_ready;
        ctx.stop_speech();
        self.reading_on_the_move = false;
        if needs_choice {
            self.announce(ctx, false);
            return;
        }
        match action {
            Read if ctx.game.book.run.page == Page::Press => {
                if !crate::voices::parcel(ctx, None) {
                    self.announce(ctx, false);
                }
            }
            Read => {
                let run = &ctx.game.book.run;
                if run.page == Page::Flight {
                    self.requested_note = Some(run.observation());
                }
                if run.page == Page::Home {
                    let night = run.homecoming(run.cursor);
                    self.mix.at_home(ctx, night, true);
                    if matches!(night.opening, crate::home::Opening::Gate(_)) {
                        crate::voices::read(ctx);
                    } else {
                        ctx.say(night.hint(ctx));
                    }
                } else if let Some(night) = ctx
                    .game
                    .book
                    .album
                    .christmas
                    .filter(|_| run.page == Page::End && !run.chapter)
                {
                    self.mix.at_home(ctx, night, false);
                    ctx.say(night.caption(ctx));
                } else if run.page == Page::Approach && ctx.game.book.album.signal().is_some() {
                    let signal = ctx.game.book.album.signal().unwrap();
                    self.mix.audition(ctx, signal);
                } else if run.at_receipt() {
                    self.mix.post_receipt(ctx);
                    ctx.say(ctx.game.book.run.message(ctx));
                } else if run.page == Page::Souvenir {
                    self.mix.recall(ctx);
                    ctx.say(ctx.game.book.run.echoes.last().unwrap().name(ctx));
                } else {
                    crate::voices::read(ctx);
                    self.reading_on_the_move =
                        ctx.game.book.run.duration().is_some() && ctx.commentary_speaking();
                }
            }
            Journal => ctx.push(crate::journal::Journal::default()),
            Repeat => {
                self.choice_ready = true;
                self.announce(ctx, false);
            }
            Status if ctx.game.touring.is_some() => self.announce(ctx, false),
            Status => {
                let status = [
                    ctx.game.book.run.status(ctx),
                    book::save_status(ctx).unwrap_or_default(),
                ];
                ctx.say(status.join(" ").trim_end());
            }
            Level => {
                let r = &mut ctx.game.book.run;
                r.high = !r.high;
                let cue = if r.high {
                    "Above the clouds. The upper current increases your speed."
                } else {
                    "Below the clouds. Normal cruise."
                };
                self.mix.level(ctx);
                ctx.say(cue);
                book::save(ctx);
            }
            Choose | Fly => {
                if action == Choose {
                    let r = &ctx.game.book.run;
                    if let Some(tape) = r.chart.activity.as_ref().and_then(|a| a.audition(r.cursor))
                    {
                        self.mix.audition(ctx, tape);
                        return;
                    }
                }
                self.advance(ctx, false, matches!(action, Fly));
            }
            _ => self.adjust(ctx, action),
        }
    }

    fn update(&mut self, ctx: &mut Ctx<Ride>, dt: f64) {
        self.mix.music_time(dt);
        self.mix.weather(ctx);
        let r = &mut ctx.game.book.run;
        let Some(duration) = r.duration() else {
            self.mix.score_balance(ctx);
            return;
        };
        let rate = r.rate();
        let duration = if r.page == Page::Flight {
            duration * r.next_fraction()
        } else {
            duration
        };
        // The player dismisses a workshop reunion after the footsteps.
        let reunion = ctx.game.touring.is_some() && r.page == Page::Reunion;
        if reunion && r.elapsed >= duration {
            return;
        }
        let before = r.elapsed;
        r.elapsed = (r.elapsed + dt * rate).min(duration);
        let done = r.elapsed >= duration;
        // Remember the big mechanical beats even on a short scene. Reopening
        // a save just after contact mustn't play the touchdown a second time.
        use crate::travel::{CONTACT, LOCK, RETRACT_LEFT};
        let crossed = |t| before < t && r.elapsed >= t;
        let mechanical = match r.page {
            Page::Lift => crossed(LOCK),
            Page::Landing => crossed(RETRACT_LEFT) || crossed(CONTACT),
            _ => false,
        };
        self.mix.tick(ctx, before, dt);
        if !done {
            crate::voices::note(ctx, before, self.requested_note);
        }
        self.checkpoint += dt;
        // Finish an explicitly requested recording before announcing the arrival.
        // The clock is already at the waypoint. Enter and F2 still interrupt.
        let finishing_read = self.reading_on_the_move && ctx.commentary_speaking();
        if done && !reunion && !finishing_read {
            self.reading_on_the_move = false;
            self.advance(ctx, true, false);
        } else if mechanical || self.checkpoint >= 4. {
            book::save(ctx);
            self.checkpoint = 0.;
        }
    }

    fn help_pressed(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.stop_speech();
        ctx.say(self.help(ctx));
    }
    fn help(&self, ctx: &Ctx<Ride>) -> String {
        let r = &ctx.game.book.run;
        if ctx.game.touring.is_some() {
            return line(
                ctx,
                "Workshop replay. {controls} {r} repeats. Escape returns without saving.",
                &[
                    ("controls", r.instruction(ctx)),
                    ("r", ctx.control_name(Control::Repeat)),
                ],
            );
        }
        if r.page == Page::Press {
            return line(ctx,"{controls} {r} reads the text. {j} opens the journal. F2 stops playback. Escape pauses.",&[
                ("controls",r.instruction(ctx)),("r",ctx.control_name(Control::Repeat)),("j",ctx.control_name(Control::Journal))]);
        }
        if r.page == Page::Route {
            return line(ctx,"{controls} {s} gives the arrival time, conditions and optional city adventure. {r} repeats. Escape pauses.",
                &[("controls",r.instruction(ctx)),("s",ctx.control_name(Control::Status)),("r",ctx.control_name(Control::Repeat))]);
        }
        if let Some(city) = r.offer() {
            return line(ctx,"{controls} {tip} The workshop keeps unfinished adventures. {r} repeats. {s} gives status. Escape pauses.",
                &[("controls",r.instruction(ctx)),("tip",ctx.tr(city.errand())),("r",ctx.control_name(Control::Repeat)),("s",ctx.control_name(Control::Status))]);
        }
        if matches!(r.page, Page::Home | Page::End) {
            return line(
                ctx,
                "{controls} {r} repeats. {j} opens the journal. Escape pauses.",
                &[
                    ("controls", r.instruction(ctx)),
                    ("r", ctx.control_name(Control::Repeat)),
                    ("j", ctx.control_name(Control::Journal)),
                ],
            );
        }
        if r.at_desk() || r.at_receipt() {
            return line(
                ctx,
                "{goal} {controls} {s} gives status. {r} repeats. Escape pauses.",
                &[
                    ("goal", r.heading(ctx)),
                    ("controls", r.instruction(ctx)),
                    ("s", ctx.control_name(Control::Status)),
                    ("r", ctx.control_name(Control::Repeat)),
                ],
            );
        }
        if r.on_site() {
            return line(ctx,"{goal} {controls} {s} gives status. {r} repeats. {j} opens the journal. Escape pauses.",&[
                ("goal",r.heading(ctx)),("controls",r.instruction(ctx)),("s",ctx.control_name(Control::Status)),
                ("r",ctx.control_name(Control::Repeat)),("j",ctx.control_name(Control::Journal))]);
        }
        line(ctx,"{goal} {controls} {s} gives your status. {r} repeats. {v} reads the letter, scene or Pip's flight note. {j} opens the journal. Escape pauses.",&[
            ("goal",r.heading(ctx)),("controls",r.instruction(ctx)),("s",ctx.control_name(Control::Status)),
            ("r",ctx.control_name(Control::Repeat)),("j",ctx.control_name(Control::Journal)),("v",ctx.control_name(Control::Read))
        ])
    }
    fn lines(&self, ctx: &Ctx<Ride>) -> Vec<String> {
        let r = &ctx.game.book.run;
        let mut lines = vec![r.heading(ctx), r.message(ctx)];
        if r.page == Page::Route {
            lines.push(r.instruction(ctx));
        }
        if let Some(cue) = r.cue_caption() {
            lines.push(ctx.tr(cue));
        }
        for i in 0..r.options().len() {
            let marker = if i == r.cursor { "> " } else { "  " };
            lines.push(format!("{marker}{}", r.label(ctx, i)));
        }
        if r.moving() {
            lines.push(r.speed_text(ctx));
        }
        lines.extend(crate::voices::exchanges::caption(ctx));
        if r.page == Page::End && !r.chapter {
            if let Some(night) = ctx.game.book.album.christmas {
                lines.push(night.caption(ctx));
            }
        }
        if r.page != Page::Route {
            lines.push(r.instruction(ctx));
        }
        lines.extend(book::save_status(ctx));
        if ctx.game.touring.is_some() {
            lines.push(ctx.tr("Workshop replay. Escape returns without saving."));
            return lines;
        }
        if r.page == Page::Press {
            return lines;
        }
        lines.push(r.local_text(ctx));
        if matches!(r.page, Page::Home | Page::End) {
            return lines;
        }
        if r.on_site() {
            lines.push(r.eta(ctx));
        } else if !r.at_desk() && (r.page != Page::Runway || r.chapter) {
            lines.push(crate::weather::Weather::describe(ctx, r.location()));
        }
        lines
    }
    fn visuals(&self, ctx: &Ctx<Ride>) -> Scene {
        let mut lines = self.lines(ctx);
        if ctx.game.book.run.options().is_empty() {
            lines[0].insert_str(0, "> ");
        }
        let mut scene = Scene::from_lines(lines);
        let r = &ctx.game.book.run;
        if r.page == Page::Home {
            art::homecoming(&mut scene, r.homecoming(r.cursor), false);
            return scene;
        }
        if let Some(night) = ctx
            .game
            .book
            .album
            .christmas
            .filter(|_| r.page == Page::End && !r.chapter)
        {
            art::homecoming(&mut scene, night, true);
            return scene;
        }
        art::play(
            &mut scene,
            &ctx.game.book.run,
            ctx.settings.display.reduced_motion,
            crate::weather::Weather::reading(ctx, ctx.game.book.run.location())
                .0
                .sky,
        );
        if let Some(signal) = ctx.game.book.album.signal() {
            art::lamp(
                &mut scene,
                &ctx.game.book.run,
                signal,
                ctx.settings.display.reduced_motion,
            );
        }
        scene
    }
}
