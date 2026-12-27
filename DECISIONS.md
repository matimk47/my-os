# Decisions

One entry per settled, hard-to-reverse decision. To change one, add a new ADR that supersedes it. Planned but unproven choices belong in `docs/architecture.md`.

Format: decision / why / rejected / consequences and what would reopen it.

## ADR-001: Public, agent-operated GitHub monorepo (2026-12-27)
- **Decision:** One public repo, documentation written for agents. Technical decisions are delegated to agents; the owner tests and approves the actions listed in `AGENTS.md`.
- **Why:** Owner's instruction; north stars 3 and 6. This supersedes the original notes' "approves one-way decisions" for purely technical matters.
- **Rejected:** Private-first; multiple repos; docs aimed at human contributors.
- **Consequences:** Everything pushed is public, so original notes stay local. Reopen the split only for an app useful outside this OS.

## ADR-002: Dual license MIT OR Apache-2.0 (2026-12-27)
- **Decision:** All original work is `MIT OR Apache-2.0`.
- **Why:** The owner's planned choice; matches Rust convention. A public repo without a license grants no reuse rights.
- **Rejected:** GPL family (the plan avoids mixing it into core); no license.
- **Consequences:** Dependencies need an allowlist (`cargo-deny`) from the first crate. Easy to change only while there are no outside contributors.

## ADR-003: Host is Devuan stable (glibc) with NVIDIA's open module and userspace (2026-12-27)
- **Decision:** Replace the planned Alpine/musl host with Devuan stable (6 Excalibur, Debian 13 base). The tower uses `nvidia-open` plus NVIDIA's userspace from day one, and the NVIDIA card drives the display. Kernel and GPU driver update separately from the pinned base.
- **Why:** The owner wants NVIDIA working from the start. The driver failed to load on Alpine and passed on Devuan (R2). Devuan keeps the plan's other goals: frozen releases, no systemd. The owner's required apps are mostly glibc builds with Debian packages.
- **Rejected:** Alpine (driver does not load); compositor in a glibc root on Alpine (two libcs to maintain for no gain); nouveau + NVK (slower in published benchmarks); display on the iGPU (needs cable change, adds cross-GPU copies); Void glibc (rolling; runner-up); Debian (systemd; fallback, since packages are shared).
- **Consequences:** Larger base than Alpine. Steam/Lutris can run on the host, so `glibc-box` is no longer needed for libc reasons (R5 decides whether a sandbox remains). Init is still open (R5). Reopen if the driver fails on real boot with modesetting, or if a laptop battery test shows the base itself costs power.

## ADR-004: Keep Awake means "this app keeps running" (2026-12-27)
- **Decision:** Keep Awake is per app and stops that app being frozen or suspended. Keeping the screen on is a separate setting. Neither implies the other.
- **Why:** Owner's answer.
- **Rejected:** One toggle that also blocks dimming and blanking.
- **Consequences:** The system must not sleep while an app is kept awake, but the screen may blank. Lid close, low battery and child processes remain open (R1).

## ADR-005: Pinned base; kernel, GPU driver and apps roll on stable channels (2026-12-27)
- **Decision:** The kernel, NVIDIA driver and user-facing apps track their latest stable upstream releases (no release candidates, betas or nightlies by default). Everything else stays on Devuan stable. A base library is updated ahead of Devuan only for a measured gain or a required feature or fix.
- **Why:** Owner's choice, on the condition that newer libraries bring no meaningful performance. Expected to hold because Rust apps link most code statically and Proton ships its own libraries, but not measured here. North stars 2 and 3.
- **Rejected:** Devuan testing/Ceres for the whole system (drift; NVIDIA's packages target Debian 13).
- **Consequences:** Kernel and NVIDIA driver move as one tested pair. Known exception candidates: Mesa on AMD/Intel graphics (it is the GPU driver there, so it rolls), and PipeWire if a newer version fixes a real problem. Reopen if benchmarks (R9) show a base library costing real performance. Update sources and rollback: R5.

## ADR-006: Mesa and PipeWire also roll (2026-12-27, amends ADR-005)
- **Decision:** Mesa and PipeWire (with WirePlumber) join the kernel, GPU driver and apps in tracking newer stable releases, on every machine.
- **Why:** Owner's request. Mesa is the GPU driver on AMD/Intel laptops.
- **Rejected:** Updating them only when a problem appears (ADR-005's position).
- **Consequences:** Prefer Devuan backports over self-built packages: on this date they had Mesa 26.1.6, PipeWire 1.6.9 and WirePlumber 0.5.12, so they trail upstream slightly. Both go through the same snapshot and rollback path (R5).

## ADR-007: Prototype the desktop first, as one core with several views (2026-12-27)
- **Decision:** Before installing any OS, prototype a 2D canvas desktop with controller support, running in a window on Artix. One compositor core owns windows, input, Keep Awake and Activities; views (canvas, console, glasses, 3D world) sit on top. The canvas comes first; 3D is always optional.
- **Why:** The owner agreed to this order. Keep Awake and service toggles alone do not justify an OS; a spatial, controller-driven, multi-user desktop does. The desktop is also the costliest part, so it is tested first.
- **Rejected:** Base OS first (delays the real test); Minecraft or any game as the only desktop (constant GPU load, and a crash would take the apps with it).
- **Consequences:** Prototype code is allowed before the research exit criteria are met; code meant for the installed OS is not. **Stop gate:** after the prototype, the owner decides whether it beats Hyprland. If not, stop before the expensive part.

## ADR-008: Everything works with a controller alone (2026-12-27)
- **Decision:** Login, launching, window switching, settings, text entry and power must all be possible with only a controller.
- **Why:** The owner uses the glasses with only a controller.
- **Rejected:** A separate console mode bolted on later.
- **Consequences:** Every feature needs a controller path before it counts as done. Text entry needs an on-screen keyboard and voice input. The hardware is a Steam Controller; do not depend on Steam running to read it.

## ADR-009: The prototype drives unmodified DriftWM from outside (2026-12-27)
- **Decision:** Controller support and view behaviour live in our own program, `pad`, which controls DriftWM over its IPC. We neither fork DriftWM nor write a compositor before the stop gate (ADR-007).
- **Why:** It tests the idea at the lowest cost, and keeps our code under ADR-002's license because no GPL code is copied or linked.
- **Rejected for now:** Writing a Smithay compositor (large, before knowing if the idea holds); forking DriftWM (license and maintenance cost, not needed yet).
- **Consequences:** Pointing needs a kernel virtual mouse, because DriftWM has no virtual pointer. `pad` depends on DriftWM's IPC format, tested with commit `0a4a29a`. The final compositor is decided after the gate; see R4 in `RESEARCH.md`.
