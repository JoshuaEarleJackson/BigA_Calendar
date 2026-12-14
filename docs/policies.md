# Project policies

## Minimum supported Rust version (MSRV)

- The toolchain is pinned exactly in `rust-toolchain.toml` (currently 1.100.1).
- `workspace.package.rust-version` (MSRV) equals the pinned minor version
  (`1.100`). We do not promise support for older compilers.
- Toolchain bumps are a deliberate change: update `rust-toolchain.toml` and
  `rust-version` together, rebuild the dev image (`scripts/dev.sh` does this
  automatically when the file changes), run `ci/check.sh`, and note the bump
  in the commit message.

## Dependencies

- **YAGNI:** add a dependency only for a current requirement. Prefer the
  standard library or a small amount of own code for trivial needs.
- **Review before adding** (recorded in the PR/commit message): purpose,
  license, maintenance activity, transitive dependency count, `unsafe` usage,
  and whether a lighter alternative exists.
- `Cargo.lock` is committed. Builds in CI use it as-is.
- `cargo deny check` (licenses, bans, sources, advisories) and `cargo audit`
  run in `ci/check.sh` and must pass.
- **Updates:** run `cargo update` deliberately (at least monthly, and promptly
  for security advisories), review the lockfile diff, and run the full suite.
  Major-version upgrades are separate commits.
- Only crates.io is an allowed source; git dependencies need a recorded
  exception in `deny.toml` with a reason.
- Advisory ignores need the advisory id, reason, and a review date.

## Licenses

- Project license: **`MIT OR Apache-2.0`** - decided (owner, 2026-12-09),
  the Rust ecosystem dual-license convention. Texts in `LICENSE-MIT` and
  `LICENSE-APACHE`; declared once in `workspace.package.license`.
  Contributions are dual licensed as above (see README "Contribution").
- Allowed dependency licenses (enforced by `deny.toml`): MIT, Apache-2.0,
  Apache-2.0 WITH LLVM-exception, BSD-2-Clause, BSD-3-Clause, ISC, Zlib,
  Unicode-3.0, Unicode-DFS-2016.
- Anything else (including copyleft such as GPL/LGPL/MPL) needs explicit owner
  approval and a documented, narrow `deny.toml` exception.

## Versioning and releases

- [Semantic Versioning](https://semver.org/). Pre-1.0 (`0.y.z`) during beta:
  minor bumps may break data formats or behavior; patch bumps are fixes.
- A release requires a green `ci/check.sh` on the tagged commit, an updated
  changelog entry, and a git tag `vX.Y.Z`.
- Persisted data formats carry a version; any format change ships with a
  migration and tests.
- No store publishing during beta. Signing keys never enter the repository
  (`*.keystore`, `*.jks`, `.env` are git-ignored).

## Privacy

- **No analytics, telemetry, or crash reporting.** None by default; adding any
  requires owner approval and a privacy disclosure.
- **No calendar content in logs or error messages**: no event titles, notes,
  locations, attendees, or raw iCalendar data. Log ids, counts, and error
  kinds only. Tests must verify this for persistence/import errors.
- Personal calendar data and exports stay out of the repository (`*.ics` is
  git-ignored except under `fixtures/`, which must contain synthetic data only).
- Unencrypted exports must warn the user clearly.

## Lints and complexity

- Clippy `pedantic` is enabled at warn level and CI denies warnings.
- Lint exceptions must be narrow (item-level `#[expect(..., reason = "...")]`),
  never crate-wide blanket `allow`s.
- Cyclomatic complexity hard max 7 per production function, enforced by
  `tools/complexity/check.sh` (not by Clippy). See `docs/complexity.md`.
