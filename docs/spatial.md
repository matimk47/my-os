# Views, glasses and multiple people

Direction agreed 2026-12-27 (ADR-007, ADR-008). Facts below were read that day; nothing here has been run unless marked **ran**.

## Views
| View | Use | Notes |
|---|---|---|
| Canvas | Default at the desk | Windows on an endless 2D plane, screen as camera. Draws only on change. |
| Console | Controller, couch, streaming | Same windows and apps, bigger targets, focus-based navigation |
| Glasses | VITURE Pro 2 | Windows stay put as the head turns |
| 3D world | Optional, for fun | Bevy, or Minecraft through Horizon |

Rule: a view must be able to crash or close without closing apps. Windows belong to the core process.

## Reference projects
- **DriftWM**, Rust/Smithay, GPL-3.0-or-later, v0.24.0: infinite canvas. Has a Debian repo, IPC, and a nested window mode. States it is experimental and mostly AI-built. https://github.com/malbiruk/driftwm
  - **ran** 2026-12-27 on the tower: built from commit `0a4a29a`, nested in a Hyprland window, NVIDIA driver, two terminals open. No crash. Idle CPU 0.6% of one core and 225 MB RSS, measured with the window hidden, so not a power result.
  - To reopen for the owner: `/mnt/diskct/my-os-lab/try-canvas` (local, not in this repo). Its `Mod` key is Alt when nested.
- **Waylandcraft**, Java mod, GPL-3.0: a compositor inside Minecraft 26.1.2 with Fabric. Contributions made largely with LLMs are not accepted. https://github.com/EVV1E/waylandcraft
- **Horizon**, below.

GPL code must not be copied into this repo (ADR-002). Running these, or learning from their behaviour, is fine. Forking one instead of writing our own is an R4 option that would need a license decision.

## Horizon for the 3D view
Minecraft: Java Edition rewritten in Rust, LGPL-3.0-or-later; needs an owned copy of the game. Horizon and Prism Launcher data folders exist on the owner's PC. https://github.com/horizon-rust/horizon

- **For:** Linux build, controller support, Rust client mods. Mods can create images at run time, draw them in the world, and update only the changed region (its modding guide, "Textures made at run time"). Mods can also read input.
- **Limits:** that API takes RGBA pixels from CPU memory, so each window update is copied GPU to CPU to GPU. A full 2560x1440 window at 60 fps is about 0.9 GB/s before any region savings. Fine for a terminal, poor for video or games. Textures also have a per-mod budget. Whether a native mod can import GPU buffers directly (dmabuf) is unverified. Mods are pinned to an exact Horizon build, which changes often.
- **Shape if we do it:** our core stays the compositor and passes window images to a small Horizon mod, which returns input. Horizon is never the compositor.
- Waylandcraft cannot be used with Horizon: it is a Java mod.

## Glasses
- Today they show a Moonlight stream from the tower; they are not plugged into it.
- VITURE's SDK lists the Pro 2 as rotation tracking only (3DoF), with a Linux library. https://www.viture.com/en-SG/developer/glasses-sdk/glasses
- **Consequence:** the tower cannot see head movement over Moonlight. Windows that stay put need either the glasses wired to the PC, or the device they are plugged into to send head data or do the rotation itself. Which device that is matters (Q10). Without it, the console view over Moonlight still works.
- Head tracking redraws constantly, so it costs power whenever active.

## Several people at once
Each person has their own account, files, session and views. The owner expects the second person to **sit at the same PC**; streaming stays useful.

- A second local seat needs its own monitor, keyboard/controller and audio output.
- Linux seats are normally split by GPU. The tower has two: NVIDIA for seat one, and the AMD iGPU's motherboard outputs for seat two, with heavy apps rendered on the NVIDIA card. Alternative: DRM leasing of one NVIDIA output. Both unverified on this hardware.
- Check whether seatd supports more than one seat; if not, elogind may be needed (affects R5).
- Shared limits: 12 GB VRAM, 32 GB RAM, 8 cores. Steam generally needs an account per player.
- For streaming sessions, look at Wolf before building: https://games-on-whales.github.io/wolf/stable
- Accounts protect against other users, not against an administrator.
