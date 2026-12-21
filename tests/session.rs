//! Save and confirmation boundaries exercised through actual game input.
use santas_world_tour::{desk::Desk, Book, Control, Ride, Title, World};
use hearken::{
    Chord, ControllerButton as Pad, Ctx, Game as _, Headless, InputEvent, Key::*, State,
};
use std::fs;

type Game = Headless<Ride>;
const SLOT: &str = "ride.json";

struct Load(Vec<u8>);
impl State<Ride> for Load {
    fn name(&self) -> &'static str {
        "test_profile"
    }
    fn enter(&mut self, ctx: &mut Ctx<Ride>) {
        ctx.vault.write(SLOT, &self.0).unwrap();
        ctx.reset_to(Title::default());
    }
    fn help(&self, _: &Ctx<Ride>) -> String {
        String::new()
    }
}

fn text(h: &Game) -> String {
    h.app.top_lines().join(" ")
}

fn go(h: &mut Game, times: usize) {
    for _ in 0..times {
        h.press(Return);
    }
}

fn take(h: &mut Game) -> Vec<u8> {
    h.app.ctx.vault.read(SLOT).trusted().unwrap()
}

fn sydney() -> Game {
    let mut h = Game::new(World::default(), Title::default());
    go(&mut h, 4); // start, opening pages, first Grandma call
    assert_eq!(h.phase(), Some("pack"));
    go(&mut h, 6);
    assert_eq!(h.phase(), Some("pack"));
    h.press(R);
    go(&mut h, 3); // choose ribbon, skip road, start letter
    h.press(Right);
    go(&mut h, 1);
    h.press(Left);
    go(&mut h, 1);
    assert_eq!(h.phase(), Some("delivery_finish"));
    go(&mut h, 1);
    h.frame(8.);
    h.press(R); // select direct Sydney
    go(&mut h, 1);
    h.press(Space);
    h.frame(160.);
    for _ in 0..5 {
        if h.phase() == Some("approach") {
            break;
        }
        h.press(R);
        go(&mut h, 1);
        h.frame(125.);
    }
    assert_eq!(h.phase(), Some("approach"), "{}", text(&h));
    h.press(Space);
    h.frame(6.);
    go(&mut h, 1);
    assert!(matches!(
        h.app.ctx.game.book.run.desk,
        Some(Desk::Credit(_))
    ));
    h
}

fn resume(bytes: Vec<u8>) -> Game {
    let mut h = Game::new(World::default(), Load(bytes));
    go(&mut h, 1);
    h
}

fn row(h: &mut Game, name: &str) {
    for _ in 0..12 {
        if h.app
            .top_lines()
            .iter()
            .any(|s| s.starts_with(&format!("> {name}")))
        {
            go(h, 1);
            return;
        }
        h.press(Down);
    }
    panic!("Could not select {name}: {}", text(h));
}

#[test]
fn resume_rejects_enter_and_pad_mashing_but_remapped_review_commits() {
    let mut before = sydney();
    let bytes = take(&mut before);
    let mut h = resume(bytes.clone());
    h.connect_pad();
    for _ in 0..8 {
        go(&mut h, 1);
        h.send(InputEvent::key_up(Return));
        h.send(InputEvent::button(Pad::A));
        h.send(InputEvent::button_up(Pad::A));
    }
    assert_eq!(take(&mut h), bytes);
    assert!(
        text(&h).contains("reviews the highlighted choice"),
        "{}",
        text(&h)
    );
    h.app
        .ctx
        .bindings
        .set_chord(Control::Repeat, Chord::plain(Q));
    h.app
        .ctx
        .bindings
        .set_chord(Control::Choose, Chord::plain(K));
    h.press(F1);
    assert!(h.spoken().last().unwrap().contains("Q reviews"));
    h.press(Q);
    h.press(K);
    assert!(matches!(h.app.ctx.game.book.run.desk, Some(Desk::Filed(b)) if !b.second));
    assert_eq!(h.phase(), Some("road"));
}

#[test]
fn replacing_a_run_defaults_to_no_with_keyboard_or_controller() {
    let mut before = sydney();
    let bytes = take(&mut before);
    let mut h = Game::new(World::default(), Load(bytes.clone()));
    h.connect_pad();
    assert!(!text(&h).contains("Auckland to Sydney"));
    row(&mut h, "New game");
    assert!(text(&h).contains("> No"));
    for _ in 0..8 {
        go(&mut h, 1);
        h.send(InputEvent::button(Pad::A));
        h.send(InputEvent::button_up(Pad::A));
    }
    assert_eq!(take(&mut h), bytes);
}

#[test]
fn workshop_practice_preserves_the_active_trip() {
    let mut h = sydney();
    let checkpoint = take(&mut h);
    h.press(Escape);
    row(&mut h, "Return to the title");
    row(&mut h, "Santa's workshop");
    h.press(Up);
    assert!(text(&h).contains("Auckland to Sydney practice ride"));
    h.press(Return);
    assert_eq!(h.phase(), Some("welcome"));
    assert!(h.app.ctx.game.book.run.chapter);
    h.press(Return);
    h.press(Escape);
    assert!(text(&h).contains("Auckland to Sydney practice ride"));
    h.press(Escape);
    row(&mut h, "Continue");
    assert_eq!(take(&mut h), checkpoint);
    assert!(!h.app.ctx.game.book.run.chapter);
}

#[test]
fn help_reads_one_line_and_restores_title_focus() {
    let mut h = Game::new(World::default(), Title::default());
    row(&mut h, "Help");
    assert!(text(&h).contains("> Getting started"));
    h.clear();
    h.press(Down);
    assert_eq!(h.spoken().last().unwrap(), "Choose New game to begin.");
    h.press(Down);
    assert_eq!(h.spoken().last().unwrap(), "Pip explains how to ride and make your first delivery.");
    h.press(Right);
    assert_eq!(h.spoken().last().unwrap(), "Riding");
    h.app.ctx.bindings.set_chord(Control::Faster, Chord::plain(Q));
    h.press(F1);
    assert!(h.spoken().last().unwrap().contains("Q and"));
    h.connect_pad();
    h.send(InputEvent::button(Pad::DPadDown));
    h.send(InputEvent::button_up(Pad::DPadDown));
    assert_eq!(h.spoken().last().unwrap(), "The bike steers itself.");
    h.send(InputEvent::button(Pad::B));
    assert!(text(&h).contains("> Help"));
}

#[test]
fn journal_categories_report_counts_and_remember_the_open_page() {
    let mut world = World::default();
    world.book.cards = vec![santas_world_tour::City::Auckland, santas_world_tour::City::Sydney];
    let mut h = Game::new(world, Title::default());
    row(&mut h, "Travel journal");
    h.press(S);
    assert!(text(&h).contains("Journal categories"));
    h.press(Down);
    assert!(text(&h).contains("Postcards. 2 entries."));
    h.press(Return);
    h.press(Right);
    assert!(h.spoken().last().unwrap().contains("Postcards. 2 of 2. Sydney"));
    h.press(R);
    assert!(h.spoken().last().unwrap().contains("Opera House"));
    h.press(Escape);
    row(&mut h, "Travel journal");
    assert!(text(&h).contains("Postcards. 2 of 2."));
}

#[test]
fn asian_fork_names_the_immediate_choices_without_revealing_reconnections() {
    use santas_world_tour::{City, Page};
    for compass in [false, true] {
        let mut world = World::default();
        world.book.start(false);
        world.book.album.compass = compass;
        let run = &mut world.book.run;
        run.at = City::Manila;
        run.visited.push(City::Manila);
        run.target = City::Manila;
        run.change(Page::Route);
        let mut h = Game::new(world, Title::default());
        h.press(Return);
        for (dest, direction) in [("Istanbul", "Northern route"), ("Nairobi", "Southern route")] {
            for output in [text(&h), h.spoken().last().unwrap().clone()] {
                assert!(output.contains(dest) && output.contains(direction) && output.contains("kilometres"));
                assert_eq!(output.contains("Bearing"), compass);
                assert!(!output.contains("Honolulu") && !output.contains("Maia"));
            }
            h.press(Right);
        }
    }
}


#[test]
fn blocked_write_retry_and_title_quit_use_the_same_safe_default() {
    let mut before = sydney();
    let old = take(&mut before);
    let mut h = resume(old.clone());
    let path = h.app.ctx.vault.dir().join(SLOT);
    let old_file = path.with_extension("backup");
    fs::rename(&path, &old_file).unwrap();
    fs::create_dir(&path).unwrap();
    h.press(Right);
    go(&mut h, 1);
    assert_eq!(h.phase(), Some("road"));
    for key in [S, R] {
        h.clear();
        h.press(key);
        let said = h.spoken().join(" ");
        assert!(said.contains("Saving unavailable.") && said.contains("Last safe point. Sydney"));
    }
    h.press(Escape);
    assert!(text(&h).contains("Last safe point. Sydney"));
    row(&mut h, "Quit");
    assert!(text(&h).contains("> Keep the game open"));
    go(&mut h, 1);
    assert!(h.app.ctx.running);
    row(&mut h, "Return to the title");
    assert!(text(&h).contains("Continue this session only"));
    row(&mut h, "Quit");
    assert!(text(&h).contains("> Keep the game open"));
    row(&mut h, "Retry saving");
    assert!(h.app.ctx.running && h.app.ctx.game.save_failed);
    assert_eq!(fs::read(&old_file).unwrap(), old);
    fs::remove_dir(&path).unwrap();
    fs::rename(&old_file, &path).unwrap();
    row(&mut h, "Retry saving");
    assert!(!h.app.ctx.game.save_failed);
    let saved = take(&mut h);
    assert_ne!(saved, old);
    assert_eq!(resume(saved).phase(), Some("road"));
    row(&mut h, "Quit");
    assert!(!h.app.ctx.running);
}

#[test]
fn damaged_save_and_missing_checkpoint_require_deliberate_exit() {
    for damaged in [false, true] {
        let mut h = if damaged {
            Game::new(World::default(), Load(b"{bad".to_vec()))
        } else {
            Game::new(World::default(), Title::default())
        };
        let path = h.app.ctx.vault.dir().join(SLOT);
        if !damaged {
            fs::create_dir(&path).unwrap();
        }
        go(&mut h, 1);
        assert_ne!(h.app.ctx.game.book, Book::default());
        h.press(Escape);
        row(&mut h, "Quit");
        assert!(text(&h).contains("There is no readable saved trip"));
        assert!(text(&h).contains("> Keep the game open"));
        row(&mut h, "Quit and lose the unsaved progress");
        assert!(!h.app.ctx.running);
        Ride::on_exit(&mut h.app.ctx);
        if damaged {
            assert_eq!(fs::read(&path).unwrap(), b"{bad");
        }
    }
}
