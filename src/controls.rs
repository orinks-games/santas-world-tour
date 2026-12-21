use hearken::{Action, Chord, ControllerButton as Pad, Key, PadChord};

macro_rules! actions {
    ($($name:ident, $key:ident $(| $other:ident)?, $pad:ident $(| $extra:ident)?, $label:literal;)+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Control { $($name,)+ }
        impl Action for Control {
            fn all() -> &'static [Self] { &[$(Self::$name,)+] }
            fn id(self) -> &'static str {
                match self { $(Self::$name => stringify!($name),)+ }
            }
            fn label(self) -> &'static str {
                match self { $(Self::$name => $label,)+ }
            }
            fn default_keys(self) -> &'static [Chord] {
                match self { $(Self::$name => const { &[Chord::plain(Key::$key) $(, Chord::plain(Key::$other))?] },)+ }
            }
            fn default_pad(self) -> &'static [PadChord] {
                match self { $(Self::$name => const { &[PadChord::plain(Pad::$pad) $(, PadChord::plain(Pad::$extra))?] },)+ }
            }
        }
    };
}

actions! {
    Choose, Return | KpEnter, A, "Choose or skip travel";
    Previous, Left, DPadLeft, "Previous choice";
    Next, Right, DPadRight, "Next choice";
    Faster, Up, DPadUp, "Cruise faster";
    Slower, Down, DPadDown, "Cruise slower";
    Fly, Space, X, "Take off, land, leave a stop or use a special action";
    Status, S, Y, "Location and objective";
    Read, V, RightTrigger | Paddle1, "Read a letter, ask Pip or play a sound";
    Repeat, R, LeftShoulder, "Repeat";
    Level, A, LeftStick, "Change altitude or visit a side story";
    Journal, J, RightStick, "Travel journal";
}
