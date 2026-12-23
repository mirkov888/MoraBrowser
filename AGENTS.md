# Instructions for AI Agents

These instructions apply to every AI assistant or coding agent working in this repository.

## Mandatory reading

Before editing, read in this order:

1. `README.md`
2. `AI_CONTEXT.md`
3. `CURRENT_STATE.md`
4. `ROADMAP.md`
5. `docs/ARCHITECTURE.md`
6. Relevant source files, tests, and recent commit history

If the repository state conflicts with these notes, **the checked-in code and latest verified CI results are authoritative**. Update the notes to resolve the discrepancy.

## Working rules

- The project is **Mora Browser**, a Rust-centered desktop browser project.
- Initial target: Debian 12 Bookworm + XFCE on Linux.
- Planned initial shell: Tauri 2; planned Linux page renderer: system WebKitGTK.
- Be explicit that WebKitGTK renders web content. Do not claim the initial browser engine is written in Rust.
- Do not invent test results, completed features, versions, benchmark numbers, or compatibility.
- Inspect the repository and current branch before editing. Preserve existing user work.
- Make focused changes. Avoid unrelated refactors and destructive commands.
- Do not add telemetry, analytics, account sign-in, cloud sync, or data collection without explicit product approval.
- Never commit credentials, API keys, cookies, browsing history, downloaded files, or personal data.
- Prefer established, maintained Rust crates. Review license, maintenance, security, and platform support before adding dependencies.
- Keep privacy and security defaults conservative. Explain trade-offs for fingerprinting defenses, ad blocking, DNS, and private mode.
- Do not describe private browsing as anonymous; it only limits local persistence and does not hide traffic from networks or websites.
- Add tests for non-trivial logic and run formatting, linting, tests, and builds where the environment permits.
- Report exact commands and outcomes. Clearly distinguish not-run, failed, and passed checks.
- Never force-push, rewrite history, delete branches, or change repository visibility/settings without explicit authorization.

## Continuity / handoff protocol

At the end of each meaningful work session:

1. Update `CURRENT_STATE.md` with the actual branch, commit, implementation status, checks run, blockers, and the single next task.
2. Update `ROADMAP.md` when phase status or priorities change.
3. Add a concise entry to `CHANGELOG.md` for user-visible or structural changes.
4. Update `AI_CONTEXT.md` and architecture docs when durable decisions change.
5. Commit documentation updates with the code they describe where practical.

When resuming, do not ask the user to repeat information already documented. First inspect the repo, read these files, and verify the current state.

## Definition of done

A task is done only when the code is present, relevant checks have been run (or limitations stated), and documentation accurately reflects the result. A successful commit alone does not prove the application builds or works.
