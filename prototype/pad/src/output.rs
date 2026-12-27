//! Keys go straight to DriftWM as a Wayland virtual keyboard. DriftWM has no virtual pointer,
//! so pointing uses a kernel mouse, which moves the pointer of the whole desktop it runs in.
use crate::map::{Key, Mouse};
use evdev::uinput::VirtualDevice;
use evdev::{AttributeSet, EventType, InputEvent, KeyCode, RelativeAxisCode as Rel};
use nix::sys::memfd::{MemFdCreateFlag, memfd_create};
use std::io::{Error, Result, Write};
use std::os::fd::AsFd;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{
    wl_keyboard::KeymapFormat,
    wl_registry::WlRegistry,
    wl_seat::{self, WlSeat},
};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1,
    zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
};

const KEYMAP: &str = r#"xkb_keymap {
 xkb_keycodes { include "evdev+aliases(qwerty)" };
 xkb_types { include "complete" };
 xkb_compat { include "complete" };
 xkb_symbols { include "pc+us+inet(evdev)" };
};"#;

struct Globals;
impl Dispatch<WlRegistry, GlobalListContents> for Globals {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: <WlRegistry as wayland_client::Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
impl Dispatch<WlSeat, ()> for Globals {
    fn event(
        _: &mut Self,
        _: &WlSeat,
        _: wl_seat::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
delegate_noop!(Globals: ZwpVirtualKeyboardManagerV1);
delegate_noop!(Globals: ZwpVirtualKeyboardV1);

pub struct Keyboard {
    keyboard: ZwpVirtualKeyboardV1,
    queue: EventQueue<Globals>,
    time: u32,
}

impl Keyboard {
    pub fn new() -> Result<Keyboard> {
        let conn = Connection::connect_to_env().map_err(Error::other)?;
        let (globals, mut queue) = registry_queue_init::<Globals>(&conn).map_err(Error::other)?;
        let qh = queue.handle();
        let seat: WlSeat = globals.bind(&qh, 1..=1, ()).map_err(Error::other)?;
        let manager: ZwpVirtualKeyboardManagerV1 =
            globals.bind(&qh, 1..=1, ()).map_err(Error::other)?;
        let keyboard = manager.create_virtual_keyboard(&seat, &qh, ());
        let mut file = std::fs::File::from(memfd_create(c"keymap", MemFdCreateFlag::MFD_CLOEXEC)?);
        file.write_all(KEYMAP.as_bytes())?;
        file.write_all(&[0])?;
        keyboard.keymap(
            KeymapFormat::XkbV1 as u32,
            file.as_fd(),
            KEYMAP.len() as u32 + 1,
        );
        queue.roundtrip(&mut Globals).map_err(Error::other)?;
        Ok(Keyboard {
            keyboard,
            queue,
            time: 0,
        })
    }
    pub fn tap(&mut self, key: Key) -> Result<()> {
        let code = match key {
            Key::Escape => 1,
            Key::Enter => 28,
            Key::Up => 103,
            Key::Left => 105,
            Key::Right => 106,
            Key::Down => 108,
        };
        for pressed in [1, 0] {
            self.time += 1;
            self.keyboard.key(self.time, code, pressed);
        }
        self.queue
            .roundtrip(&mut Globals)
            .map(drop)
            .map_err(Error::other)
    }
}

/// Whole steps out of fractional movement, keeping the rest.
#[derive(Default)]
struct Steps(f64);
impl Steps {
    fn take(&mut self, by: f64) -> i32 {
        self.0 += by;
        let n = self.0.trunc();
        self.0 -= n;
        n as i32
    }
}

pub struct Pointer {
    dev: VirtualDevice,
    x: Steps,
    y: Steps,
    scroll: Steps,
}

impl Pointer {
    pub fn new() -> Result<Pointer> {
        let keys: AttributeSet<_> = [KeyCode::BTN_LEFT, KeyCode::BTN_RIGHT]
            .into_iter()
            .collect();
        let rel: AttributeSet<_> = [
            Rel::REL_X,
            Rel::REL_Y,
            Rel::REL_WHEEL,
            Rel::REL_WHEEL_HI_RES,
        ]
        .into_iter()
        .collect();
        let dev = VirtualDevice::builder()?
            .name("my-os pad pointer")
            .with_keys(&keys)?
            .with_relative_axes(&rel)?
            .build()?;
        Ok(Pointer {
            dev,
            x: Steps::default(),
            y: Steps::default(),
            scroll: Steps::default(),
        })
    }
    fn rel(&mut self, axis: Rel, n: i32) -> Result<()> {
        if n == 0 {
            return Ok(());
        }
        self.dev
            .emit(&[InputEvent::new(EventType::RELATIVE.0, axis.0, n)])
    }
    pub fn point(&mut self, dx: f64, dy: f64) -> Result<()> {
        let (x, y) = (self.x.take(dx), self.y.take(dy));
        self.rel(Rel::REL_X, x)?;
        self.rel(Rel::REL_Y, y)
    }
    /// Positive is up, in wheel notches.
    pub fn scroll(&mut self, notches: f64) -> Result<()> {
        let n = self.scroll.take(notches * 120.0);
        self.rel(Rel::REL_WHEEL_HI_RES, n)
    }
    pub fn click(&mut self, m: Mouse, down: bool) -> Result<()> {
        let k = match m {
            Mouse::Left => KeyCode::BTN_LEFT,
            Mouse::Right => KeyCode::BTN_RIGHT,
        };
        self.dev
            .emit(&[InputEvent::new(EventType::KEY.0, k.0, down as i32)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slow_movement_adds_up() {
        let mut s = Steps::default();
        let total: i32 = (0..10).map(|_| s.take(0.3)).sum();
        assert!((2..=3).contains(&total));
        assert_eq!(Steps::default().take(-1.7), -1);
    }
}
