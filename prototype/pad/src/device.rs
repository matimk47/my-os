//! Game controllers through evdev. Several may be connected; they act as one.
use crate::map::{Axis, Button, Input};
use evdev::{AbsoluteAxisCode as Abs, Device, EventSummary, KeyCode as K};
use nix::sys::inotify::{AddWatchFlags, InitFlags, Inotify};
use std::collections::HashMap;
use std::io::{ErrorKind, Result};
use std::os::fd::{AsFd, BorrowedFd};

struct Pad {
    dev: Device,
    range: HashMap<u16, (f64, f64)>,
    /// Steam-style touchpads: HAT0/HAT1 are the pads and HAT2 the triggers, not a d-pad.
    steam: bool,
    left: Touch,
    right: Touch,
    hat: (i32, i32),
}

pub struct Devices {
    pads: HashMap<std::path::PathBuf, Pad>,
    watch: Inotify,
    grabbed: bool,
}

impl Devices {
    pub fn new() -> Result<Devices> {
        let watch = Inotify::init(InitFlags::IN_NONBLOCK | InitFlags::IN_CLOEXEC)?;
        // ATTRIB too: udev grants access a moment after the node appears.
        watch.add_watch(
            "/dev/input",
            AddWatchFlags::IN_CREATE | AddWatchFlags::IN_ATTRIB,
        )?;
        let mut d = Devices {
            pads: HashMap::new(),
            watch,
            grabbed: false,
        };
        d.scan();
        Ok(d)
    }
    pub fn fds(&self) -> impl Iterator<Item = BorrowedFd<'_>> {
        std::iter::once(self.watch.as_fd()).chain(self.pads.values().map(|p| p.dev.as_fd()))
    }
    pub fn has_touchpad(&self) -> bool {
        self.pads.values().any(|p| p.steam)
    }

    /// Keep other programs from also seeing the controller while the canvas has it.
    pub fn grab(&mut self, on: bool) {
        if on == self.grabbed {
            return;
        }
        self.grabbed = on;
        for p in self.pads.values_mut() {
            p.set_grab(on);
        }
    }

    fn scan(&mut self) {
        for (path, dev) in evdev::enumerate() {
            if self.pads.contains_key(&path) {
                continue;
            }
            let is_pad = dev
                .supported_keys()
                .is_some_and(|k| k.contains(K::BTN_SOUTH) && k.contains(K::BTN_START))
                && dev
                    .supported_absolute_axes()
                    .is_some_and(|a| a.contains(Abs::ABS_X));
            if !is_pad || dev.set_nonblocking(true).is_err() {
                continue;
            }
            let range: HashMap<_, _> = dev
                .get_absinfo()
                .into_iter()
                .flatten()
                .map(|(c, i)| (c.0, (i.minimum() as f64, i.maximum() as f64)))
                .collect();
            let steam =
                range.contains_key(&Abs::ABS_HAT1X.0) && range.contains_key(&Abs::ABS_HAT2X.0);
            eprintln!(
                "pad: using {} ({})",
                dev.name().unwrap_or("controller"),
                path.display()
            );
            let mut p = Pad {
                dev,
                range,
                steam,
                left: Touch::default(),
                right: Touch::default(),
                hat: (0, 0),
            };
            if self.grabbed {
                p.set_grab(true);
            }
            self.pads.insert(path, p);
        }
    }

    /// Read everything pending. `lost` is true if a controller went away.
    pub fn read(&mut self) -> (Vec<Input>, bool) {
        let mut added = false;
        while self.watch.read_events().is_ok_and(|e| !e.is_empty()) {
            added = true;
        }
        if added {
            self.scan();
        }
        let mut out = vec![];
        let before = self.pads.len();
        self.pads.retain(|path, p| {
            let alive = p.read(&mut out);
            if !alive {
                eprintln!("pad: lost {}", path.display());
            }
            alive
        });
        (out, self.pads.len() < before)
    }
}

impl Pad {
    fn set_grab(&mut self, on: bool) {
        let r = if on {
            self.dev.grab()
        } else {
            self.dev.ungrab()
        };
        if let Err(e) = r {
            eprintln!("pad: cannot change exclusive use: {e}");
        }
    }

    fn read(&mut self, out: &mut Vec<Input>) -> bool {
        loop {
            let events: Vec<_> = match self.dev.fetch_events() {
                Ok(e) => e.collect(),
                Err(e) if e.kind() == ErrorKind::WouldBlock => return true,
                Err(_) => return false,
            };
            for e in events {
                match e.destructure() {
                    EventSummary::Key(_, k, v) if v < 2 => {
                        out.extend(button(k).map(|b| Input::Button(b, v == 1)))
                    }
                    EventSummary::AbsoluteAxis(_, a, v) => self.axis(a, v, out),
                    EventSummary::Synchronization(..) => self.touched(out),
                    _ => {}
                }
            }
        }
    }

    fn axis(&mut self, a: Abs, v: i32, out: &mut Vec<Input>) {
        let (lo, hi) = self.range.get(&a.0).copied().unwrap_or((-1.0, 1.0));
        let unit = (v as f64 - lo) / (hi - lo).max(1.0);
        let stick = unit * 2.0 - 1.0;
        match a {
            Abs::ABS_X => out.push(Input::Axis(Axis::Lx, stick)),
            Abs::ABS_Y => out.push(Input::Axis(Axis::Ly, stick)),
            Abs::ABS_RX => out.push(Input::Axis(Axis::Rx, stick)),
            Abs::ABS_RY => out.push(Input::Axis(Axis::Ry, stick)),
            Abs::ABS_HAT2Y if self.steam => out.push(Input::Axis(Axis::Lt, unit)),
            Abs::ABS_HAT2X if self.steam => out.push(Input::Axis(Axis::Rt, unit)),
            Abs::ABS_Z if !self.steam => out.push(Input::Axis(Axis::Lt, unit)),
            Abs::ABS_RZ if !self.steam => out.push(Input::Axis(Axis::Rt, unit)),
            Abs::ABS_HAT0X if self.steam => self.left.at.0 = v,
            Abs::ABS_HAT0Y if self.steam => self.left.at.1 = v,
            Abs::ABS_HAT1X if self.steam => self.right.at.0 = v,
            Abs::ABS_HAT1Y if self.steam => self.right.at.1 = v,
            Abs::ABS_HAT0X if !self.steam => {
                hat(self.hat.0, v, Button::Left, Button::Right, out);
                self.hat.0 = v;
            }
            Abs::ABS_HAT0Y if !self.steam => {
                hat(self.hat.1, v, Button::Up, Button::Down, out);
                self.hat.1 = v;
            }
            _ => {}
        }
    }

    fn touched(&mut self, out: &mut Vec<Input>) {
        if let Some((x, y)) = self.right.moved() {
            out.push(Input::Pad(x, y));
        }
        if let Some((_, y)) = self.left.moved()
            && y != 0.0
        {
            out.push(Input::Swipe(y));
        }
    }
}

/// A touchpad. It reports where the finger is, and exactly (0, 0) without one.
#[derive(Default)]
struct Touch {
    at: (i32, i32),
    last: Option<(i32, i32)>,
}

impl Touch {
    /// Movement since the last report, in pad widths, y down.
    fn moved(&mut self) -> Option<(f64, f64)> {
        let now = (self.at != (0, 0)).then_some(self.at);
        let (a, b) = (std::mem::replace(&mut self.last, now)?, now?);
        // The kernel does not flip the pads' y axis as it does the sticks', so up is positive.
        (a != b).then(|| ((b.0 - a.0) as f64 / 65534.0, (a.1 - b.1) as f64 / 65534.0))
    }
}

fn hat(old: i32, new: i32, minus: Button, plus: Button, out: &mut Vec<Input>) {
    if old == new {
        return;
    }
    if old != 0 {
        out.push(Input::Button(if old < 0 { minus } else { plus }, false));
    }
    if new != 0 {
        out.push(Input::Button(if new < 0 { minus } else { plus }, true));
    }
}

fn button(k: K) -> Option<Button> {
    Some(match k {
        K::BTN_SOUTH => Button::A,
        K::BTN_EAST => Button::B,
        // Linux names these by letter: BTN_X is NORTH and BTN_Y is WEST, on Xbox and Steam pads alike.
        K::BTN_NORTH => Button::X,
        K::BTN_WEST => Button::Y,
        K::BTN_TL => Button::Lb,
        K::BTN_TR => Button::Rb,
        K::BTN_START => Button::Menu,
        K::BTN_SELECT => Button::View,
        K::BTN_MODE => Button::Home,
        K::BTN_THUMBL => Button::L3,
        K::BTN_DPAD_UP => Button::Up,
        K::BTN_DPAD_DOWN => Button::Down,
        K::BTN_DPAD_LEFT => Button::Left,
        K::BTN_DPAD_RIGHT => Button::Right,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hat_releases_the_old_direction_before_pressing_the_new() {
        let mut o = vec![];
        hat(-1, 1, Button::Left, Button::Right, &mut o);
        assert_eq!(
            o,
            [
                Input::Button(Button::Left, false),
                Input::Button(Button::Right, true)
            ]
        );
    }
    #[test]
    fn letters_match_the_kernel_codes() {
        assert_eq!(button(K(0x133)), Some(Button::X));
        assert_eq!(button(K(0x134)), Some(Button::Y));
    }
    #[test]
    fn landing_a_finger_does_not_jump() {
        let mut t = Touch {
            at: (30000, 30000),
            last: None,
        };
        assert_eq!(t.moved(), None);
        t.at.1 = 0;
        assert!(t.moved().unwrap().1 > 0.4);
        t.at = (0, 0);
        assert_eq!(t.moved(), None);
        t.at = (-30000, 0);
        assert_eq!(t.moved(), None);
    }
}
