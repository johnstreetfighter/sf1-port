# AGENTS.md

## Agent skills

### Issue tracker

Issues and specs live in this repo's GitHub Issues, managed with the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

Default vocabulary: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.

## Tests

`cargo nextest run --workspace` runs everything Rust, and `cargo suite` the same built optimized ([cargo-nextest](https://nexte.st), not `cargo test`); tests that need the ROM set skip when `tools/reference/local/roms/sf` is absent. The capture tooling's Python tests and the MAME setup are in `tools/reference/README.md`. Never commit anything under `tools/reference/local/`.

## Versions

Every crate shares the workspace version in the root `Cargo.toml`. Each finished ticket bumps the minor version and a fix on top bumps the patch. In the same commit, update the README's "Current version" line, its Status section, and add a row to its Versions table (version, ticket, what changed). Tag the commit `vX.Y.Z`.

## Milestone 0 branch

Tickets #14 to #21 (milestone 0, #4) are done on the local branch `milestone-0`, which is never pushed, because the copied expanded content includes Capcom-derived files (ADR-0001's amendment). Commit each ticket there without a version bump or tag. When #21 is done, squash the branch into `main` as one commit, bump the version then, tag and push `main` only.
