//! DriftWM's IPC, and the view behaviours built on it.
use nix::sys::socket::{getsockopt, sockopt::PeerCredentials};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Error, Result, Write};
use std::os::unix::net::UnixStream;

pub const SETTLED_ZOOM: f64 = 0.95;
const PADDING: f64 = 60.0;
pub const MAX_ZOOM: f64 = 2.0;
pub const MIN_ZOOM: f64 = 0.05;

pub type Point = (f64, f64);

#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub id: u64,
    pub pos: Point,
    pub size: Point,
    pub focused: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub camera: Point,
    pub zoom: f64,
    pub screen: Point,
    pub windows: Vec<Window>,
    pub fullscreen: bool,
    pub launcher: bool,
}

fn point(v: &Value) -> Point {
    (v[0].as_f64().unwrap_or(0.0), v[1].as_f64().unwrap_or(0.0))
}
fn distance(a: Point, b: Point) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
fn nonempty(v: &Value) -> bool {
    v.as_array().is_some_and(|a| !a.is_empty())
}

impl State {
    pub fn parse(v: &Value) -> Option<State> {
        let outputs = v["outputs"].as_array()?;
        let out = outputs
            .iter()
            .find(|o| o["active"] == true)
            .or(outputs.first())?;
        let windows = v["windows"]
            .as_array()?
            .iter()
            .filter(|w| w["is_widget"] != true)
            .filter_map(|w| {
                Some(Window {
                    id: w["id"].as_u64()?,
                    pos: point(&w["position"]),
                    size: point(&w["size"]),
                    focused: w["is_focused"] == true,
                })
            });
        let launcher = v["layers"].as_array().is_some_and(|l| {
            l.iter()
                .filter_map(Value::as_str)
                .any(|n| ["wofi", "rofi", "launcher"].contains(&n))
        });
        Some(State {
            camera: point(&out["camera"]),
            zoom: out["zoom"].as_f64()?,
            screen: point(&out["size"]),
            windows: windows.collect(),
            fullscreen: nonempty(&v["fullscreen"]),
            launcher,
        })
    }

    pub fn window_at(&self, p: Point) -> bool {
        self.windows.iter().any(|w| {
            (w.pos.0 - p.0).abs() <= w.size.0 / 2.0 && (w.pos.1 - p.1).abs() <= w.size.1 / 2.0
        })
    }
    pub fn nearest(&self, to: Point) -> Option<&Window> {
        self.windows
            .iter()
            .min_by(|a, b| distance(a.pos, to).total_cmp(&distance(b.pos, to)))
    }
    fn target(&self) -> Option<&Window> {
        self.windows
            .iter()
            .find(|w| w.focused)
            .or_else(|| self.nearest(self.camera))
    }
    fn fit(&self, size: Point) -> f64 {
        ((self.screen.0 - 2.0 * PADDING) / size.0).min((self.screen.1 - 2.0 * PADDING) / size.1)
    }

    /// Up to nine windows nearest the focused one; from any zoomed-out view, back to that window.
    pub fn overview(&self) -> Option<(Point, f64)> {
        let t = self.target()?;
        if self.zoom < SETTLED_ZOOM {
            return Some((t.pos, 1.0));
        }
        let mut near: Vec<_> = self.windows.iter().collect();
        near.sort_by(|a, b| distance(a.pos, t.pos).total_cmp(&distance(b.pos, t.pos)));
        near.truncate(9);
        let edge = |f: fn(&Window) -> f64, pick: fn(f64, f64) -> f64| {
            near.iter().map(|w| f(w)).reduce(pick).unwrap_or(0.0)
        };
        let (x0, x1) = (
            edge(|w| w.pos.0 - w.size.0 / 2.0, f64::min),
            edge(|w| w.pos.0 + w.size.0 / 2.0, f64::max),
        );
        let (y0, y1) = (
            edge(|w| w.pos.1 - w.size.1 / 2.0, f64::min),
            edge(|w| w.pos.1 + w.size.1 / 2.0, f64::max),
        );
        // Below the threshold even if everything already fits, so that a second press goes back.
        let zoom = self.fit((x1 - x0, y1 - y0)).min(SETTLED_ZOOM - 0.05);
        Some((((x0 + x1) / 2.0, (y0 + y1) / 2.0), zoom))
    }

    /// Fill the screen with the focused window; again, back to 100%.
    pub fn zoom_window(&self) -> Option<(Point, f64)> {
        let t = self.target()?;
        let zoom = self.fit(t.size).min(MAX_ZOOM);
        let there = (self.zoom - zoom).abs() < 0.02 && distance(self.camera, t.pos) < 5.0;
        Some((t.pos, if there { 1.0 } else { zoom }))
    }

    /// The window to center once the view rests, if it is not centered yet.
    pub fn settle(&self) -> Option<&Window> {
        if self.zoom < SETTLED_ZOOM || self.fullscreen || self.launcher {
            return None;
        }
        self.nearest(self.camera)
            .filter(|w| distance(w.pos, self.camera) >= 5.0)
    }
}

pub fn runtime_dir() -> String {
    std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into())
}
pub fn display() -> String {
    std::env::var("WAYLAND_DISPLAY").unwrap_or_default()
}

pub struct Ipc {
    stream: UnixStream,
    reader: BufReader<UnixStream>,
}

impl Ipc {
    pub fn connect() -> Result<Ipc> {
        let stream =
            UnixStream::connect(format!("{}/driftwm/ipc-{}.sock", runtime_dir(), display()))?;
        Ok(Ipc {
            reader: BufReader::new(stream.try_clone()?),
            stream,
        })
    }
    /// The compositor's process, to recognize its window on the host desktop.
    pub fn peer_pid(&self) -> Option<i32> {
        getsockopt(&self.stream, PeerCredentials)
            .ok()
            .map(|c| c.pid())
    }

    pub fn call(&mut self, request: Value) -> Result<Value> {
        self.stream.write_all(format!("{request}\n").as_bytes())?;
        let mut line = String::new();
        if self.reader.read_line(&mut line)? == 0 {
            return Err(Error::other("DriftWM closed"));
        }
        let mut reply: Value = serde_json::from_str(&line)?;
        if let Some(e) = reply["Err"].as_str() {
            eprintln!("pad: {request}: {e}");
        }
        Ok(reply["Ok"].take())
    }
    pub fn state(&mut self) -> Result<State> {
        State::parse(&self.call(json!("State"))?["State"])
            .ok_or_else(|| Error::other("unexpected state"))
    }
    pub fn action(&mut self, a: &str) -> Result<()> {
        self.call(json!({ "Action": a })).map(drop)
    }
    pub fn camera(&mut self, p: Point) -> Result<()> {
        self.call(json!({ "Camera": [p.0, p.1] })).map(drop)
    }
    pub fn focus(&mut self, id: u64) -> Result<()> {
        self.call(json!({ "Focus": id })).map(drop)
    }
    pub fn pointer(&mut self) -> Result<Point> {
        let c = self.call(json!("Cursor"))?;
        Ok((
            c["Cursor"]["x"].as_f64().unwrap_or(0.0),
            c["Cursor"]["y"].as_f64().unwrap_or(0.0),
        ))
    }
    /// Scrolling over empty canvas is a zoom towards the pointer in DriftWM, so ask first.
    pub fn pointer_on_app(&mut self) -> Result<bool> {
        let s = self.state()?;
        let c = self.call(json!("Cursor"))?;
        let at = (
            c["Cursor"]["canvas"]["x"].as_f64(),
            c["Cursor"]["canvas"]["y"].as_f64(),
        );
        Ok(s.fullscreen || s.launcher || matches!(at, (Some(x), Some(y)) if s.window_at((x, y))))
    }
    /// Change the zoom around the middle of the screen.
    pub fn zoom(&mut self, z: f64) -> Result<()> {
        self.call(json!({ "Zoom": z })).map(drop)
    }
    pub fn go(&mut self, view: Option<(Point, f64)>) -> Result<()> {
        let Some((camera, zoom)) = view else {
            return Ok(());
        };
        self.call(json!({ "Zoom": zoom }))?;
        self.camera(camera)
    }
    /// Turn this connection into a stream of state changes.
    pub fn subscribe(mut self) -> Result<UnixStream> {
        self.call(json!("Subscribe"))?;
        self.stream.set_nonblocking(true)?;
        Ok(self.stream)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn grid(n: usize) -> State {
        let windows = (0..n).map(|i| Window {
            id: i as u64,
            pos: ((i % 4) as f64 * 1100.0, -((i / 4) as f64) * 800.0),
            size: (1000.0, 700.0),
            focused: i == 5,
        });
        State {
            camera: (1100.0, -800.0),
            zoom: 1.0,
            screen: (2528.0, 1376.0),
            windows: windows.collect(),
            ..Default::default()
        }
    }

    #[test]
    fn overview_shows_nine_and_toggles_back() {
        let mut s = grid(12);
        let (c, z) = s.overview().unwrap();
        let seen = s.windows.iter().filter(|w| {
            (w.pos.0 - c.0).abs() + 500.0 <= 1264.0 / z
                && (w.pos.1 - c.1).abs() + 350.0 <= 688.0 / z
        });
        assert_eq!(seen.count(), 9);
        (s.camera, s.zoom) = (c, z);
        assert_eq!(s.overview().unwrap(), ((1100.0, -800.0), 1.0));
    }

    #[test]
    fn overview_of_one_small_window_still_toggles() {
        let mut s = grid(1);
        s.zoom = s.overview().unwrap().1;
        assert_eq!(s.overview().unwrap().1, 1.0);
    }

    #[test]
    fn zoom_window_toggles_and_is_capped() {
        let mut s = grid(6);
        s.windows[5].size = (100.0, 100.0);
        assert_eq!(s.zoom_window().unwrap().1, MAX_ZOOM);
        s.zoom = MAX_ZOOM;
        assert_eq!(s.zoom_window().unwrap().1, 1.0);
    }

    #[test]
    fn settle_picks_the_nearest_and_respects_the_overview() {
        let mut s = grid(6);
        assert!(s.settle().is_none());
        s.camera = (1800.0, -780.0);
        assert_eq!(s.settle().unwrap().pos.0, 2200.0 - 1100.0);
        s.camera = (1900.0, 0.0);
        assert_eq!(s.settle().unwrap().id, 2);
        s.zoom = 0.5;
        assert!(s.settle().is_none());
    }

    #[test]
    fn empty_desktop_does_nothing() {
        let s = grid(0);
        assert!(s.overview().is_none() && s.zoom_window().is_none() && s.settle().is_none());
    }
}
