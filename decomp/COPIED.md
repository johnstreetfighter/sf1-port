# The copy of sf1-decomp v1.2.0

Everything in this folder except this note is sf1-decomp at tag `v1.2.0`, commit `efe8427897c32bbcc492f879fc40dd9709178d1a`. It was exported with `git archive v1.2.0` and copied in by DF3 (#445), as ADR-0037 and the move's design (`docs/design/2026-12-25-decomp-foundation-design.md`) decided. sf1-decomp stays the owner's private project and is not tracked from here. The copy grows in this repository.

Its documents, ADRs (`docs/adr/`, with their own numbers) and glossary (`GLOSSARY.md`) are here as they came. sf1-port's own ADRs are in the repository's `docs/adr/`. Where the two vocabularies differ, sf1-decomp's terms win for the 1987 core, and `CONTEXT.md` holds the rest.

## What was changed, and why

Nothing was changed beyond names and paths:

- **Its workspace files are kept as records, not used.** sf1-port's root `Cargo.toml` is the workspace, and a second workspace root here would conflict with it. So sf1-decomp's `Cargo.toml` is renamed `workspace-v1.2.0.toml`, and its `Cargo.lock` is renamed `Cargo-v1.2.0.lock`. The crates are members of the root workspace, and the root `Cargo.lock` resolves them.
- **Four package names clash with the translation's crates.** Until cut-over they are named:

  | Folder | Package |
  |---|---|
  | `crates/sf-engine` | `lifted-engine` |
  | `crates/sf-video` | `lifted-video` |
  | `crates/sf-audio` | `lifted-audio` |
  | `crates/sf-compare` | `lifted-compare` |

  The copied crates that depend on them name them by their plain names through `package =`, so their source is unchanged. The four crates' own tests and examples, and `lifted-compare`'s binary, name their crate `lifted_engine`, `lifted_video` and `lifted_compare`. The guard tests' searches for `sf_engine::projection` and `sf_engine::seam` in other crates' source keep the plain name, because that is what those crates write. `lifted-compare`'s CLI test runs `CARGO_BIN_EXE_lifted-compare`.
- **Version and dependencies.** Each crate's `version.workspace = true` became `version = "1.2.0"`. The root workspace's own version is sf1-port's. `zip` and `sevenz-rust2` were added to the root's workspace dependencies, pinned exactly as before.
- **The lockfile tests** of `sf-z80-diff`, `sf-ym2151-diff` and `sf-m68k-diff` read the root `Cargo.lock` (`../../../../Cargo.lock`).
- **Links to sf1-decomp's own tracker**, which is private, now read as plain text: `sf1-decomp #13`, not a link. `docs/provenance.md` names the owner's `sf1-port` without the account.

## Known not to pass here yet (DF4, #446)

These are left to DF4, which makes the copied guard and ROM-free tests pass here:

- `sf-scenario`'s `milestone0_audit` reads `Cargo.toml` at this folder's root, which is now `workspace-v1.2.0.toml`.
- The lockfile tests now read a lockfile that also holds the translation's crates. That includes `crates/sf-audio`, which depends on `ymfm-sys`.

## The three optional fixes only sf1-decomp has

The three are: a knock-out on the last tick of TIME counts, shurikens are aimed, and bonus blocks pay in full. They are off, as every optional fix is by default (`OptionalFixes::faithful()`). Nothing in the shipped game reaches them. `sf-runner`, the only place a player could switch them on, is not sf1-port's host.
