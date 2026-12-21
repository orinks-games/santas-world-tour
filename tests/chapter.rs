mod support;

use santas_world_tour::{Book, City, Ride, Title, World};
use hearken::{
    Headless,
    Key::{self, *},
};

fn game() -> Headless<Ride> {
    Headless::new(World::default(), Title::default())
}
fn keys(h: &mut Headless<Ride>, seq: &[Key]) {
    for &k in seq {
        crate::support::key(h, k);
    }
}
fn contains(h: &Headless<Ride>, text: &str) {
    let lines = h.spoken().join(" ");
    assert!(lines.contains(text), "{text} missing from {lines}");
}
fn chapter(h: &mut Headless<Ride>) {
    *h = Headless::new(support::legacy_chapter(World::default()), Title::default());
    keys(h, &[Return]);
    assert_eq!(h.phase(), Some("welcome"));
}

#[test]
fn first_delivery_recovery_reunion_and_crossing() {
    let mut h = game();
    chapter(&mut h);
    contains(&h, "Polar Intelligence Pilot");
    keys(&mut h, &[Return, Return, Return, Up, Up, Up]);
    assert_eq!(h.app.ctx.game.book.run.speed, 4);
    h.frame(1.);
    h.press(Down);
    h.press(S);
    contains(&h, "Cruise 4");
    crate::support::key(&mut h, Return);
    assert_eq!(h.phase(), Some("letter"));
    contains(&h, "back garden");
    keys(&mut h, &[Return, Return]);
    contains(&h, "warm");
    keys(&mut h, &[Left, Return]);
    contains(&h, "boats");
    assert_eq!(h.phase(), Some("gift"));
    keys(&mut h, &[Left, Return, Return]);
    contains(&h, "goes inside");
    keys(&mut h, &[Right, Return]);
    contains(&h, "after tea");
    assert!(h.app.ctx.game.book.cards.is_empty());
    h.clear();
    keys(&mut h, &[Right, Return]);
    assert_eq!(h.phase(), Some("reunion"));
    h.frame(1.);
    assert!(h.played().iter().any(|x| x == "step_stone1"));
    assert!(!h.played().contains(&"bell".to_string()));
    h.frame(1.);
    let cues = h.played();
    let order = |s| cues.iter().position(|x| x == s).unwrap();
    assert!(order("step_stone1") < order("chest_open") && order("chest_open") < order("bell"));
    h.frame(6.);
    assert_eq!(h.phase(), Some("runway"));
    h.press(Space);
    h.frame(3.);
    assert_eq!(h.phase(), Some("lift"));
    assert_eq!(h.played().iter().filter(|k| *k == "spike_up").count(), 2);
    h.frame(5.);
    assert_eq!(h.phase(), Some("flight"));
    h.frame(60.);
    assert_eq!(h.phase(), Some("approach"));
    h.press(Space);
    assert_eq!(h.phase(), Some("landing"));
    h.frame(5.);
    assert_eq!(h.phase(), Some("postcard"));
    assert_eq!(h.app.ctx.game.book.cards, [City::Auckland, City::Sydney]);
    keys(&mut h, &[J, Right, Right]);
    contains(&h, "Opera House");
    keys(&mut h, &[Escape, Return, Return, Return, R, R]);
    assert_eq!(h.phase(), Some("ending"));
    assert_eq!(h.app.ctx.game.book.chapters, 1);
    crate::support::key(&mut h, Return);
    assert_eq!(h.app.top_name(), "christmas_ride_title");
    assert_eq!(h.app.depth(), 1);
}

#[test]
fn pause_resume_save_and_repeat_are_safe() {
    let mut h = game();
    chapter(&mut h);
    keys(&mut h, &[Return, Return, Return]);
    h.frame(8.5);
    let before = h.app.ctx.game.book.clone();
    h.press(Escape);
    assert_eq!(h.app.top_name(), "pause");
    h.frame(99.);
    assert_eq!(h.app.ctx.game.book, before);
    keys(&mut h, &[Down, Down, Down, Return]);
    assert_eq!(h.app.top_name(), "christmas_ride_title");
    let bytes = h.app.ctx.vault.read("ride.json").trusted().unwrap();
    assert_eq!(serde_json::from_slice::<Book>(&bytes).unwrap(), before);
    keys(&mut h, &[Down, Return, Escape, Up, Return]);
    assert_eq!(h.phase(), Some("road"));
    assert_eq!(h.app.ctx.game.book, before);
    h.frame(24.);
    assert_eq!(h.phase(), Some("letter"));
    h.press(F1);
    contains(&h, "Escape pauses");
    h.press(F2);
    h.press(R);
    contains(&h, "little gate");
    assert!(h.app.visual_scene().caption.contains("little gate"));
}

#[test]
fn snapshots_never_change_the_trip() {
    let mut h = game();
    chapter(&mut h);
    keys(&mut h, &[Return, Return, Return]);
    let before = h.app.ctx.game.book.clone();
    let still = h.app.visual_scene();
    assert!(still.shapes.len() > 100);
    assert_eq!(h.app.ctx.game.book, before);
    h.frame(1.);
    assert_ne!(h.app.visual_scene().shapes, still.shapes);
    h.app.ctx.settings.display.reduced_motion = true;
    let shapes = h.app.visual_scene().shapes;
    h.frame(1.);
    assert_eq!(h.app.visual_scene().shapes, shapes);
}

#[test]
fn title_menu_opens_settings_and_help() {
    let mut h = game();
    keys(&mut h, &[Down, Down, Return]);
    assert!(h.app.top_name().contains("settings"));
    keys(&mut h, &[Escape, Down, Return]);
    assert!(h.app.top_name().contains("help"));
}

#[test]
fn passing_ferry_and_lift_match_the_picture_and_bike_bus() {
    use hearken::{visuals::Shape, Bus, Game};
    let mix = Ride::sound();
    assert!(mix.duck_buses.contains(&Bus("motorbike")));
    let mut h = game();
    chapter(&mut h);
    keys(&mut h, &[Return, Return, Return]);
    let motor = h.sounds.channel_of("motor").unwrap();
    let get = |h: &Headless<Ride>, id| h.sounds.last_mix(id).unwrap();
    let normal = get(&h, motor).pitch;
    h.press(Up);
    h.frame(0.2);
    assert!(get(&h, motor).pitch > normal);
    h.press(Down);
    let at = |h: &mut Headless<Ride>, t: f64| h.frame(t - h.app.ctx.game.book.run.elapsed);
    at(&mut h, 10.95);
    assert!(!h.played().iter().any(|s| s == "ferry"));
    at(&mut h, 11.1);
    let horn = h.sounds.channel_of("ferry").unwrap();
    assert!(get(&h, horn).pan < 0.);
    assert!(h
        .app
        .visual_scene()
        .shapes
        .iter()
        .any(|shape| matches!(shape,
        Shape::Rect{x,y,w,..} if *x<150. && *y==415. && *w==216.)));
    keys(&mut h, &[Return, Return, Right, Return, Left, Return]);
    h.frame(7.);
    h.press(Space);
    let road = h.sounds.channel_of("road").unwrap();
    let motor = h.sounds.channel_of("motor").unwrap();
    let start = h.app.visual_scene();
    h.frame(2.65);
    assert_eq!(get(&h, road).gain, 0.);
    assert!(get(&h, motor).pitch > normal);
    assert_ne!(start.shapes, h.app.visual_scene().shapes);
    assert_eq!(h.played().iter().filter(|s| *s == "spike_up").count(), 2);
    h.app.ctx.settings.display.reduced_motion = true;
    let still = h.app.visual_scene().shapes;
    h.frame(2.);
    assert_eq!(h.app.visual_scene().shapes, still);
    h.frame(3.);
    let still = h.app.visual_scene().shapes;
    h.frame(38.);
    assert_eq!(h.app.visual_scene().shapes, still);
}
