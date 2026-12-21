//! A first trip uses real music commands. Important conversation and sound
//! puzzles get their own space. A second test samples the selection in music.rs.
use santas_world_tour::{Ride, Title, World};
use hearken::{Bus, Headless, Key::*};

#[test]
fn harbour_road_theme_survives_the_letter_and_pause_and_has_a_true_mute() {
    let mut h = Headless::<Ride>::new(World::default(), Title::default());
    for key in [Return, Return, Return, Return, R, Return] {
        h.press(key);
    }
    assert_eq!(h.phase(), Some("road"));
    let street = h.sounds.channel_of("first_street").unwrap();
    assert!(h.sounds.last_mix(street).unwrap().gain > 0.);
    h.press(Return);
    assert_eq!(h.phase(), Some("letter"));
    assert_eq!(h.sounds.channel_of("first_street"), Some(street));
    h.press(Escape);
    h.press(Escape);
    assert_eq!(h.sounds.channel_of("first_street"), Some(street));
    h.app.ctx.audio.set_bus_volume(Bus::MUSIC, 0.);
    h.frame(0.5);
    assert_eq!(h.sounds.last_mix(street).unwrap().gain, 0.);
    h.app.ctx.audio.set_bus_volume(Bus::MUSIC, 1.);
    h.frame(0.5);
    assert!(h.sounds.last_mix(street).unwrap().gain > 0.);
    assert_eq!(
        h.played()
            .iter()
            .filter(|clip| *clip == "first_street")
            .count(),
        1
    );
}
