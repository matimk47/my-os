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
