# Decisions log

Agreed product and engineering decisions. Change a decision only with owner
approval; record the change here with the date and reason.

| # | Area | Decision | Status |
|---|------|----------|--------|
| D1 | Layout | Year grid: 12 month rows x **37 weekday-aligned columns**, **Monday-start**. Each month row begins in the column of its first day's weekday; 37 = 6 (max offset, month starting on Sunday) + 31 (longest month). Weekend columns are shaded. Matches the reference image `BAC2027-BLUE-00.webp`. | Agreed |
| D2 | Year | Displayed range is the user-selected calendar year, Jan 1 - Dec 31. No fiscal/rolling/custom years in the MVP. | Agreed |
| D3 | Events | **All-day events only during beta.** Timed events are undecided for the post-beta MVP and need owner approval after beta feedback. | Agreed |
| D4 | Dates | All-day events store **inclusive** `first_date` and `last_date` (what users pick). iCalendar's exclusive `DTEND` is converted on import (`last_date = DTEND - 1 day`) and export (`DTEND = last_date + 1 day`). | Agreed |
| D5 | Storage | **Single encrypted data file**, written atomically (write temp file, fsync, rename), with **rotating encrypted backups**. Keys live in platform secure credential storage, never beside the data. Exact crypto/key-store choices are made in M4. | Agreed (details M4) |
| D6 | Recurrence | Own supported subset of RFC 5545: `FREQ=DAILY/WEEKLY/MONTHLY/YEARLY`, `INTERVAL`, `COUNT` or `UNTIL`, `BYDAY` (weekly only), `EXDATE`, and `RECURRENCE-ID` overrides. Unsupported imported rules are **preserved raw, shown read-only, and flagged** to the user - never silently dropped or approximated. | Agreed |
| D7 | Ordering | Deterministic order of events sharing a day: `first_date` asc, then span (days) desc, then title, then id. | Agreed |
| D8 | Overlap | Each day cell is split into n equal regions for the n events covering that date, independently per date, regardless of duration. | Agreed |
| D9 | Toolchain | All toolchains (Rust, Android SDK/NDK, Java, analysis tools) live in the Docker dev image `docker/Dockerfile`; the host needs only git + docker. Owner uses rootless Docker. | Agreed |
| D10 | CI | No hosted CI. CI is the local script `ci/check.sh`, run via `scripts/dev.sh` and the `.githooks/pre-push` hook. | Agreed |
| D11 | Android | Android 12+ (**minSdk 31**). | Agreed |
| D12 | UI framework | **TBD in M2.** Shortlist: egui/eframe, Slint, Tauri v2. Chosen on platform coverage (Android/iOS/macOS/Windows/Linux), touch, accessibility, rendering, packaging, maintenance. | Open (M2) |
| D13 | Complexity | Hard max cyclomatic complexity 7 per production function, enforced by `tools/complexity/check.sh`. See `docs/complexity.md`. | Agreed |
| D14 | Rust | Pinned toolchain 1.100.1 (`rust-toolchain.toml`), edition 2024, MSRV = pinned version. | Agreed |
| D15 | License | Project license **`MIT OR Apache-2.0`** (`LICENSE-MIT`, `LICENSE-APACHE`). Dependency license allow-list unchanged (`deny.toml`). | Agreed (owner, 2026-12-09) |
