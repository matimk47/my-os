# AGENTS.md

my-os: a minimal, cohesive Linux OS for one owner's gaming/dev tower and a future battery-first laptop. The repo's readers are agents. The owner does not read it.

**Phase: research and desktop prototype.** The prototype (ADR-007) may be written now. Code for the installed OS waits for the exit criteria in `PROJECT_ANCHOR.md`.

## Read
1. `ROADMAP.md`, "Now" section: current state and next task.
2. `PROJECT_ANCHOR.md`: ranked goals, non-goals, open concepts, exit criteria.

Then only what the task needs:

| File | Holds |
|---|---|
| `DECISIONS.md` | Settled decisions (ADRs). Binding. |
| `RESEARCH.md` | Research backlog, evidence, known conflicts in the plan |
| `QUESTIONS.md` | Questions waiting for the owner |
| `docs/architecture.md` | Planned stack and repo layout. Assumptions, not decisions. |
| `docs/ux-spec.md` | Look, keybinds, modes, process states |
| `docs/spatial.md` | Canvas, console, glasses and 3D views; several people at once |
| `prototype/README.md` | The canvas and controller prototype: running, testing, controls |
| `docs/gotchas.md` | Numbered traps. Check before designing a subsystem. |
| `docs/apps.md` | Apps the owner needs, and their status |
| `docs/hardware/tower.md` | Verified inventory of the dev/test machine |
| `docs/hardware/laptops.md` | Laptop targets, prices, XR glasses, parked phone track |

## Owner's role
End user and tester. Agents make technical decisions, with evidence, and log them. Ask the owner only about goals, feel, and the approvals below. Write to them in plain language and never send them to a repo file for an answer. Put non-blocking questions in `QUESTIONS.md`; raise them at the end of a session.

## Needs the owner's explicit approval
- Any write to disks, partitions, filesystem layout, bootloaders, EFI entries or firmware
- Reboots, and changes to the installed Artix system or its packages
- Spending money, releases, public posts, issues or PRs on other projects

## Safety
- The dev machine is the owner's daily computer. Artix must stay untouched and bootable.
- Always keep a known-good kernel and boot entry before switching to a new one.
- This repo is public. Never commit names, emails, hostnames, serials, UUIDs, MACs, IPs, SSIDs, tokens, or anything from `notes/` (local only).
- Never submit AI-generated work to projects that ban it (`docs/gotchas.md` #15).

## Working rules
- Primary sources first. Mark every claim verified (with link and date) or unverified. Figures from the owner's notes are unverified until checked.
- Never silently change a settled decision or widen scope. Add a superseding ADR instead.
- One fact lives in one file; link to it elsewhere. Update docs in the same commit as the change.
- One logical change per commit. Docs may go straight to `main`; code goes through a PR with green CI.
- Before pushing, run `scripts/check-docs.sh`.
- Before ending a session, update "Now" in `ROADMAP.md`.
