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
| Creative and office | Craft apps (ArtCraft / storytold) | Must | Official `.deb`s, not run yet. See below. |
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

## Craft apps
Open-source Rust apps by ArtCraft (GitHub org `storytold`), mostly Apache-2.0. They are the owner's only document and image editors (2026-12-27).

- **Must: PdfCraft.** Most used, and the default PDF app on Artix.
- **Install by default on the personal list** (all installed on Artix from the AUR): photocraft, lightcraft, vectorcraft, wordcraft, gridcraft, deckcraft, designcraft, effectcraft, soundcraft. Together with PdfCraft about 3.2 GB.

- Inspected x86_64 `.deb`s on that date: craft-launcher, photocraft, lightcraft, wordcraft, gridcraft, deckcraft, pdfcraft, figcraft, cadcraft, materialcraft, soundcraft, anicraft, fontcraft, stencilcraft, craft-anything. All need glibc 2.35 (have 2.41) and Vulkan or EGL, plus ordinary system libraries.
- vectorcraft, designcraft, effectcraft: only the Artix binaries were checked for their glibc needs (also within 2.41), not the `.deb`s.
- Not inspected: loopcraft, filmcraft, texturecraft. `artcraft` itself publishes a `.deb`; its dependencies were not checked.
- `craft-launcher` installs the suite. Prefer it over packaging each app; check how it updates apps and whether it runs in the background.
- Young and fast-moving (most are 0.x), so keep the previous version when updating.
- R4 lead: PdfCraft already covers PDF, so our reader may not need PDF support at all. `craft-libs` might supply parts.
