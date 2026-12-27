//! Pure controller mapping: no I/O, so every rule here is unit tested.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Button {
    A,
    B,
    X,
    Y,
    Lb,
    Rb,
    Menu,
    View,
    Home,
    L3,
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Axis {
    Lx,
    Ly,
    Rx,
    Ry,
    Lt,
    Rt,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Input {
    Button(Button, bool),
    /// Sticks -1..1 (y down), triggers 0..1.
    Axis(Axis, f64),
    /// Finger movement on the right pad, in pad widths (y down).
    Pad(f64, f64),
    /// Finger movement along the left pad, in pad heights (down is positive).
    Swipe(f64),
}

/// What the desktop is showing when an input arrives.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Context {
    pub overview: bool,
    pub fullscreen: bool,
    pub launcher: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Enter,
    Escape,
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouse {
    Left,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    Action(&'static str),
    Overview,
    ZoomWindow,
    SettleToggle,
    Tap(Key),
    Click(Mouse, bool),
    Point(f64, f64),
    /// Wheel notches, up is positive.
    Scroll(f64),
}

const DEADZONE: f64 = 0.15;
const TRIGGER_ON: f64 = 0.5;
const TRIGGER_OFF: f64 = 0.3;
/// Pixels for one swipe across the whole right pad.
const PAD_PIXELS: f64 = 700.0;
/// Wheel notches for one swipe along the whole left pad.
const SWIPE_NOTCHES: f64 = 10.0;

#[derive(Default)]
pub struct Mapper {
    /// Has touchpads for pointing and scrolling: then the right stick zooms without LB.
    pub has_pad: bool,
    shift: bool,
    left: (f64, f64),
    right: (f64, f64),
    lt: bool,
    rt: bool,
}

/// Radial deadzone with a squared response, so small tilts are precise.
pub fn curve((x, y): (f64, f64)) -> (f64, f64) {
    let len = x.hypot(y);
    if len <= DEADZONE {
        return (0.0, 0.0);
    }
    let t = ((len.min(1.0) - DEADZONE) / (1.0 - DEADZONE)).powi(2);
    (x / len * t, y / len * t)
}

impl Mapper {
    pub fn pan(&self) -> (f64, f64) {
        curve(self.left)
    }
    /// Zoom speed, in is positive. Independent of the pointer, and of what is under it.
    pub fn zoom(&self) -> f64 {
        if self.has_pad || self.shift {
            -curve((0.0, self.right.1)).1
        } else {
            0.0
        }
    }
    /// The right stick points only where no touchpad can.
    pub fn point(&self) -> (f64, f64) {
        if self.has_pad || self.shift {
            (0.0, 0.0)
        } else {
            curve(self.right)
        }
    }
    /// A stick is tilted, so the main loop has to tick.
    pub fn moving(&self) -> bool {
        self.pan() != (0.0, 0.0) || self.point() != (0.0, 0.0) || self.zoom() != 0.0
    }
    /// The hand is doing something: the view must not settle.
    pub fn busy(&self) -> bool {
        self.moving() || self.lt || self.rt || self.shift
    }

    /// Forget everything held, for a lost device or focus. Releases held clicks.
    pub fn reset(&mut self) -> Vec<Out> {
        let mut out = vec![];
        if self.rt {
            out.push(Out::Click(Mouse::Left, false));
        }
        if self.lt {
            out.push(Out::Click(Mouse::Right, false));
        }
        *self = Mapper {
            has_pad: self.has_pad,
            ..Default::default()
        };
        out
    }

    pub fn input(&mut self, input: Input, cx: Context) -> Vec<Out> {
        // A fullscreen app, usually a game, owns the controller. Only Home is ours.
        if cx.fullscreen {
            return match input {
                Input::Button(Button::Home, true) => vec![Out::Action("toggle-fullscreen")],
                _ => vec![],
            };
        }
        match input {
            Input::Axis(a, v) => self.axis(a, v),
            Input::Pad(x, y) => vec![Out::Point(x * PAD_PIXELS, y * PAD_PIXELS)],
            Input::Swipe(y) => vec![Out::Scroll(-y * SWIPE_NOTCHES)],
            Input::Button(Button::Lb, down) => {
                self.shift = down;
                vec![]
            }
            Input::Button(b, true) => self.press(b, cx),
            Input::Button(_, false) => vec![],
        }
    }

    fn axis(&mut self, a: Axis, v: f64) -> Vec<Out> {
        match a {
            Axis::Lx => self.left.0 = v,
            Axis::Ly => self.left.1 = v,
            Axis::Rx => self.right.0 = v,
            Axis::Ry => self.right.1 = v,
            Axis::Lt => return trigger(&mut self.lt, v, Mouse::Right),
            Axis::Rt => return trigger(&mut self.rt, v, Mouse::Left),
        }
        vec![]
    }

    fn press(&mut self, b: Button, cx: Context) -> Vec<Out> {
        // Arrow keys for the app: always in the launcher, elsewhere while LB is held.
        let arrows = cx.launcher || self.shift;
        let out = match b {
            Button::Up if arrows => Out::Tap(Key::Up),
            Button::Down if arrows => Out::Tap(Key::Down),
            Button::Left if arrows => Out::Tap(Key::Left),
            Button::Right if arrows => Out::Tap(Key::Right),
            Button::Up => Out::Action("center-nearest up"),
            Button::Down => Out::Action("center-nearest down"),
            Button::Left => Out::Action("center-nearest left"),
            Button::Right => Out::Action("center-nearest right"),
            Button::B if self.shift => Out::Action("close-window"),
            Button::X if self.shift => Out::Action("maximize-window"),
            Button::A | Button::B if cx.overview && !cx.launcher => Out::Overview,
            Button::A => Out::Tap(Key::Enter),
            Button::B => Out::Tap(Key::Escape),
            Button::Y => Out::Overview,
            Button::View => Out::ZoomWindow,
            Button::Menu if cx.launcher => Out::Tap(Key::Escape),
            Button::Menu => Out::Action("exec-launcher"),
            Button::Rb => Out::Action("cycle-windows forward"),
            Button::Home => Out::Action("home-toggle"),
            Button::L3 => Out::SettleToggle,
            // X alone is kept for the on-screen keyboard.
            Button::X | Button::Lb => return vec![],
        };
        vec![out]
    }
}

fn trigger(held: &mut bool, v: f64, button: Mouse) -> Vec<Out> {
    let now = if *held {
        v > TRIGGER_OFF
    } else {
        v > TRIGGER_ON
    };
    if now == *held {
        return vec![];
    }
    *held = now;
    vec![Out::Click(button, now)]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn press(m: &mut Mapper, b: Button, cx: Context) -> Vec<Out> {
        m.input(Input::Button(b, true), cx)
    }
    const DESK: Context = Context {
        overview: false,
        fullscreen: false,
        launcher: false,
    };

    #[test]
    fn dpad_moves_focus_and_becomes_arrows_in_the_launcher_or_with_lb() {
        let mut m = Mapper::default();
        assert_eq!(
            press(&mut m, Button::Left, DESK),
            [Out::Action("center-nearest left")]
        );
        let launcher = Context {
            launcher: true,
            ..DESK
        };
        assert_eq!(press(&mut m, Button::Left, launcher), [Out::Tap(Key::Left)]);
        press(&mut m, Button::Lb, DESK);
        assert_eq!(press(&mut m, Button::Left, DESK), [Out::Tap(Key::Left)]);
        m.input(Input::Button(Button::Lb, false), DESK);
        assert_eq!(
            press(&mut m, Button::Left, DESK),
            [Out::Action("center-nearest left")]
        );
    }

    #[test]
    fn a_enters_the_window_from_the_overview_and_is_enter_elsewhere() {
        let mut m = Mapper::default();
        assert_eq!(
            press(
                &mut m,
                Button::A,
                Context {
                    overview: true,
                    ..DESK
                }
            ),
            [Out::Overview]
        );
        assert_eq!(press(&mut m, Button::A, DESK), [Out::Tap(Key::Enter)]);
        let both = Context {
            overview: true,
            launcher: true,
            ..DESK
        };
        assert_eq!(press(&mut m, Button::A, both), [Out::Tap(Key::Enter)]);
    }

    #[test]
    fn a_plain_b_never_closes_a_window() {
        let mut m = Mapper::default();
        assert_eq!(press(&mut m, Button::B, DESK), [Out::Tap(Key::Escape)]);
        press(&mut m, Button::Lb, DESK);
        assert_eq!(
            press(&mut m, Button::B, DESK),
            [Out::Action("close-window")]
        );
    }

    #[test]
    fn a_fullscreen_game_owns_everything_but_home() {
        let mut m = Mapper::default();
        let game = Context {
            fullscreen: true,
            ..DESK
        };
        for b in [Button::A, Button::Y, Button::Menu, Button::Left, Button::Lb] {
            assert!(press(&mut m, b, game).is_empty());
        }
        m.input(Input::Axis(Axis::Lx, 1.0), game);
        assert!(!m.moving());
        assert_eq!(
            press(&mut m, Button::Home, game),
            [Out::Action("toggle-fullscreen")]
        );
    }

    #[test]
    fn triggers_click_once_with_hysteresis_and_reset_releases() {
        let mut m = Mapper::default();
        assert_eq!(
            m.input(Input::Axis(Axis::Rt, 0.6), DESK),
            [Out::Click(Mouse::Left, true)]
        );
        assert!(m.input(Input::Axis(Axis::Rt, 0.4), DESK).is_empty());
        assert!(m.busy());
        assert_eq!(m.reset(), [Out::Click(Mouse::Left, false)]);
        assert!(!m.busy() && m.reset().is_empty());
    }

    #[test]
    fn stick_noise_is_ignored_and_full_tilt_is_full_speed() {
        assert_eq!(curve((0.1, -0.1)), (0.0, 0.0));
        let (x, y) = curve((1.0, 0.0));
        assert!((x - 1.0).abs() < 1e-9 && y == 0.0);
        let (x, y) = curve((1.0, 1.0));
        assert!((x.hypot(y) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn right_stick_zooms_with_touchpads_and_points_without() {
        let mut m = Mapper {
            has_pad: true,
            ..Default::default()
        };
        m.input(Input::Axis(Axis::Ry, -1.0), DESK);
        assert_eq!((m.zoom(), m.point()), (1.0, (0.0, 0.0)));
        m.has_pad = false;
        assert_eq!((m.zoom(), m.point()), (0.0, (0.0, -1.0)));
        press(&mut m, Button::Lb, DESK);
        assert_eq!((m.zoom(), m.point()), (1.0, (0.0, 0.0)));
    }

    #[test]
    fn swiping_up_scrolls_up() {
        let mut m = Mapper::default();
        assert_eq!(m.input(Input::Swipe(-0.5), DESK), [Out::Scroll(5.0)]);
    }
}
