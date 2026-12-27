# Project anchor

## Why this exists
The owner uses Artix + Hyprland, builds games in Rust/Bevy and plays on Steam. Three annoyances started this:
- No uniform per-app Keep Awake; each app handles idle inhibition differently or ignores it.
- Astal bar/widgets feel sluggish (GTK/GJS overhead).
- Rolling updates break Hyprland, bars and configs independently.

What makes it worth building: one PC that works as a desk computer, a console and a glasses setup, for several people at once (`docs/spatial.md`).

Goal: one minimal, drift-free OS for a power tower and a battery-first laptop, with VITURE Pro 2 XR glasses support. Laptop ambition: better battery life than a MacBook Air M5.

## North stars (ranked; earlier wins conflicts)
1. **Coherent, predictable control.** The user always knows what is running, which mode is active, and why. Manual intent is never silently overridden, including for power: the user owns their power use, and the system informs rather than decides.
2. **Real efficiency and calm responsiveness.** Judge by measurements: watts, idle wakeups, memory, heat/noise, time to usable screen.
3. **Low drift, long-term maintainability.** Core small enough for one human director plus AI developers to understand, pin, update and recover.
4. **One design across form factors.** Tower and laptop differ by profile, never by fork.
5. **Compatibility on demand.** Clean host; practical access to software expecting a mainstream environment (Steam/Proton, proprietary dev tools).
6. **Public, lean, transparent.** $0 hosting on GitHub, honest scope, clean licensing, open AI-assisted workflow.

## Non-goals
- Writing a kernel or GPU driver
- DRM streaming (Widevine), banking/attestation, kernel-level anti-cheat, Android runtime on the host
- Persistent container daemons, telemetry, indexers, decorative animations, blur, shadows (camera movement in a spatial view is functional, not decoration)
- A general-purpose distro or support commitments for arbitrary hardware
- Multi-repo splits or heavy contributor infrastructure before a working baseline
- Letting tower quirks dictate laptop architecture, or hypothetical laptops block the tower
- Hosting OS images, proprietary blobs or keys in Git

## Concepts to define before coding (all open; R1 unless noted)
- **Power mode:** what belongs in a mode and what stays outside it?
- **Process states On / Frozen / Off:** what happens to audio, unsaved state, network and child processes when frozen?
- **Keep Awake:** scope settled (ADR-004). Open: lid close, low battery, child processes, default for new apps.
- **Override precedence:** mode switch vs manual toggle vs reboot vs hotplug.
- **Staged boot (R5):** minimum for Stage 0? Contents of Stage 1? Behaviour when Stage 1 fails?
- **Shell-app integration (R4):** state shared by core apps; how do boxed or non-integrated apps degrade?
- **Update and rollback (R5):** cadence, notification, recovery, separate kernel and userspace tracks?
- **Bug flow (R7):** minimum diagnostics; automatic scrubbing rules.

Draft behaviour for these is in `docs/ux-spec.md`.

## Exit criteria: research to development
These gate code for the installed OS. The desktop prototype may start earlier (ADR-007).
- [ ] Every P0 item in `RESEARCH.md` has an evidence-backed conclusion logged in `DECISIONS.md`
- [ ] The concepts above are defined with no known contradictions
- [x] Tower inventory recorded (`docs/hardware/tower.md`, `docs/apps.md`)
- [ ] License, AI policy and privacy-scrubbing standard chosen (license done: ADR-002)
- [x] First vertical slice agreed: canvas prototype with a controller (ADR-007)
