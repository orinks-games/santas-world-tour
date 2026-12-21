use super::{Adventure, Direction, Scene, Task};
use crate::{art, audio::Visit, book, line, City, Control, Ride};
use hearken::{visuals, Ctx, InputEvent, Key, State, TouchMode};

/// A frozen approach or a workshop screen stays under this visit. A normal
/// back action stows the job. Closing the process instead restores the exact
/// hand position via Continue, including a not-yet-dismissed ending.
pub(crate) struct Outing {
    job: Adventure,
    on_route: bool,
    hint: bool,
    sound: Visit,
    motion: f64,
}

impl Outing {
    pub fn open(ctx: &mut Ctx<Ride>, city: City, on_route: bool) {
        let job = ctx
            .game
            .book
            .errands
            .pending(city)
            .cloned()
            .unwrap_or_else(|| Adventure::new(city));
        Self::push(ctx, job, on_route);
    }
    pub(crate) fn open_side(ctx: &mut Ctx<Ride>, side: super::SideStory) {
        let job = ctx
            .game
            .book
            .errands
            .pending_side(side)
            .cloned()
            .unwrap_or_else(|| Adventure::side_story(side));
        Self::push(ctx, job, true);
    }
    fn push(ctx: &mut Ctx<Ride>, job: Adventure, on_route: bool) {
        ctx.push(Self {
            job,
            on_route,
            hint: false,
            sound: Visit::default(),
            motion: 0.,
        });
    }
    fn save(&self, ctx: &mut Ctx<Ride>) {
        ctx.game.book.park(&self.job, self.on_route);
        book::save(ctx);
    }
    fn leave(&self, ctx: &mut Ctx<Ride>) {
        let jobs = &mut ctx.game.book.errands;
        if self.job.scene().result().is_some()
            || (self.job.side().is_none() && self.job == self.job.restart())
        {
            jobs.remove(&self.job);
        } else if self.on_route {
            jobs.close(&self.job);
        }
        book::save(ctx);
        ctx.pop()
    }
    fn title(&self, ctx: &Ctx<Ride>, scene: &Scene) -> String {
        if self.job.depth() == 0 {
            line(
                ctx,
                "{city}. {title}. {place}.",
                &[
                    ("city", ctx.tr(self.job.city().name())),
                    (
                        "title",
                        ctx.tr(self
                            .job
                            .side()
                            .map_or_else(|| self.job.city().adventure(), super::SideStory::title)),
                    ),
                    ("place", ctx.tr(scene.title)),
                ],
            )
        } else {
            line(ctx, "{place}.", &[("place", ctx.tr(scene.title))])
        }
    }
    fn dial(&self, ctx: &Ctx<Ride>, index: usize, d: &super::Dial) -> String {
        line(
            ctx,
            "{part}, {setting}.",
            &[
                ("part", ctx.tr(d.name)),
                ("setting", ctx.tr(d.settings[self.job.setting(index)])),
            ],
        )
    }
    fn focus(&self, ctx: &Ctx<Ride>, s: &Scene) -> String {
        let i = self.job.index();
        let n = s.count();
        match &s.task {
            Task::Map { places, .. } => ctx.tr(places[i].name),
            Task::Choose(p) if n == 1 => ctx.tr(p[i].name),
            Task::Choose(p) => line(
                ctx,
                "{item}. {index} of {total}.",
                &[
                    ("item", ctx.tr(p[i].name)),
                    ("index", (i + 1).to_string()),
                    ("total", n.to_string()),
                ],
            ),
            Task::Rig(d) => self.dial(ctx, i, &d[i]),
            Task::Delivered(_) => String::new(),
        }
    }
    fn controls(&self, ctx: &Ctx<Ride>, s: &Scene, full: bool) -> String {
        use Control::*;
        let template = match &s.task {
            Task::Map { across: 1, .. } => "{up} and {down} change floors. {enter} stops.",
            Task::Map { .. } => {
                "{left} and {right} move across. {up} and {down} change rows. {enter} acts."
            }
            Task::Choose(p) if p.len() == 1 => "{enter} continues.",
            Task::Choose(_) => "{left} and {right} choose. {enter} acts.",
            Task::Rig(_) => {
                "{left} and {right} select a part. {up} and {down} change it immediately. {enter} tests the whole setup."
            }
            Task::Delivered(_) if self.on_route => {
                "{v} replays. {enter} returns to the ride. {fly} tries another version."
            }
            Task::Delivered(_) => {
                "{v} replays. {enter} returns to the workshop. {fly} tries another version."
            }
        };
        let bindings = [
            ("left", ctx.control_name(Previous)),
            ("right", ctx.control_name(Next)),
            ("up", ctx.control_name(Faster)),
            ("down", ctx.control_name(Slower)),
            ("enter", ctx.control_name(Choose)),
            ("fly", ctx.control_name(Fly)),
            ("v", ctx.control_name(Read)),
            ("r", ctx.control_name(Repeat)),
            ("j", ctx.control_name(Journal)),
            ("s", ctx.control_name(Status)),
        ];
        let mut text = line(ctx, template, &bindings);
        if s.result().is_none() {
            let extra = if self.job.side().is_some() {
                " {v} asks Pip. {r} repeats. {fly} returns to the ride."
            } else if full {
                " {v} asks Pip. {fly} goes back a step or leaves at the start. {r} repeats. {s} gives status. {j} reads the errand. Escape leaves it for later."
            } else if self.job.depth() == 0 {
                " {v} asks Pip. Escape leaves for later."
            } else {
                " {v} asks Pip. {fly} undoes a step. Escape leaves."
            };
            text.push_str(&line(ctx, extra, &bindings));
        }
        text
    }
    fn announce(&self, ctx: &mut Ctx<Ride>, instructions: bool, recorded: bool) {
        let s = self.job.scene();
        let title = self.title(ctx, &s);
        let story = ctx.tr(s.story);
        let mut text = vec![];
        if let Some(clue) = self.job.feedback() {
            text.push(ctx.tr(clue))
        }
        if let Task::Rig(dials) = &s.task {
            for (i, d) in dials.iter().enumerate() {
                if i != self.job.index() {
                    text.push(self.dial(ctx, i, d))
                }
            }
        }
        text.push(self.focus(ctx, &s));
        if instructions || s.result().is_some() {
            text.push(self.controls(ctx, &s, false))
        }
        text.extend(book::save_status(ctx));
        text.retain(|t| !t.is_empty());
        if recorded {
            let followup = std::iter::once(title.as_str())
                .chain(text.iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join(" ");
            if crate::voices::story::play(
                ctx,
                crate::voices::story::Moment::Adventure,
                &story,
                followup,
            ) {
                return;
            }
        }
        text.splice(0..0, [title, story]);
        text.retain(|line| !line.is_empty());
        ctx.say(text.join(" "));
    }
    fn change(&mut self, ctx: &mut Ctx<Ride>, old: &Scene) {
        self.motion = 0.;
        self.hint = false;
        let s = self.job.scene();
        self.sound.scene(ctx, &self.job);
        let teach = std::mem::discriminant(&s.task) != std::mem::discriminant(&old.task)
            || (old.count() == 1) != (s.count() == 1)
            || self.job.depth() == 0;
        self.announce(ctx, teach, true);
        self.save(ctx);
    }
    fn steer(&mut self, ctx: &mut Ctx<Ride>, d: Direction) {
        if !self.job.steer(d) {
            return;
        }
        self.hint = false;
        ctx.stop_speech();
        self.sound.point(ctx, &self.job);
        ctx.say(self.focus(ctx, &self.job.scene()));
        self.save(ctx);
    }
}

impl State<Ride> for Outing {
    fn name(&self) -> &'static str {
        "christmas_ride_adventure"
    }
    fn phase(&self) -> Option<&'static str> {
        Some(if self.job.scene().result().is_some() {
            "receipt"
        } else {
            "adventure"
        })
    }
    fn touch_mode(&self) -> TouchMode {
        TouchMode::Play
    }
    fn enter(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.stop_speech();
        // The workshop's caller has already paused its own mix.
        if self.on_route {
            ctx.audio.pause_all()
        }
        self.sound.scene(ctx, &self.job);
        self.announce(ctx, true, true);
        self.save(ctx);
    }
    fn update(&mut self, _ctx: &mut Ctx<Ride>, dt: f64) {
        self.motion += dt;
    }
    fn exit(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.stop_speech();
        self.sound.stop(ctx);
        if self.on_route {
            ctx.audio.resume_all()
        }
    }
    fn handle_input(&mut self, ctx: &mut Ctx<Ride>, event: &InputEvent) {
        use Control::*;
        use Direction::*;
        if event.is_repeat() {
            return;
        }
        if event.pressed() == Some(Key::Escape) {
            return self.leave(ctx);
        }
        let Some(action) = ctx.action_for(event) else {
            return;
        };
        let s = self.job.scene();
        match action {
            Previous => return self.steer(ctx, Left),
            Next => return self.steer(ctx, Right),
            Faster => return self.steer(ctx, Up),
            Slower => return self.steer(ctx, Down),
            Level => return,
            _ => ctx.stop_speech(),
        }
        self.hint = false;
        match action {
            Choose if s.result().is_some() => self.leave(ctx),
            Choose => {
                if self.job.act() {
                    self.change(ctx, &s)
                } else if let Some(reason) = self.job.feedback() {
                    self.sound.objection(ctx, &self.job);
                    let text = ctx.tr(reason);
                    let mut focus = self.focus(ctx, &s);
                    if matches!(&s.task, Task::Rig(_)) {
                        focus.push(' ');
                        focus.push_str(&line(
                            ctx,
                            "Settings kept. Adjust a part, then press {enter} to test again.",
                            &[("enter", ctx.control_name(Choose))],
                        ));
                    }
                    if !crate::voices::story::play(
                        ctx,
                        crate::voices::story::Moment::Adventure,
                        &text,
                        focus.clone(),
                    ) {
                        ctx.say([text, focus].join(" "));
                    }
                    self.save(ctx);
                }
            }
            Fly => {
                if s.result().is_some() {
                    self.job = self.job.restart()
                } else if self.job.side().is_some() || !self.job.undo() {
                    return self.leave(ctx);
                }
                self.change(ctx, &s);
            }
            Repeat => {
                if self.job.side().is_some() {
                    self.sound.scene(ctx, &self.job);
                }
                self.announce(ctx, true, false);
            }
            Journal if self.job.side().is_some() => ctx.say(ctx.tr(s.story)),
            Journal => ctx.say(ctx.tr(self.job.city().errand())),
            Status => {
                let mut text = vec![];
                if self.job.depth() > 0 {
                    text.push(ctx.tr(self.job.city().name()))
                }
                text.push(self.title(ctx, &s));
                if let Task::Rig(d) = &s.task {
                    text.extend(d.iter().enumerate().map(|(i, p)| self.dial(ctx, i, p)))
                } else {
                    text.push(self.focus(ctx, &s));
                }
                text.push(self.controls(ctx, &s, false));
                text.extend(book::save_status(ctx));
                ctx.say(text.join(" "));
            }
            Read if s.result().is_some() => {
                self.motion = 0.;
                self.sound.replay(ctx, s.result().unwrap());
                let text = ctx.tr(s.story);
                if !crate::voices::story::play(
                    ctx,
                    crate::voices::story::Moment::Adventure,
                    &text,
                    String::new(),
                ) {
                    ctx.say(text)
                }
            }
            Read => {
                self.hint = true;
                crate::voices::hint(ctx, s.pip)
            }
            _ => {}
        }
    }
    fn help_pressed(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.stop_speech();
        ctx.say(self.help(ctx))
    }
    fn help(&self, ctx: &Ctx<Ride>) -> String {
        let s = self.job.scene();
        [self.title(ctx, &s), self.controls(ctx, &s, true)].join(" ")
    }
    fn lines(&self, ctx: &Ctx<Ride>) -> Vec<String> {
        let s = self.job.scene();
        let mut lines = vec![self.title(ctx, &s), ctx.tr(s.story)];
        if self.hint {
            lines.push(line(ctx, "Pip. {clue}", &[("clue", ctx.tr(s.pip))]));
        } else if let Some(t) = self.job.feedback() {
            lines.push(ctx.tr(t))
        }
        let current = self.job.index();
        let row = |i, t: String| format!("{}{}", if i == current { "> " } else { "  " }, t);
        match &s.task {
            Task::Choose(p) => {
                lines.extend(p.iter().enumerate().map(|(i, p)| row(i, ctx.tr(p.name))))
            }
            Task::Map { .. } => lines.push(row(current, self.focus(ctx, &s))),
            Task::Rig(dials) => lines.extend(
                dials
                    .iter()
                    .enumerate()
                    .map(|(i, d)| row(i, self.dial(ctx, i, d))),
            ),
            Task::Delivered(_) => lines[0].insert_str(0, "> "),
        }
        lines.push(self.controls(ctx, &s, false));
        lines.extend(book::save_status(ctx));
        lines
    }
    fn visuals(&self, ctx: &Ctx<Ride>) -> visuals::Scene {
        let mut s = visuals::Scene::from_lines(self.lines(ctx));
        let t = if ctx.settings.display.reduced_motion {
            0.
        } else {
            self.motion as f32
        };
        if self.job.side().is_none() {
            art::outing(&mut s, &self.job, t);
        }
        s
    }
}
