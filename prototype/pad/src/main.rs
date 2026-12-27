//! Controller and canvas behaviour for DriftWM (ADR-007, ADR-008). See prototype/README.md.
//!
//! pad                                  run beside DriftWM
//! pad overview | zoom | settle-toggle  one action, for key bindings
//! pad --script                         read inputs from stdin instead of a controller, print pointer output
mod device;
mod drift;
mod host;
mod map;
mod output;

use device::Devices;
use drift::{Ipc, Point, State};
use host::Host;
use map::{Axis, Button, Context, Input, Mapper, Out};
use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use output::{Keyboard, Pointer};
use serde_json::Value;
use std::io::{Error, ErrorKind, Read, Result};
use std::os::fd::AsFd;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const TICK: Duration = Duration::from_millis(8);
const SETTLE: Duration = Duration::from_secs(1);
/// Screen pixels per second at full tilt.
const PAN_SPEED: f64 = 2600.0;
const POINT_SPEED: f64 = 1500.0;
/// Zoom at full tilt, as a power of e per second.
const ZOOM_SPEED: f64 = 1.5;
/// Letting go this close to 100% lands on it, where text is sharp.
const ZOOM_SNAP: f64 = 0.08;

fn settle_off() -> PathBuf {
    format!(
        "{}/driftwm/settle-off-{}",
        drift::runtime_dir(),
        drift::display()
    )
    .into()
}

fn settle_toggle() -> Result<()> {
    let flag = settle_off();
    if flag.exists() {
        std::fs::remove_file(flag)
    } else {
        std::fs::write(flag, "")
    }
}

fn main() -> Result<()> {
    let mut ipc =
        Ipc::connect().map_err(|e| Error::new(e.kind(), format!("cannot reach DriftWM: {e}")))?;
    match std::env::args().nth(1).as_deref() {
        Some("overview") => {
            let s = ipc.state()?;
            ipc.go(s.overview())
        }
        Some("zoom") => {
            let s = ipc.state()?;
            ipc.go(s.zoom_window())
        }
        Some("settle-toggle") => settle_toggle(),
        Some("--script") => App::new(ipc, None)?.script(),
        None => App::new(ipc, Some(Pointer::new()?))?.run(),
        Some(other) => Err(Error::new(
            ErrorKind::InvalidInput,
            format!("unknown command {other}"),
        )),
    }
}

struct App {
    ipc: Ipc,
    keyboard: Keyboard,
    /// `None` prints instead, for scripted tests.
    pointer: Option<Pointer>,
    mapper: Mapper,
    /// Where the stick has moved the view to, while it is tilted.
    pan: Option<Point>,
    zoom: f64,
    zooming: bool,
    /// Whether the current swipe scrolls an app, and when it last moved.
    scrolling: Option<(bool, Instant)>,
    last_tick: Instant,
    /// When the view last moved, and where the pointer was; cleared once settled.
    moved: Option<(Instant, Point)>,
    seen: (Point, f64),
    fullscreen: bool,
    windows: usize,
}

impl App {
    fn new(mut ipc: Ipc, pointer: Option<Pointer>) -> Result<App> {
        let s = ipc.state()?;
        Ok(App {
            ipc,
            keyboard: Keyboard::new()?,
            pointer,
            mapper: Mapper::default(),
            pan: None,
            zoom: s.zoom,
            zooming: false,
            scrolling: None,
            last_tick: Instant::now(),
            moved: None,
            seen: (s.camera, s.zoom),
            fullscreen: s.fullscreen,
            windows: s.windows.len(),
        })
    }

    fn run(mut self) -> Result<()> {
        let mut devices = Devices::new()?;
        let mut events = Events::new(Ipc::connect()?)?;
        let mut host = self.ipc.peer_pid().and_then(Host::new);
        let mut focused = host.as_ref().is_none_or(Host::focused);
        loop {
            devices.grab(focused && !self.fullscreen);
            self.mapper.has_pad = devices.has_touchpad();
            {
                let mut fds: Vec<_> = devices
                    .fds()
                    .chain([events.stream.as_fd()])
                    .chain(host.as_ref().map(Host::fd))
                    .map(|f| PollFd::new(f, PollFlags::POLLIN))
                    .collect();
                match poll(&mut fds, self.timeout()) {
                    Err(nix::errno::Errno::EINTR) => continue,
                    r => r?,
                };
            }
            if let Some(h) = &mut host {
                match h.changed() {
                    None => return Ok(()),
                    Some(false) => {}
                    Some(true) => {
                        let now = h.focused();
                        if focused && !now {
                            self.release()?;
                        }
                        focused = now;
                    }
                }
            }
            if !events.read(&mut self)? {
                return Ok(());
            }
            let (inputs, lost) = devices.read();
            if lost {
                self.release()?;
            }
            if focused {
                for i in inputs {
                    self.input(i)?;
                }
            }
            self.tick()?;
        }
    }

    /// Lines: `btn A 1`, `axis Lx 0.8`, `pad 0.1 0`, `swipe 0.1`, `touchpads 1`, `wait 300`.
    fn script(mut self) -> Result<()> {
        let mut events = Events::new(Ipc::connect()?)?;
        for line in std::io::stdin().lines() {
            let line = line?;
            let w: Vec<_> = line.split_whitespace().collect();
            let bad = || Error::new(ErrorKind::InvalidInput, line.clone());
            let num = |i: usize| w.get(i).and_then(|s| s.parse::<f64>().ok()).ok_or_else(bad);
            match w.first().copied() {
                Some("btn") => {
                    let b = button(w.get(1).copied()).ok_or_else(bad)?;
                    self.input(Input::Button(b, num(2)? != 0.0))?;
                }
                Some("axis") => {
                    let a = axis(w.get(1).copied()).ok_or_else(bad)?;
                    self.input(Input::Axis(a, num(2)?))?;
                }
                Some("pad") => self.input(Input::Pad(num(1)?, num(2)?))?,
                Some("swipe") => self.input(Input::Swipe(num(1)?))?,
                Some("touchpads") => self.mapper.has_pad = num(1)? != 0.0,
                Some("wait") => {
                    let end = Instant::now() + Duration::from_millis(num(1)? as u64);
                    while Instant::now() < end {
                        std::thread::sleep(TICK);
                        if !events.read(&mut self)? {
                            return Ok(());
                        }
                        self.tick()?;
                    }
                }
                _ => return Err(bad()),
            }
        }
        Ok(())
    }

    fn timeout(&self) -> PollTimeout {
        let wait = if self.mapper.moving() {
            TICK
        } else if let Some((at, _)) = self.moved {
            (at + SETTLE).saturating_duration_since(Instant::now()) + Duration::from_millis(1)
        } else {
            return PollTimeout::NONE;
        };
        PollTimeout::try_from(wait).unwrap_or(PollTimeout::MAX)
    }

    fn input(&mut self, input: Input) -> Result<()> {
        let was_moving = self.mapper.moving();
        // Only presses depend on what is shown, so sticks cost no round trip.
        let cx = match input {
            Input::Button(_, true) => {
                let s = self.ipc.state()?;
                Context {
                    overview: s.zoom < drift::SETTLED_ZOOM,
                    fullscreen: s.fullscreen,
                    launcher: s.launcher,
                }
            }
            _ => Context {
                fullscreen: self.fullscreen,
                ..Default::default()
            },
        };
        for out in self.mapper.input(input, cx) {
            self.output(out)?;
        }
        if !was_moving && self.mapper.moving() {
            self.last_tick = Instant::now();
        }
        Ok(())
    }

    fn output(&mut self, out: Out) -> Result<()> {
        match out {
            Out::Action(a) => self.ipc.action(a),
            Out::Overview => {
                let s = self.ipc.state()?;
                self.ipc.go(s.overview())
            }
            Out::ZoomWindow => {
                let s = self.ipc.state()?;
                self.ipc.go(s.zoom_window())
            }
            Out::SettleToggle => settle_toggle(),
            Out::Tap(k) => self.keyboard.tap(k),
            Out::Click(m, down) => match &mut self.pointer {
                Some(p) => p.click(m, down),
                None => {
                    println!("click {m:?} {down}");
                    Ok(())
                }
            },
            Out::Scroll(n) => self.scroll(n),
            Out::Point(x, y) => match &mut self.pointer {
                Some(p) => p.point(x, y),
                None => {
                    println!("point {x:.1} {y:.1}");
                    Ok(())
                }
            },
        }
    }

    fn release(&mut self) -> Result<()> {
        for out in self.mapper.reset() {
            self.output(out)?;
        }
        self.stop_zoom()?;
        self.stop_pan()
    }

    /// Hold the view where it is now, instead of letting DriftWM finish its glide.
    fn stop_pan(&mut self) -> Result<()> {
        if self.pan.take().is_some() {
            let s = self.ipc.state()?;
            self.ipc.camera(s.camera)?;
        }
        Ok(())
    }

    fn stop_zoom(&mut self) -> Result<()> {
        if !std::mem::take(&mut self.zooming) {
            return Ok(());
        }
        let now = self.ipc.state()?.zoom;
        self.zoom = if (now - 1.0).abs() < ZOOM_SNAP {
            1.0
        } else {
            now
        };
        self.ipc.zoom(self.zoom)
    }

    fn scroll(&mut self, notches: f64) -> Result<()> {
        let on_app = match self.scrolling {
            Some((on, at)) if at.elapsed() < Duration::from_millis(300) => on,
            _ => self.ipc.pointer_on_app()?,
        };
        self.scrolling = Some((on_app, Instant::now()));
        if !on_app {
            return Ok(());
        }
        match &mut self.pointer {
            Some(p) => p.scroll(notches),
            None => {
                println!("scroll {notches:.1}");
                Ok(())
            }
        }
    }

    fn tick(&mut self) -> Result<()> {
        let dt = self.last_tick.elapsed().as_secs_f64().min(0.05);
        self.last_tick = Instant::now();
        let zoom = self.mapper.zoom();
        if zoom == 0.0 {
            self.stop_zoom()?;
        } else {
            if !self.zooming {
                self.zoom = self.ipc.state()?.zoom;
                self.zooming = true;
            }
            self.zoom = (self.zoom * (zoom * ZOOM_SPEED * dt).exp())
                .clamp(drift::MIN_ZOOM, drift::MAX_ZOOM);
            self.ipc.zoom(self.zoom)?;
        }
        let (x, y) = self.mapper.pan();
        if (x, y) == (0.0, 0.0) {
            self.stop_pan()?;
        } else {
            let from = match self.pan {
                Some(p) => p,
                None => {
                    let s = self.ipc.state()?;
                    if !self.zooming {
                        self.zoom = s.zoom;
                    }
                    s.camera
                }
            };
            let step = PAN_SPEED * dt / self.zoom;
            let to = (from.0 + x * step, from.1 - y * step);
            self.pan = Some(to);
            self.ipc.camera(to)?;
        }
        let (x, y) = self.mapper.point();
        if (x, y) != (0.0, 0.0) {
            self.output(Out::Point(x * POINT_SPEED * dt, y * POINT_SPEED * dt))?;
        }
        self.settle()
    }

    fn view_changed(&mut self, s: &State) -> Result<()> {
        // A closed window can leave the view on empty canvas, so that counts as movement too.
        let closed = s.windows.len() < std::mem::replace(&mut self.windows, s.windows.len());
        if self.seen == (s.camera, s.zoom) && !closed {
            return Ok(());
        }
        self.seen = (s.camera, s.zoom);
        self.moved = Some((Instant::now(), self.ipc.pointer()?));
        Ok(())
    }

    fn settle(&mut self) -> Result<()> {
        let Some((at, pointer)) = self.moved else {
            return Ok(());
        };
        if at.elapsed() < SETTLE {
            return Ok(());
        }
        let now = self.ipc.pointer()?;
        if self.mapper.busy() || now != pointer {
            self.moved = Some((Instant::now(), now));
            return Ok(());
        }
        self.moved = None;
        if settle_off().exists() {
            return Ok(());
        }
        let s = self.ipc.state()?;
        if let Some(w) = s.settle() {
            self.ipc.focus(w.id)?;
            self.ipc.camera(w.pos)?;
        }
        Ok(())
    }
}

/// DriftWM's stream of state changes.
struct Events {
    stream: std::os::unix::net::UnixStream,
    buffer: Vec<u8>,
}

impl Events {
    fn new(ipc: Ipc) -> Result<Events> {
        Ok(Events {
            stream: ipc.subscribe()?,
            buffer: vec![],
        })
    }
    /// False once DriftWM has quit.
    fn read(&mut self, app: &mut App) -> Result<bool> {
        let mut chunk = [0; 16384];
        loop {
            match self.stream.read(&mut chunk) {
                Ok(0) => return Ok(false),
                Ok(n) => self.buffer.extend_from_slice(&chunk[..n]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == ErrorKind::ConnectionReset => return Ok(false),
                Err(e) => return Err(e),
            }
        }
        let Some(end) = self.buffer.iter().rposition(|b| *b == b'\n') else {
            return Ok(true);
        };
        let lines: Vec<u8> = self.buffer.drain(..=end).collect();
        // Only the newest state matters.
        let Some(last) = lines.split(|b| *b == b'\n').rfind(|l| !l.is_empty()) else {
            return Ok(true);
        };
        let v: Value = serde_json::from_slice(last)?;
        if let Some(s) = State::parse(&v["State"]) {
            if s.fullscreen && !app.fullscreen {
                app.release()?;
            }
            app.fullscreen = s.fullscreen;
            app.view_changed(&s)?;
        }
        Ok(true)
    }
}

fn button(name: Option<&str>) -> Option<Button> {
    use Button::*;
    [
        A, B, X, Y, Lb, Rb, Menu, View, Home, L3, Up, Down, Left, Right,
    ]
    .into_iter()
    .find(|b| Some(format!("{b:?}").as_str()) == name)
}
fn axis(name: Option<&str>) -> Option<Axis> {
    use Axis::*;
    [Lx, Ly, Rx, Ry, Lt, Rt]
        .into_iter()
        .find(|a| Some(format!("{a:?}").as_str()) == name)
}
