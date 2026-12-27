# Canvas and controller prototype

DriftWM, unmodified, plus `pad`: a program that reads game controllers and drives DriftWM over its IPC. Why: ADR-007 to ADR-009. Requirements: `docs/spatial.md`.

## Run
`prototype/run` opens it in a window. It expects both builds under `$LAB` (default: the owner's lab folder):

```sh
git clone https://github.com/malbiruk/driftwm $LAB/driftwm && git -C $LAB/driftwm checkout 0a4a29a
(cd $LAB/driftwm && CARGO_TARGET_DIR=$LAB/target cargo build --release --locked)
CARGO_TARGET_DIR=$LAB/target-pad cargo build --release
```

The user must be able to read `/dev/input` and write `/dev/uinput`. On Hyprland, `pad` acts only while the DriftWM window is focused.

**Steam Controller:** quit Steam first, then hold Menu for about half a second to switch from mouse mode to gamepad mode. Reasons are under R4 in `RESEARCH.md`.

## Controls
| Input | Does |
|---|---|
| Left stick | Pan |
| D-pad | Focus and center the window in that direction |
| Right stick up / down | Zoom in / out around the middle of the screen, wherever the pointer is. Lands on 100% when close. |
| Right touchpad | Pointer |
| Left touchpad | Scroll the app under the pointer. Does nothing over empty canvas. |
| Without touchpads | Right stick points, LB + right stick zooms, no scrolling |
| Right / left trigger | Left / right click |
| Y | Overview of up to nine windows, and back |
| A | Enter; in the overview, go to the window |
| B | Escape; in the overview, back |
| Menu | App launcher; the D-pad and A work in it |
| View | Zoom to the window, and back |
| RB | Next window by last use |
| Home | Canvas home; in a fullscreen app, leave fullscreen |
| Left stick click | Settling on or off |
| LB + D-pad | Arrow keys for the app |
| LB + B / LB + X | Close / maximize the window |
| X | Unused; reserved for the on-screen keyboard |

In a fullscreen app the controller belongs to that app, except Home. Keyboard and mouse bindings are in `canvas.toml`.

## Code
- `map.rs` input to intent, pure · `drift.rs` IPC and view maths · `device.rs` evdev · `output.rs` virtual keyboard and mouse · `host.rs` focus on Hyprland · `main.rs` loop
- No timers run while nothing moves. Keep it that way: idle must stay at zero wakeups.

## Test
`cargo test` covers the mapping and view maths. `pad --script` reads inputs from stdin inside a running DriftWM and prints pointer output instead of moving the mouse:

```sh
printf 'btn Y 1\nwait 600\naxis Lx 1\nwait 300\n' | WAYLAND_DISPLAY=wayland-2 pad --script
```

**ran** 2026-12-27 on the tower:
- Physical Steam Controller, by the owner, before zoom moved to the right stick: "works great", pointer too fast (since halved).
- Through `--script`: every control except LB + X. Left stick click ran, but its effect was not checked. Idle over 5 s was 0 wakeups and 3.5 MB.
- **Not run:** scrolling with the physical left touchpad.

## Known gaps
- No text entry yet.
- All connected controllers act as one. Separate people need separate sessions first.
- Buttons read the state from DriftWM on each press, which is fine locally.
