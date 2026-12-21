use hearken::menu::{Label, Menu, MenuCore, MenuItem};
use hearken::screens::{ConfirmScreen, SettingsScreen};
use hearken::{visuals::Scene, Ctx, InputEvent, Key, State};

use crate::{art, book, help::Guide, journal::Journal, line, play::Play, session, Ride, TAGLINE, TITLE};

const MISSING_AUDIO: &str = "Game audio is unavailable. Extract the full ZIP again, keeping sounds.pak beside the game. Your trip is safe.";

/// Keep Hearken's row navigation, labels and help. The outer screen supplies art.
struct Rows(MenuCore<Self, Ride>);
pub struct Title(Rows, Option<hearken::Sound>);

impl Default for Title {
    fn default() -> Self {
        Self(
            Rows(MenuCore::new(TITLE)),
            None,
        )
    }
}

fn navigation(ctx: &Ctx<Ride>) -> String {
    line(
        ctx,
        "Use {up} or {down} to move. Choose with {enter}. For help, use {help}.",
        &[
            ("up", ctx.key_name(Key::Up)),
            ("down", ctx.key_name(Key::Down)),
            ("enter", ctx.key_name(Key::Return)),
            ("help", ctx.key_name(Key::F1)),
        ],
    )
}

fn new_trip(ctx: &mut Ctx<Ride>) {
    ctx.game.book.start(false);
    ctx.reset_to(Play::from_book(ctx));
}

impl Menu for Rows {
    type Game = Ride;
    fn name(&self) -> &'static str {
        "christmas_ride_rows"
    }
    fn menu(&self) -> &MenuCore<Self, Ride> {
        &self.0
    }
    fn menu_mut(&mut self) -> &mut MenuCore<Self, Ride> {
        &mut self.0
    }

    fn build_items(&mut self, ctx: &mut Ctx<Ride>) -> Vec<MenuItem<Self, Ride>> {
        if ctx.game.missing_audio {
            return vec![MenuItem::new("Quit", |_: &mut Self, c: &mut Ctx<Ride>| {
                c.quit()
            })];
        }
        let mut rows = vec![];
        if ctx.game.book.run.active() {
            rows.push(
                MenuItem::new(Label::dynamic(|_: &Self, c: &Ctx<Ride>| {
                    c.tr(if c.game.save_failed && book::at_risk(c) {
                        "Continue this session only"
                    } else {
                        "Continue"
                    })
                }), |_: &mut Self, c: &mut Ctx<Ride>| {
                    c.reset_to(Play::from_book(c));
                })
                .help(Label::dynamic(|_: &Self, c: &Ctx<Ride>| {
                    book::save_status(c).unwrap_or_else(|| c.tr("Resume the saved trip."))
                })),
            );
        }
        rows.push(
            MenuItem::new("New game", |_: &mut Self, c: &mut Ctx<Ride>| {
                if c.game.book.run.active() {
                    c.push(
                        ConfirmScreen::new(
                            "Replace this trip? Your postcards stay in the journal.",
                            new_trip,
                        )
                        .focus_cancel(),
                    );
                } else {
                    new_trip(c);
                }
            })
            .help("Start the world tour in Auckland."),
        );
        rows.extend([
            MenuItem::new("Travel journal", |_: &mut Self, c: &mut Ctx<Ride>| {
                c.push(Journal::default())
            })
            .help("Read your letters and postcards or replay a sound."),
            MenuItem::new("Settings", |_: &mut Self, c: &mut Ctx<Ride>| {
                c.push(SettingsScreen::<Ride>::new())
            })
            .help("Change speech, sound, controls and display."),
            MenuItem::new("Help", |_: &mut Self, c: &mut Ctx<Ride>| {
                c.push(Guide::new())
            })
            .help("Read the guide."),
            MenuItem::new("Santa's workshop", |_: &mut Self, c: &mut Ctx<Ride>| {
                c.push(crate::workshop::Workshop::default())
            })
            .help("Play city adventures, find missing stories, replay favourites and fit the landing lamp."),
            MenuItem::new("Quit", |_: &mut Self, c: &mut Ctx<Ride>| session::request_exit(c))
                .help("Close the game."),
        ]);
        rows
    }

    fn on_escape(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.say("Choose Quit to close the game.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_pack_leaves_the_existing_checkpoint_unopened() {
        let mut world = crate::World::default();
        world.missing_audio = true;
        let mut app = hearken::Headless::new(world, Title::default());
        let checkpoint = b"older checkpoint";
        app.app.ctx.vault.write("ride.json", checkpoint).unwrap();
        app.frame(0.);
        let text = app.app.top_lines().join(" ");
        assert!(text.contains("sounds.pak"));
        assert!(text.contains("Quit"));
        assert!(!text.contains("New game"));
        assert_eq!(app.app.ctx.vault.read("ride.json").trusted().unwrap(), checkpoint);
    }
}

impl State<Ride> for Title {
    fn name(&self) -> &'static str {
        "christmas_ride_title"
    }
    fn enter(&mut self, ctx: &mut Ctx<Ride>) {
        crate::text::refresh(ctx);
        if ctx.game.missing_audio {
            log::error!("{MISSING_AUDIO}");
            Menu::refresh(&mut self.0, ctx, false);
            ctx.say(MISSING_AUDIO);
            return;
        }
        book::load(ctx);
        self.1 = Some(crate::audio::theme(&mut ctx.audio));
        crate::voices::install(ctx);
        Menu::refresh(&mut self.0, ctx, false);
        Menu::announce(&mut self.0, ctx);
        ctx.say_queued(navigation(ctx));
        session::say_status(ctx);
    }
    fn exit(&mut self, ctx: &mut Ctx<Ride>) {
        if let Some(id) = self.1.take() {
            ctx.audio.stop(id, 750);
        }
    }
    fn resume(&mut self, ctx: &mut Ctx<Ride>) {
        Menu::resume(&mut self.0, ctx);
    }
    fn handle_input(&mut self, ctx: &mut Ctx<Ride>, event: &InputEvent) {
        Menu::handle_input(&mut self.0, ctx, event);
    }
    fn help(&self, ctx: &Ctx<Ride>) -> String {
        let help = Menu::help(&self.0, ctx);
        if ctx.game.missing_audio {
            return help;
        }
        format!("{} {} {}", help, navigation(ctx), ctx.tr(TAGLINE))
    }
    fn lines(&self, ctx: &Ctx<Ride>) -> Vec<String> {
        let mut lines = Menu::lines(&self.0, ctx);
        if ctx.game.missing_audio {
            lines.insert(1, ctx.tr(MISSING_AUDIO));
            return lines;
        }
        lines.insert(1, ctx.tr(TAGLINE));
        lines.push(navigation(ctx));
        lines.extend(book::save_status(ctx));
        lines
    }
    fn visuals(&self, ctx: &Ctx<Ride>) -> Scene {
        let mut scene = Scene::from_lines(self.lines(ctx));
        art::title(&mut scene);
        scene
    }
}
