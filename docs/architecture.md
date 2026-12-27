# Planned architecture

Rows citing an ADR are decided. The rest are **working assumptions from the owner's notes**; research may overturn them.

| Layer | Plan | Reason | Tested by |
|---|---|---|---|
| Host | Devuan stable, glibc | Pinned against drift, no systemd, runs NVIDIA's driver | ADR-003 |
| GPU (tower) | `nvidia-open` + NVIDIA userspace, pinned as a matched pair | Works from day one | ADR-003 |
| Kernel | Upstream stable/mainline, updated separately from userspace | Stable userspace ABI. Previous kernel and modules always selectable. | R5 |
| Init, seat | OpenRC, runit or tiny custom PID 1, plus seatd; no systemd/elogind | Single-purpose daemons | R5 |
| Compositor, shell | Own Rust compositor on Smithay | Tiling, bar, boot dash, mode cue and Keep Awake in one stack; replaces Hyprland + Astal | R4 |
| IPC | One Unix-socket protocol (`ipc-proto`) + `control-d`; JSON lines or compact binary | One typed schema for all core apps | R4 |
| App sandbox | `glibc-box`, a daemonless bubblewrap wrapper. Its libc purpose is gone (ADR-003); may remain as an optional sandbox. | Keep 32-bit and proprietary apps contained | R5 |
| Repo | One Cargo workspace, one lockfile | Atomic IPC edits | ADR-001 |
| Form factors | `.toml` profiles plus runtime probing of `/sys/class/power_supply/`, `/sys/class/drm/` and GPU type | Never fork | R6 |
| Licensing | `MIT OR Apache-2.0`, `cargo-deny` | Matches Rust ecosystem | ADR-002 |

## Target layout
Create directories only when they get real content.

```text
core/ipc-proto       shared IPC types
core/compositor      compositor, bar, boot dash, Keep Awake
core/control-d       modes, cgroup.freeze, daemon toggles, PSI guard
core/glibc-box       optional bwrap sandbox (pending R5)
apps/reader          zero-JS web, EPUB/PDF/Markdown
apps/files           zero-indexer file explorer
apps/settings-panel  On / Frozen / Off toggles
apps/bugreport       collector and redaction
profiles/            common.toml, tower.toml, laptop.toml
kernel/              tower.config (gaming/audio/PCIe, USER_NS, nvidia-open hook)
                     laptop.config (stripped modules, schedutil/EAS, aggressive PM)
scripts/             build-kernel.sh, bench.sh, snapshot-update.sh
docs/                specs, baseline.md
deny.toml, THIRD_PARTY_LICENSES
```
