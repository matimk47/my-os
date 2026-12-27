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

## Canvas behaviour the owner wants (2026-12-27)
First reaction to DriftWM: "cool", with these changes. All are requirements for our prototype.

1. The view stops the moment the hand stops. No drift.
2. A shortcut zooms in on one window.
3. A shortcut zooms out to a 3x3 of windows, or fewer if fewer exist.
4. Keys move focus exactly one window in a direction, like switching workspaces, and center it.
5. "Maybe": after a second at rest, focus and center the nearest app. On trial; must be easy to turn off.

6. Panning must work at every zoom, including when windows cover the whole screen. DriftWM's nested defaults fail this: they only pan on empty canvas, and Alt + drag moves the window. The lab config now pans with Alt + drag or a middle drag anywhere, and moves windows with Alt + Shift + drag.
7. With a controller, zoom is always around the middle of the screen, works over windows, and never depends on the pointer.
8. The focused window is obvious at a glance, at every zoom. The prototype uses a thick orange border and pale gray for the rest; checked in screenshots at 100%, 48% and 30% with dark and white windows. DriftWM shrinks the border with the zoom; our own version should keep it a constant width on screen. Fading unfocused windows was tried and dropped: it does nothing for white windows and would dim a video playing beside the focused one.

**ran:** the first five work in DriftWM through settings plus a small IPC helper in the local lab folder (`canvas-ctl`). Checked with 11 windows on a grid; drift was only set to 0, not tested by hand. Choices made there: the overview takes the nine windows nearest the focused one; zoom stops at 200%; settling is off while zoomed out, never triggers without a prior movement, and waits until the pointer rests too. A button held perfectly still for a second still triggers it, because DriftWM does not report buttons; our own version must check that. On uneven layouts the overview is a bounding box, not a tidy grid.

## Glasses (VITURE Pro 2)
**Already working**, in the owner's own Android client on a Galaxy S24+ (Kotlin plus a Rust core; separate project, read 2026-12-27):

- The PC adds a headless output to Hyprland: 3840x1080 or 5760x1080. Sunshine streams it with NVENC. The phone cuts it into two or three 16:9 panels and pins them in space.
- Head tracking happens **on the phone**, over USB from the glasses. The PC never needs it, so turning the head costs no network delay.
- The glasses cannot track position, only rotation.

What our desktop must provide:
- Create and remove a virtual output of any size on request, and make it streamable. This replaces the Hyprland scripts.
- Treat each panel as its own camera on the canvas, so an app never straddles a cut and focus moves panel to panel.
- Keep the stream format unchanged, so the existing client works as is.

Later: the phone could send head direction back, so looking past the edge moves the canvas. That adds network delay to that motion only.

Reuse: the client has no license file and links GPL `moonlight-common-c`. Keep it a separate program and copy nothing into this repo without the owner choosing a license for that part.

## Several people at once
The second person **streams with Moonlight**, while the owner is at the PC (or also streaming). A second local seat with its own monitor is not planned.

- Each person has their own account, files, session, virtual output, sound and input devices, plus their own streaming server instance or port.
- One graphics card is enough: sessions render to virtual outputs, so no GPU per seat is needed.
- Remote input must reach only that person's session. This is the part most likely to go wrong; test it first.
- Shared limits: 12 GB VRAM, 32 GB RAM, 8 cores. Steam generally needs an account per player.
- Look at Wolf before building: https://games-on-whales.github.io/wolf/stable
- Accounts protect against other users, not against an administrator.
