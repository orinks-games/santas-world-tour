//! Existing playthroughs confirm their intended answers explicitly.
//! Guard regression tests send raw inputs instead.
use santas_world_tour::{Control, Ride, World};
use hearken::{ControllerButton, Headless, InputEvent, Key};

#[allow(dead_code)]
pub fn legacy_chapter(mut world: World) -> World {
    world.book.start(true);
    world
}

pub fn key(h: &mut Headless<Ride>, key: Key) {
    let event = InputEvent::key(key);
    if review(h, &event) {
        h.press(Key::R);
    }
    h.press(key);
}

#[allow(dead_code)]
pub fn button(h: &mut Headless<Ride>, button: ControllerButton) {
    let event = InputEvent::button(button);
    if review(h, &event) {
        h.send(InputEvent::button(ControllerButton::LeftShoulder));
        h.send(InputEvent::button_up(ControllerButton::LeftShoulder));
    }
    h.send(event);
}

fn review(h: &Headless<Ride>, event: &InputEvent) -> bool {
    let ctx = &h.app.ctx;
    ctx.top_screen() == "christmas_ride_play"
        && ctx.action_for(event) == Some(Control::Choose)
        && ctx.game.book.run.guarded_choice()
}
