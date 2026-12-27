# UX spec (draft)

From the owner's notes. Precedence and edge behaviour are unsettled (R1).

## Feel
A silent, instant-on digital typewriter. Pure `#000000` background. No wallpaper, dock, title bars, blur, shadows or animations. Windows live on a 2D canvas (ADR-007), which replaces the original full-screen tiling; tiling-style snapping is still wanted for keyboard use.

Bar, ~20-24 px: `[1] [2] [3] | 2.4 W 84% (28h left) | Wi-Fi BT 14:22`. Wattage only when a battery exists; subtle cue for the active mode.

## Targets (laptop, unverified)
| Situation | Target |
|---|---|
| Cold boot to usable Stage 0 | ~2-5 s |
| Wake from lid sleep | 0-1 s |
| Reading, idle, zero-JS browsing | ~1.5-2.5 W, cold, 0 RPM |
| Local 1080p video | ~3-4 W, usually 0 RPM |
| Heavy JS, compiles, downloads | ~10-18 W bursts, then straight back down |

## Keybinds (tentative)
| Keys | Action |
|---|---|
| Super+Space | Command palette: windows, apps, modes, playback, bug reports |
| Super+D | On / Frozen / Off panel |
| Super+A | Keep Awake |
| Super+M | Power mode switcher |
| Super+R | Reader (Tier A) |
| Super+B | Full sandboxed browser (Tier B), warm/frozen when closed |
| Super+Shift+B | Bug report bundle to `~/bugreports/` |

## Process states
Freeze by default for background apps.
- **● On:** running
- **◐ Frozen:** `cgroup.freeze = 1`, ~0% CPU, stays in RAM
- **○ Off:** stopped by init or cleanly killed

A PSI guard (`/proc/pressure/memory`) kills the least recently used frozen slices before thrashing or OOM.

## Keep Awake
Per app: it keeps running (ADR-004). Enforced whether or not the app supports Wayland idle-inhibit or D-Bus: exempts its slice from freezing and prevents system sleep. The screen may still dim and blank.

**Screen on** is a separate setting that blocks dimming and blanking. It has no keybind yet.

## Power modes
| Profile | Mode | Behaviour |
|---|---|---|
| Tower | dev | Rust/Bevy bursts |
| Tower | game | Steam/Proton priority; freezes browsers and daemons to avoid stutter |
| Tower | quiet | Low clocks, silent fans; reading and media |
| Laptop | read | E-cores, 60 Hz or lower, Wi-Fi batched/off, BT off, dim, background frozen |
| Laptop | watch | VA-API, internal screen off if XR glasses attached, quiet notifications, sync paused |
| Laptop | flow | Normal scaling, Wi-Fi on, Tier A plus frozen Tier B, light sync |
| Laptop | burst | P-cores, full refresh, unbatched network, fan allowed |

## Staged boot
- **Stage 0 (~2-3 s):** kernel, init, nftables baseline (strictly before network), seatd, compositor, bar and workspace
- **Stage 1 (background):** Wi-Fi/Ethernet, BT, PipeWire, WireGuard, optional sync, optional pre-warmed frozen browser
- **Dash:** `booting: [✓ fw] [✓ net] [✓ audio] [… sync] [· browser-warm]`, hides when done. Failure/retry display is open.

## XR glasses (VITURE Pro 2, DP Alt Mode)
These rules are for a direct cable. The current streaming setup is in `docs/spatial.md`.

Hotplug turns the internal panel fully off (optional dark trackpad surface). 1920x1080 at 60 Hz on battery, 120 Hz on external power. On unplug or wake, always restore the internal panel and clamp windows and cursor.

## Later ideas
- Floating Markdown scratchpad
- Context switches: glasses plugged -> watch; charger unplugged -> read/flow; battery ~15% -> ultra-conservative
- Notifications by mode: silent in read/watch, bar indicator only in flow, never popups over tiling
- Daily vs dev lock: SSH and agent access closed except in an explicit scoped window
