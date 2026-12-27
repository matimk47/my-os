# Planned architecture

**Working assumptions from the owner's notes, not decisions.** Research may overturn any row; promote to an ADR once proven.

| Layer | Plan | Reason | Tested by |
|---|---|---|---|
| Host | Alpine stable, musl; never edge | Tiny, pinned against drift | R2, C1 |
| Kernel | Upstream stable/mainline, updated separately from userspace | Stable userspace ABI. Previous kernel and modules always selectable. | R5 |
| Init, seat | OpenRC or tiny custom PID 1, plus seatd; no systemd/elogind | Single-purpose daemons | R5 |
| Compositor, shell | Own Rust compositor on Smithay | Tiling, bar, boot dash, mode cue and Keep Awake in one stack; replaces Hyprland + Astal | R4, C1 |
| IPC | One Unix-socket protocol (`ipc-proto`) + `control-d`; JSON lines or compact binary | One typed schema for all core apps | R4 |
| glibc apps | `glibc-box`: Rust wrapper on bubblewrap, no daemon; `gcompat` for trivial CLI binaries | Steam/Proton, 32-bit and stubborn binaries at zero idle cost | R2 |
| Repo | One Cargo workspace, one lockfile | Atomic IPC edits | ADR-001 |
| Form factors | `.toml` profiles plus runtime probing of `/sys/class/power_supply/`, `/sys/class/drm/` and GPU type | Never fork | R6 |
| Licensing | `MIT OR Apache-2.0`, `cargo-deny` | Matches Rust ecosystem | ADR-002 |

## Target layout
Create directories only when they get real content.

```text
core/ipc-proto       shared IPC types
core/compositor      compositor, bar, boot dash, Keep Awake
core/control-d       modes, cgroup.freeze, daemon toggles, PSI guard
core/glibc-box       bwrap wrapper for the glibc rootfs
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
