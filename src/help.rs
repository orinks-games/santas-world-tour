use crate::{line, Control, Ride, HELP};
use hearken::{Ctx, InputEvent, Key, State};

struct Section {
    title: &'static str,
    lines: Vec<&'static str>,
}

/// One focused line at a time, with a separate jump between headings.
pub(crate) struct Guide {
    sections: Vec<Section>,
    section: usize,
    row: usize,
}

impl Guide {
    pub fn new() -> Self {
        let mut sections: Vec<Section> = Vec::new();
        for text in HELP.lines().map(str::trim).filter(|line| !line.is_empty()) {
            if let Some(title) = text.strip_prefix("## ") {
                sections.push(Section {
                    title,
                    lines: Vec::new(),
                });
            } else if let Some(section) = sections.last_mut() {
                section.lines.push(text);
            }
        }
        Self {
            sections,
            section: 0,
            row: 0,
        }
    }

    fn current(&self) -> &Section {
        &self.sections[self.section]
    }

    fn text(&self, ctx: &Ctx<Ride>) -> String {
        let section = self.current();
        if let Some(text) = self
            .row
            .checked_sub(1)
            .and_then(|row| section.lines.get(row))
        {
            Self::with_bindings(ctx, text)
        } else {
            ctx.tr(section.title)
        }
    }

    fn with_bindings(ctx: &Ctx<Ride>, template: &str) -> String {
        use Control::*;
        let bindings = [
            ("up", Faster),
            ("down", Slower),
            ("left", Previous),
            ("right", Next),
            ("choose", Choose),
            ("fly", Fly),
            ("repeat", Repeat),
            ("read", Read),
            ("status", Status),
            ("journal", Journal),
        ];
        let names = bindings.map(|(name, action)| (name, ctx.control_name(action)));
        line(ctx, template, &names)
    }

    fn move_line(&mut self, forward: bool) {
        if forward {
            if self.row < self.current().lines.len() {
                self.row += 1;
            } else if self.section + 1 < self.sections.len() {
                self.section += 1;
                self.row = 0;
            }
        } else if self.row > 0 {
            self.row -= 1;
        } else if let Some(previous) = self.section.checked_sub(1) {
            self.section = previous;
            self.row = self.current().lines.len();
        }
    }
}

impl State<Ride> for Guide {
    fn name(&self) -> &'static str {
        "help"
    }

    fn enter(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.stop_speech();
        ctx.say(line(
            ctx,
            "Help. {topic}. {down} reads the first line. F1 or controller Back gives controls.",
            &[
                ("topic", self.text(ctx)),
                ("down", ctx.control_name(Control::Slower)),
            ],
        ));
    }

    fn exit(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.stop_speech();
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
        match ctx.action_for(event) {
            Some(Faster) => self.move_line(false),
            Some(Slower) => self.move_line(true),
            Some(Previous | Next) => {
                self.section = if ctx.action_for(event) == Some(Previous) {
                    self.section.saturating_sub(1)
                } else {
                    (self.section + 1).min(self.sections.len() - 1)
                };
                self.row = 0;
            }
            Some(Choose | Repeat | Read) => (),
            _ => return,
        }
        ctx.say(self.text(ctx));
    }

    fn help(&self, ctx: &Ctx<Ride>) -> String {
        Self::with_bindings(ctx, "{up} and {down} read one line. {left} and {right} jump to headings. {repeat} repeats. F2 stops speech. Escape or controller B goes back.")
    }

    fn lines(&self, ctx: &Ctx<Ride>) -> Vec<String> {
        let mut lines = vec![ctx.tr("Help")];
        if self.row != 0 {
            lines.push(ctx.tr(self.current().title));
        }
        lines.push(format!("> {}", self.text(ctx)));
        lines.push(self.help(ctx));
        lines
    }
}
