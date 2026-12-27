# Required apps

Owner's list, 2026-12-27. "Packaged" means seen in the package index or release list that day; only items marked **ran** were executed on Devuan.

| Need | Choice | Priority | Status on Devuan 6 |
|---|---|---|---|
| Agent coding | T3 Code; a fork, Claude Code, Codex or Antigravity is acceptable if easier | Must | T3: Linux AppImage/`npx t3`, binary needs only glibc 2.25, not run yet. Claude Code: **ran** (`--version`). Codex: static musl binary. |
| Browser | LibreWolf | Must | Project documents a Debian repo via `extrepo` |
| Rust/Bevy games | Vulkan | Must | NVIDIA Vulkan device **ran** (`vulkaninfo`); a Bevy game is not tested |
| Music | Spotify or another player | Must | Spotify `.deb` needs glibc 2.39 (have 2.41). Terminal client `spotify-player` is in use on Artix. |
| File sharing | LocalSend or equivalent | Must | Official `.deb`, AppImage and musl CLI, 1.19.1 |
| Passwords | KeePassXC (in use on Artix) | Must | Packaged, 2.7.10 |
| Games | Lutris, or a small custom launcher | Must | Packaged in contrib, 0.5.19 |
| Games | Steam | Nice to have | Valve `.deb`; `steam-installer` in contrib |
