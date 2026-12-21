//! Saved-trip status and the common exit path for menus and the window.
use crate::{book, help::Guide, line, Ctx, Ride, Title};
use hearken::menu::{Menu, MenuCore, MenuItem};
use hearken::screens::SettingsScreen;
use hearken::InputEvent;

pub(crate) fn title(ctx: &mut Ctx<Ride>) {
    book::save(ctx);
    ctx.reset_to(Title::default());
}

pub(crate) fn request_exit(ctx: &mut Ctx<Ride>) {
    if ctx.top_screen() == "save_exit" {
        return;
    }
    // Offer a retry if the player already knows saving failed. At other
    // times flush the current checkpoint before deciding whether to close.
    if !ctx.game.save_failed {
        book::save(ctx);
    }
    if book::at_risk(ctx) {
        ctx.push(Exit::new(ctx.top_screen() != "pause"));
    } else {
        ctx.quit();
    }
}

fn sound_pause(ctx: &mut Ctx<Ride>) {
    ctx.audio.pause_all();
    ctx.pause_event_speech();
}

fn sound_resume(ctx: &mut Ctx<Ride>) {
    ctx.audio.resume_all();
    ctx.resume_event_speech();
}

pub(crate) struct Pause(MenuCore<Self, Ride>);
impl Pause {
    pub fn new() -> Self {
        Self(
            MenuCore::new("Paused")
                .with_intro_help("Up and Down move. Enter chooses. Escape resumes the game."),
        )
    }
}
impl Menu for Pause {
    type Game = Ride;

    fn name(&self) -> &'static str {
        "pause"
    }
    fn menu(&self) -> &MenuCore<Self, Ride> {
        &self.0
    }
    fn menu_mut(&mut self) -> &mut MenuCore<Self, Ride> {
        &mut self.0
    }
    fn build_items(&mut self, _: &mut Ctx<Ride>) -> Vec<MenuItem<Self, Ride>> {
        vec![
            MenuItem::new("Resume", |_: &mut Self, ctx| ctx.pop()),
            MenuItem::new("Settings", |_: &mut Self, ctx| {
                ctx.push(SettingsScreen::<Ride>::new())
            }),
            MenuItem::new("Help", |_: &mut Self, ctx| {
                ctx.push(Guide::new())
            }),
            MenuItem::new("Return to the title", |_: &mut Self, ctx| title(ctx)),
            MenuItem::new("Quit", |_: &mut Self, ctx| request_exit(ctx)),
        ]
    }
    fn enter(&mut self, ctx: &mut Ctx<Ride>) {
        sound_pause(ctx);
        self.refresh(ctx, false);
        self.announce(ctx);
        say_status(ctx);
    }
    fn resume(&mut self, ctx: &mut Ctx<Ride>) {
        self.refresh(ctx, true);
        self.announce(ctx);
        say_status(ctx);
    }
    fn exit(&mut self, ctx: &mut Ctx<Ride>) {
        sound_resume(ctx);
    }
    fn lines(&self, ctx: &Ctx<Ride>) -> Vec<String> {
        menu_lines(self, ctx)
    }
    fn handle_input(&mut self, ctx: &mut Ctx<Ride>, event: &InputEvent) {
        menu_input(self, ctx, event);
    }
}

pub(crate) fn say_status(ctx: &mut Ctx<Ride>) {
    if let Some(status) = book::save_status(ctx) {
        ctx.say_queued(status);
    }
}

/// Keep the safe action selected on every entry. Close-window requests while
/// this menu is already shown are ignored, including Alt+F4 auto-repeat.
struct Exit(MenuCore<Self, Ride>, bool);
impl Exit {
    fn new(pause_sound: bool) -> Self {
        Self(
            MenuCore::new("Leave this session?")
                .with_intro_help("Up and Down move. Enter chooses. Escape keeps the game open."),
            pause_sound,
        )
    }
}
impl Menu for Exit {
    type Game = Ride;

    fn name(&self) -> &'static str {
        "save_exit"
    }
    fn menu(&self) -> &MenuCore<Self, Ride> {
        &self.0
    }
    fn menu_mut(&mut self) -> &mut MenuCore<Self, Ride> {
        &mut self.0
    }
    fn build_items(&mut self, ctx: &mut Ctx<Ride>) -> Vec<MenuItem<Self, Ride>> {
        let leave = if book::at_risk(ctx) {
            "Quit and lose the unsaved progress"
        } else {
            "Quit"
        };
        vec![
            MenuItem::new("Keep the game open", |_: &mut Self, ctx| ctx.pop()),
            MenuItem::new("Retry saving", |s: &mut Self, ctx| {
                book::save(ctx);
                s.refresh(ctx, true);
                if let Some(status) = book::save_status(ctx) {
                    ctx.say(line(
                        ctx,
                        "Still unable to save. {status}",
                        &[("status", status)],
                    ));
                } else {
                    ctx.say("Trip saved. You can safely quit. Escape returns to the game.");
                }
            }),
            MenuItem::new(leave, |_: &mut Self, ctx: &mut Ctx<Ride>| {
                ctx.game.discard_on_exit = book::at_risk(ctx);
                ctx.quit();
            }),
        ]
    }
    fn enter(&mut self, ctx: &mut Ctx<Ride>) {
        if self.1 {
            sound_pause(ctx);
        }
        self.refresh(ctx, false);
        self.announce(ctx);
        say_status(ctx);
    }
    fn exit(&mut self, ctx: &mut Ctx<Ride>) {
        if self.1 {
            sound_resume(ctx);
        }
    }
    fn lines(&self, ctx: &Ctx<Ride>) -> Vec<String> {
        let mut lines = menu_lines(self, ctx);
        if !ctx.game.save_failed {
            lines.push(ctx.tr("Your trip is saved."));
        }
        lines
    }
    fn handle_input(&mut self, ctx: &mut Ctx<Ride>, event: &InputEvent) {
        if !event.is_repeat() {
            menu_input(self, ctx, event);
        }
    }
}

fn menu_lines<M: Menu<Game = Ride>>(menu: &M, ctx: &Ctx<Ride>) -> Vec<String> {
    let core = menu.menu();
    let mut lines = vec![core.title.clone()];
    for (index, item) in core.items.iter().enumerate() {
        let marker = if index == core.index { "> " } else { "  " };
        lines.push(format!("{marker}{}", item.text(menu, ctx)));
    }
    lines.extend(book::save_status(ctx));
    lines
}

fn menu_input<M: Menu<Game = Ride>>(menu: &mut M, ctx: &mut Ctx<Ride>, event: &InputEvent) {
    if !event.is_repeat()
        && matches!(
            ctx.action_for(event),
            Some(crate::Control::Status | crate::Control::Repeat)
        )
    {
        if let Some(status) = book::save_status(ctx) {
            ctx.say(status);
            return;
        }
    }
    hearken::menu::menu_input(menu, ctx, event);
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
mod desktop {
    use sdl2_sys::{SDL_Event, SDL_EventType::SDL_QUIT, SDL_SetEventFilter};
    use std::{
        ffi::{c_int, c_void},
        sync::atomic::{AtomicBool, Ordering::Relaxed},
    };

    static CLOSE: AtomicBool = AtomicBool::new(false);

    unsafe extern "C" fn filter(_: *mut c_void, event: *mut SDL_Event) -> c_int {
        // The callback can also run off the main thread. The game handles the
        // request on its next frame, where it can safely push a menu.
        if unsafe { (*event).type_ } == SDL_QUIT as u32 {
            CLOSE.store(true, Relaxed);
            0
        } else {
            1
        }
    }

    pub fn install() {
        // Hearken has opened SDL and uses a polling loop. The native quit
        // event is otherwise consumed before the game's screens see it.
        unsafe { SDL_SetEventFilter(Some(filter), std::ptr::null_mut()) }
    }

    pub fn take_close() -> bool {
        CLOSE.swap(false, Relaxed)
    }
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
pub(crate) use desktop::{install, take_close};
