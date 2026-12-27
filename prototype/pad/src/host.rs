//! While DriftWM runs in a window on Hyprland, the controller must act only when that window is
//! focused. In a real session there is no host and it always acts.
use serde_json::Value;
use std::io::{ErrorKind, Read, Write};
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::net::UnixStream;

pub struct Host {
    events: UnixStream,
    dir: String,
    pid: i32,
}

impl Host {
    pub fn new(pid: i32) -> Option<Host> {
        let dir = format!(
            "{}/hypr/{}",
            crate::drift::runtime_dir(),
            std::env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?
        );
        let events = UnixStream::connect(format!("{dir}/.socket2.sock")).ok()?;
        events.set_nonblocking(true).ok()?;
        Some(Host { events, dir, pid })
    }
    pub fn fd(&self) -> BorrowedFd<'_> {
        self.events.as_fd()
    }

    /// Drain events. True if the focus may have changed, `None` if the host is gone.
    pub fn changed(&mut self) -> Option<bool> {
        let (mut buf, mut text) = ([0; 4096], Vec::new());
        loop {
            match self.events.read(&mut buf) {
                Ok(0) => return None,
                Ok(n) => text.extend_from_slice(&buf[..n]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => return None,
            }
        }
        Some(String::from_utf8_lossy(&text).contains("activewindow"))
    }
    pub fn focused(&self) -> bool {
        let ask = || -> std::io::Result<Value> {
            let mut s = UnixStream::connect(format!("{}/.socket.sock", self.dir))?;
            s.write_all(b"j/activewindow")?;
            let mut text = String::new();
            s.read_to_string(&mut text)?;
            Ok(serde_json::from_str(&text)?)
        };
        ask().is_ok_and(|v| v["pid"].as_i64() == Some(self.pid as i64))
    }
}
