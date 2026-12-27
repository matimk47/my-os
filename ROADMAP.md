# Roadmap

## Now
- **State (2026-12-27):** Direction set: a spatial, controller-driven, multi-user desktop (ADR-007, ADR-008). Base OS chosen (ADR-003).
- **Built:** step 2, first version: `prototype/`, a controller layer on DriftWM (ADR-009). The owner tried it with the Steam Controller on 2026-12-27: "works great"; pointer speed, zoom and the focus border changed after that.
- **Next:** fix what the owner finds; then the on-screen keyboard, the biggest gap for controller-only use. Then the stop gate.
- **Waiting on owner:** retry with the new zoom, slower pointer and focus border. They confirmed the changed DriftWM feels good (2026-12-27), panning included. No separate verdict yet on settling after a second.

## Order of work (ADR-007)
1. **Try existing projects.** DriftWM nested in a window on Artix, built outside the repo. Record what feels good or bad in `docs/spatial.md`.
2. **Prototype** our canvas with a Steam Controller, in a window on Artix. Settle R4 first: write our own, or fork.
   **Stop gate:** the owner decides whether it beats Hyprland.
3. **Base OS:** finish R5 and R3, then Phase 0 and Phase 4's update system on Devuan.
4. **Activities and separate users**, including a second person streaming their own session.
5. **Glasses view, then the 3D world.**

The phases below come from the owner's original plan and hold the detail. Where their order differs, the list above wins.

## Phase 0: tower testbed
Requires the exit criteria in `PROJECT_ANCHOR.md`. (The public repo was created early at the owner's request.)
- `deny.toml` and CI: cargo check, clippy, test, cargo-deny
- ~100 GB logical volume on `diskct` (`docs/hardware/tower.md`), Btrfs suggested (`@`, `@home`, `@snapshots`). Artix untouched as fallback.
- Minimal Devuan stable, `nvidia-open` + matching userspace, seatd, init per R5, dev-only SSH, working VT switch (Ctrl+Alt+F2)
- **Exit:** clean dual boot, `experiments/gbm-egl-test.c` passes and the monitor modesets on NVIDIA, Artix untouched, CI green

## Phase 1: IPC, compositor skeleton, telemetry
- `ipc-proto`; compositor with tiling, bar, XKB including dead keys/AltGr, fallback fonts, VT escape, `linux-drm-syncobj-v1`; `control-d` hardware probing
- `bugreport` (Super+Shift+B): dmesg, error logs, watts, PC8/PC10 if available, wakeup sources, active profile, one-line note; `--redact` runs before saving
- `scripts/bench.sh` logs power, C-states, wakeups, RAM and Stage 0/1 boot times to `docs/baseline.md`
- **Exit:** smooth terminal launch and workspace switching; reproducible baseline

## Phase 2: modes, freeze, Keep Awake, staged boot
- Behaviour per `docs/ux-spec.md`: staged boot and dash, three-state panel, PSI guard, Keep Awake, power modes as `.toml` profiles
- **Exit:** modes, overrides, freezing and Keep Awake all follow the settled precedence rules

## Phase 3: gaming, core apps, optional sandbox
- `docs/apps.md` all working; Lutris or a small launcher before Steam
- `glibc-box` on bwrap, **only if R5 keeps it**:
  - pinned glibc rootfs downloaded on demand to `/var/lib/glibc-box/` (0 MB if never used); early shortcut: bind-mount the Artix partition read-only
  - matched UID/GID, per-app XDG config/cache, `xdg-open` shim over IPC, explicit `/dev/dri`, `/dev/nvidia*`, `/dev/input`, uinput; needs `CONFIG_USER_NS=y`
  - each boxed process in its own host cgroup v2 slice, so Freeze and Keep Awake work the same
- `scripts/build-kernel.sh` rebuilds the NVIDIA module before any reboot
- Apps (lf/yazi as stopgaps):
  - `reader`: Tier A zero-JS HTML/RSS/Markdown and pure-black EPUB/PDF. Tier B full browser is sandboxed, on demand, frozen on close.
  - `files`: no indexer, scans on open; hands docs to reader, video to mpv, `.exe`/proprietary to glibc-box; shows sandbox and bind-mount permissions; auto Keep Awake during transfers
  - mpv with hardware decode (VA-API on x86; v4l2m2m/stateless on ARM); remote desktop via waypipe, Moonlight/Sunshine or FreeRDP over Wi-Fi/WireGuard
- **Exit:** Bevy development and gaming usable daily; core apps share IPC

## Phase 4: staged updates, public loop
- `scripts/snapshot-update.sh`: stage into a new Btrfs snapshot or A/B slot, plain-English notes with expected watt/RAM impact, "update ready" indicator, apply on reboot, previous snapshot selectable
- Daily-drive beside Artix; triage redacted bug reports
- Public milestone with reproducible numbers, honest scope and small `good first issue` items. Post on X only if the owner wants.
- **Exit:** multi-week tower use and at least one verified rollback

## Phase 5: laptop
Starts when hardware is bought or borrowed.
- Same repo with `profiles/laptop.toml` and `kernel/laptop.config`
- Strip modules and debug symbols; tune cpufreq/schedutil, cpuidle, EAS, zram, LTO, `-march`; daemons on efficiency cores, bursts on P-cores
- Track PC8/PC10 residency and PCIe/NVMe/Wi-Fi ASPM. One bad device blocking PC10 can waste ~1-2 W.
- XR glasses rules: `docs/ux-spec.md`
- Battery suite vs stock OS, optionally with an inline USB power meter: screen-off Wi-Fi idle (60 min); and 30 min each of static black text at fixed low brightness, local 1080p hardware-decoded mpv, light browsing, XR output
- **Exit:** verified improvement over the stock OS; compare with the M5 targets in `docs/hardware/laptops.md`

## Phase 6: hardening and extras (deferred)
- Per-app seccomp-bpf, Landlock, separate mount/net/PID namespaces, single-purpose privileged daemons with no ambient root
- nftables plus local DNS filtering; traffic batching to cut radio tail states
- Optional rclone (`drive.readonly`, only on Wi-Fi/charger, user's own OAuth credentials)
- Optional Nova + NVK on the tower; optional phone revival
