# Research

Log findings under the item's heading with links and dates. When an item is concluded, set its status and add an ADR.

| ID | Topic | Pri | Status | Risk if guessed wrong |
|---|---|---|---|---|
| R1 | Precedence and state model (modes, freeze, Keep Awake, toggles) | P0 | Partial (ADR-004) | High |
| R2 | Alpine/musl vs glibc boundary | P0 | **Concluded** (ADR-003) | High |
| R3 | NVIDIA tower and dual-boot safety with Artix | P0 | GPU done; boot and disk open | High |
| R4 | Build vs reuse: compositor and core apps | P0 | Prototype settled (ADR-009); final compositor open | High |
| R5 | Privilege, init, sandbox and update architecture | P0 | Open | High |
| R6 | Laptop and XR display constraints | P1 | Open | Medium |
| R7 | Licensing, AI policy, launch hygiene | P1 | Partial (ADR-002) | High (legal/public) |
| R8 | Input, fonts, media, localization | P1 | Open | Medium |
| R9 | Benchmark methodology | P2 | Open | Low |

Suggested order (ADR-007): R4, R1, then R5 and the rest of R3. R1 has no technical dependency and can run in parallel.

## Known conflicts in the plan

**C1: musl compositor vs NVIDIA driver. Resolved** by ADR-003.

**C2: boot path (R3).** Limine documents only FAT and ISO9660, and my-os will live in LVM, which Limine cannot read. Either cap kernels on the shared ESP, or start GRUB from the ESP and let it read the LVM volume. The tower boots through Limine today.

**C3: space. Location chosen:** the `diskct` LVM volume. See `docs/hardware/tower.md` for the safe order of work.

## R1: state model
Rules for conflicts; audio and clipboard safety; memory pressure. Draft: `docs/ux-spec.md`. Traps: gotchas 1-4.

## R2: musl vs glibc (concluded, ADR-003)
**Tested 2026-12-27 on the tower.** The Artix host's NVIDIA userspace (620.85.02, matching its loaded open module) was copied into throwaway unprivileged root filesystems. `experiments/gbm-egl-test.c` follows the path a compositor uses: GBM device, EGL, GLES render into a 2560x1440 scanout-capable buffer, dmabuf export and import.

| Userspace | GBM/EGL test | Vulkan |
|---|---|---|
| Artix (control) | Pass | not run |
| Devuan 6, glibc 2.41, Mesa libgbm 25.0.7 | Pass | RTX 4070 SUPER, driver 620.85.02 |
| Alpine 3.25.1, gcompat | Not a fair test: Alpine's EGL is Mesa-only and has no vendor dispatch | Fails: driver rejected, initial-exec TLS error |

On Alpine `libnvidia-eglcore` also lacks `dladdr1`, so the EGL path would need patching too. Chimera Linux maintains such patches and calls them experimental: https://www.osnews.com/story/146335/making-musl-and-proprietary-nvidia-drivers-work-together/

Setup trap: without `/usr/share/egl/egl_external_platform.d/15_nvidia_gbm.json`, `eglGetPlatformDisplay` fails on Devuan.

Not proven: booting, modesetting on the monitor, suspend, or a Bevy game. Those need the real install.

Package facts from the indexes, 2026-12-27:
- Devuan excalibur: seatd 0.9.1, OpenRC 0.56, runit 2.2.0, sysvinit (default), PipeWire 1.4.2. Backports: kernel 7.3.8, Mesa 26.1.6. http://deb.devuan.org/merged/dists/excalibur/
- Devuan's own `nvidia-driver` is 550.163, too old. NVIDIA's Debian 13 repo has `nvidia-open` up to 620.70.10; those packages declare no systemd dependency. https://developer.download.nvidia.com/compute/cuda/repos/debian13/x86_64/

## R3: NVIDIA and dual boot
GPU part concluded (ADR-003). NVK still trails NVIDIA's driver in most games: https://phoronix.com/news/NVK-Mesa-26.2-Performance (search summary, not RTX 4070 specific). Nova was not ready for end users in Oct 2026: https://www.phoronix.com/news/Nova-Driver-LPC-2026

Open: boot path (C2), LVM volume and rollback layout, building the NVIDIA module against the chosen kernel, keeping a fallback entry. Limine filesystems: https://github.com/Limine-Bootloader/Limine

## R4: build vs reuse
Where custom ownership pays off, and where existing libraries avoid multi-month detours. Include the cost of a Smithay compositor against an existing compositor plus a custom shell. Leads: Smithay has `drm_syncobj` support (`src/wayland/drm_syncobj`), while niri's explicit sync issue #843 was still open on 2026-12-27. That matters on NVIDIA (gotcha 7).

Findings, 2026-12-27:
- DriftWM 0.24.0 is ~247,000 lines of Rust including a large test suite, almost all by one author with AI. It has output management, screencopy, a virtual keyboard whose keys trigger bindings, and IPC for view, focus and windows. Each output is its own camera on the canvas, which is what the glasses panels need.
- A search of its source found no virtual pointer protocol, and no way to create virtual outputs on request was seen. The glasses and separate streaming sessions need both, so an unmodified DriftWM is probably not enough in the end.
- Rewriting that coverage is the expensive option. **Leaning:** after the stop gate, a small GPL fork in its own repo, or upstreaming the two features, with our own programs outside it over IPC. Decide after the owner's verdict.

Steam Controller (2026), from the v7.3 source of `drivers/hid/hid-steam.c`:
- The kernel driver reports sticks, triggers, both touchpads and all buttons as an ordinary gamepad.
- It reports nothing while another program, such as Steam, has the raw device open. Steam is then expected to offer its own virtual Xbox pad (unverified here).
- With the default `lizard_mode=1` it starts as a mouse and keyboard. Holding Menu for about half a second switches to gamepad mode, and back. my-os should set `lizard_mode=0`.

## R5: privilege, init, sandbox, updates
Simplest model supporting three-state toggling, staged boot, decoupled kernel updates and easy rollback. Init candidates: OpenRC, custom PID 1, and dinit (which the owner's Artix already runs). Devuan packages sysvinit, OpenRC and runit; dinit was not in its index. Also decide whether `glibc-box` survives as an optional sandbox, and how a local and a streaming session run side by side (`docs/spatial.md`).

## R6: laptop and XR
Lunar Lake, future ARM64, cheap test laptop; sleep states; DP Alt Mode hotplug; battery metrics. Data: `docs/hardware/laptops.md`.

## R7: licensing, AI policy, launch
Remaining: snippet and crate vetting, upstream etiquette, privacy scrubbing standard, honest public framing.

## R8: input, fonts, media
Non-ASCII text, keymaps, dead keys/AltGr, codecs, hardware decode.

## R9: benchmarks
Repeatable watts, idle wakeups, boot-to-usable, latency. Draft battery suite: Phase 5 in `ROADMAP.md`.
