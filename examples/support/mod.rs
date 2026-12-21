pub fn key(arg: &str) -> hearken::Key {
    use hearken::Key::*;
    match arg {
        "enter" => Return,
        "space" => Space,
        "left" => Left,
        "right" => Right,
        "up" => Up,
        "down" => Down,
        "esc" => Escape,
        "f1" => F1,
        "f2" => F2,
        "r" => R,
        "s" => S,
        "j" => J,
        "v" => V,
        "a" => A,
        _ => panic!("unknown key {arg}"),
    }
}

pub fn press(h: &mut hearken::Headless<santas_world_tour::Ride>, arg: &str) {
    if arg == "confirm" {
        h.press(hearken::Key::R);
        h.press(hearken::Key::Return);
    } else {
        h.press(key(arg));
    }
}
