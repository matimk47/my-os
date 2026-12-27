# Research

Log findings under the item's heading with links and dates. When an item is concluded, set its status and add an ADR.

| ID | Topic | Pri | Status | Risk if guessed wrong |
|---|---|---|---|---|
| R1 | Precedence and state model (modes, freeze, Keep Awake, toggles) | P0 | Open | High |
| R2 | Alpine/musl vs glibc boundary | P0 | Leads | High |
| R3 | NVIDIA tower and dual-boot safety with Artix | P0 | Leads | High |
| R4 | Build vs reuse: compositor and core apps | P0 | Open | High |
| R5 | Privilege, init, sandbox and update architecture | P0 | Open | High |
| R6 | Laptop and XR display constraints | P1 | Open | Medium |
| R7 | Licensing, AI policy, launch hygiene | P1 | Partial (ADR-002) | High (legal/public) |
| R8 | Input, fonts, media, localization | P1 | Open | Medium |
| R9 | Benchmark methodology | P2 | Open | Low |

Suggested order: R3 + R2 together (they share the conflict below and can overturn the stack), then R5, R4, R1. R1 has no technical dependency and can run in parallel.

## Known conflicts in the plan

**C1: musl compositor vs NVIDIA driver (R2, R3, R4). Biggest open risk.** The plan runs the compositor on the musl host, then moves the GPU to the `nvidia-open` module with NVIDIA's userspace only inside the glibc box. NVIDIA's userspace is built for glibc, and NVK is developed against nouveau, so after that move the host compositor would likely have no GPU driver. One GPU cannot be bound to nouveau and nvidia at once. Options to evaluate:
1. Stay on nouveau + NVK for everything; measure whether gaming is good enough.
2. Run the compositor on the AMD iGPU (Mesa works on musl) and offload games to the NVIDIA card. The tower has one; the monitor is currently on the NVIDIA card (Q3).
3. Use a glibc host distro instead of Alpine.
4. Run the compositor itself in a glibc root.
5. Patched NVIDIA userspace on musl (Chimera Linux calls its attempt experimental).

**C2: Limine vs kernels outside the ESP (R3).** The plan suggests keeping kernels in the my-os partition using GRUB or Limine. Limine documents only FAT and ISO9660, so that needs GRUB, a separate FAT partition, or a strict kernel cap on the ESP. The tower boots through Limine today.

**C3: no space for the ~100 GB partition (R3).** See `docs/hardware/tower.md`. A VM first would avoid blocking on this; QEMU and KVM are present.

## R1: state model
Rules for conflicts; audio and clipboard safety; memory pressure. Draft: `docs/ux-spec.md`. Traps: gotchas 1-4.

## R2: musl vs glibc
Real inventory of tower apps (Steam, Bevy, tools) and laptop apps; driver, portal and audio gaps.

Leads, 2026-12-27 (from search summaries; read the sources before concluding):
- Alpine wiki: proprietary driver does not support musl (statement dated Dec 2022). https://wiki.alpinelinux.org/wiki/NVIDIA
- Chimera Linux's experimental musl work. https://www.osnews.com/story/146335/making-musl-and-proprietary-nvidia-drivers-work-together/

## R3: NVIDIA and dual boot
GPU generation (answered: Ada, RTX 4070 SUPER, which the open module drives today); open module vs nouveau vs future Nova; partition, bootloader and rollback strategy.

Leads, 2026-12-27 (same caveat):
- Limine filesystems: FAT12/16/32 and ISO9660. https://github.com/Limine-Bootloader/Limine
- NVK conformance and default build. https://www.collabora.com/news-and-blog/news-and-events/nvk-is-now-ready-for-prime-time.html
- Nova progressing, not ready for end users as of Oct 2026. https://www.phoronix.com/news/Nova-Driver-LPC-2026
- Nouveau NVDEC / Vulkan Video on Linux 7.3 and Mesa 26.3. https://phoronix.com/news/Linux-7.3-Nouveau-NVDEC

## R4: build vs reuse
Where custom ownership pays off, and where existing libraries avoid multi-month detours. Include the cost of a Smithay compositor against an existing compositor plus a custom shell.

## R5: privilege, init, sandbox, updates
Simplest model supporting three-state toggling, staged boot, decoupled kernel updates and easy rollback. Init candidates: OpenRC, custom PID 1, and dinit (which the owner's Artix already runs).

## R6: laptop and XR
Lunar Lake, future ARM64, cheap test laptop; sleep states; DP Alt Mode hotplug; battery metrics. Data: `docs/hardware/laptops.md`.

## R7: licensing, AI policy, launch
Remaining: snippet and crate vetting, upstream etiquette, privacy scrubbing standard, honest public framing.

## R8: input, fonts, media
Non-ASCII text, keymaps, dead keys/AltGr, codecs, hardware decode.

## R9: benchmarks
Repeatable watts, idle wakeups, boot-to-usable, latency. Draft battery suite: Phase 5 in `ROADMAP.md`.
