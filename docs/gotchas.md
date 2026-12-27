# Gotchas

Numbers are stable; other docs refer to them. From the owner's notes, so verify upstream facts before relying on them.

1. **Frozen clipboard/drag-and-drop deadlock.** Compositor uses non-blocking reads with short timeouts so a frozen client cannot hang the shell.
2. **Never freeze critical services:** seatd, pipewire, nftables, control-d, compositor. Detach or mute a client's audio before freezing it.
3. **Frozen sockets die.** Long freezes kill TCP/TLS sessions. Auto-apply Keep Awake during downloads and file copies.
4. **RAM hoarding.** The PSI guard must kill LRU frozen slices before OOM, especially at 16 GB.
5. **Firewall before network.** Load the nftables baseline in Stage 0, before Stage 1 enables any interface.
6. **NVIDIA lockstep.** Module and userspace versions must match exactly, including any copy inside a sandbox; rebuild the module before changing the default boot entry.
7. **NVIDIA Wayland flicker and lockout.** Implement `linux-drm-syncobj-v1` early; keep Ctrl+Alt+F2 working.
8. **Kernel anti-cheat** games will not run in glibc-box in any setup.
9. **Sandbox identity (if glibc-box stays).** Match UID/GID, isolate per-app XDG config/cache, forward URLs with the `xdg-open` shim, check `CONFIG_USER_NS=y` and device nodes.
10. **XR unplug or suspend.** Re-enable the internal screen if no external display remains; re-clamp window and cursor coordinates.
11. **Input and localization.** Wire XKB, dead keys/AltGr (Polish) and fallback/emoji fonts early, in compositor, reader, files and terminal.
12. **Shared ESP space.** Two systems' kernels fill it fast. Keep kernels elsewhere or cap at 2-3. See conflict C2 in `RESEARCH.md`.
13. **Bug report privacy.** `--redact` scrubs SSIDs, MACs, IPs, usernames, tokens and env secrets before anything is uploaded.
14. **License hygiene.** `cargo-deny` allowlist (MIT, Apache-2.0, BSD, ISC) from day one; keep `THIRD_PARTY_LICENSES` and `// Adapted from <project> (<license>)`. Apache-2.0 is compatible with GPLv3, not GPLv2-only. Copy behaviour and UX (lf, yazi, Hyprland, Waybar), not code; use pinned crates for hard internals (PDF/EPUB, fonts, decoders).
15. **Upstream AI policies.** Linux accepts AI-assisted patches with human review and Signed-off-by. Debian, Fedora, NixOS and Arch generally allow transparent use. Nura (formerly postmarketOS) and Gentoo ban it: read-only for us, no PRs or issues. Recheck before contributing anywhere.
16. **GitHub limits.** Actions unmetered on public repos (10 GB cache); release assets up to 2 GiB (use `gh` above 25 MB); Git blocks files over 100 MiB. Users bring their own firmware, keys and media. Donations are realistically ~$0-100/month (Liberapay, Ko-fi, Patreon); do not rely on GitHub Sponsors alone.
17. **Regressions.** Revert changes that raise wattage by more than 5% or break suspend. Never touch other systems' EFI entries, or phone ABL/XBL/modem blobs. Give the owner clear steps for anything physical: reboots, BIOS, cables, buttons.
