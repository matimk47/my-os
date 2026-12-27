# Required apps

Owner's list, 2026-12-27. "Packaged" means seen in the package index or release list that day; only items marked **ran** were executed on Devuan.

| Need | Choice | Priority | Status on Devuan 6 |
|---|---|---|---|
| Agent coding | T3 Code; a fork, Claude Code, Codex or Antigravity is acceptable if easier | Must | T3: Linux AppImage/`npx t3`, binary needs only glibc 2.25, not run yet. Claude Code: **ran** (`--version`). Codex: static musl binary. |
| Browser | LibreWolf | Must | Project documents a Debian repo via `extrepo` |
| Rust/Bevy games | Vulkan | Must | NVIDIA Vulkan device **ran** (`vulkaninfo`); a Bevy game is not tested |
| Music | Spotify Soloist behind our own small UI | Must | Linux x86_64 build exists, not run yet. See below. Fallbacks: `spotify-player` (in use on Artix), Spotify `.deb`. |
| File sharing | LocalSend or equivalent | Must | Official `.deb`, AppImage and musl CLI, 1.19.1 |
| Passwords | KeePassXC (in use on Artix) | Must | Packaged, 2.7.10 |
| Games | Lutris, or a small custom launcher | Must | Packaged in contrib, 0.5.19 |
| Games | Steam | Nice to have | Valve `.deb`; `steam-installer` in contrib |

## Music: Spotify Soloist
The owner's preference (2026-12-27): all Spotify features without the Spotify app. Soloist is Spotify's official headless player. Read from its docs and tracker that day: https://developer.spotify.com/documentation/soloist, https://github.com/spotify/soloist

- **Gives:** full catalogue playback, lossless (Premium), queue, seek, volume, shuffle and repeat, through a local WebSocket API and `soloist ctl`. Outputs to PipeWire.
- **Lacks:** any UI. Documented controls cover the current playback and queue; search, library and playlist browsing must come from elsewhere, probably the Spotify Web API. Check that API's current limits first.
- **Setup:** Premium account, developer account, and pairing. The API key is a user secret; never commit it.
- **Expiry:** each build stops working 90 days after its build date, so it needs its own update track, outside the pinned base.
- **Idle cost:** issue #56 reports 100+ wakeups per second when idle. Freeze or stop it when nothing plays; measure this.
- **Security:** the WebSocket has no authentication. Bind to loopback only.
- **Privacy:** no option to disable its crash reporter yet (issue #34).
- **Open:** redistribution terms. Until checked, the user downloads it; we do not bundle it.
