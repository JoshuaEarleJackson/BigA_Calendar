# Decisions log

Agreed product and engineering decisions. Change a decision only with owner
approval; record the change here with the date and reason.

| # | Area | Decision | Status |
|---|------|----------|--------|
| D1 | Layout | Year grid: 12 month rows x **31 columns**; day *n* of every month is in column *n* (day 1 in the far-left column), with **no weekday offset**. This departs from the reference image `BAC2027-BLUE-00.webp`, whose rows are weekday-aligned (owner change 2026-12-14, replacing the earlier 37-column Monday-aligned grid). Weekend (Saturday/Sunday) cells are shaded individually by that day's weekday. Each day cell shows the full weekday name ("Monday" ... "Sunday") with the day number when the cell is zoomed large enough for the text to fit, and hides it otherwise (no abbreviation). Cells after a month's last day (e.g. 29-31 Feb, 31 Apr) are drawn blank/greyed. No 1-31 column header. | Agreed (amended by owner, 2026-12-14) |
| D2 | Year | Displayed range is the user-selected calendar year, Jan 1 - Dec 31. No fiscal/rolling/custom years in the MVP. | Agreed |
| D3 | Events | **All-day events only during beta.** Timed events are undecided for the post-beta MVP and need owner approval after beta feedback. | Agreed |
| D4 | Dates | All-day events store **inclusive** `first_date` and `last_date` (what users pick). iCalendar's exclusive `DTEND` is converted on import (`last_date = DTEND - 1 day`) and export (`DTEND = last_date + 1 day`). | Agreed |
| D5 | Storage | **Single encrypted data file**, written atomically (write temp file, fsync, rename), with **rotating encrypted backups**. Keys live in platform secure credential storage, never beside the data. Exact crypto/key-store choices are made in M4. | Agreed (details M4) |
| D6 | Recurrence | Own supported subset of RFC 5545: `FREQ=DAILY/WEEKLY/MONTHLY/YEARLY`, `INTERVAL`, `COUNT` or `UNTIL`, `BYDAY` (weekly only), `EXDATE`, and `RECURRENCE-ID` overrides. Unsupported imported rules are **preserved raw, shown read-only, and flagged** to the user - never silently dropped or approximated. | Agreed |
| D7 | Ordering | Deterministic order of events sharing a day: `first_date` asc, then span (days) desc, then title, then id. | Agreed |
| D8 | Overlap | Each day cell is split into n equal regions for the n events covering that date, independently per date, regardless of duration. | Agreed |
| D9 | Toolchain | All toolchains (Rust, Android SDK/NDK, Java, analysis tools) live in the Docker dev image `docker/Dockerfile`; the host needs only git + docker. Owner uses rootless Docker. | Agreed |
| D10 | CI | No hosted CI. CI is the local script `ci/check.sh`, run via `scripts/dev.sh` and the `.githooks/pre-push` hook. The repository is mirrored to the public GitHub repo `JoshuaEarleJackson/BigA_Calendar` (backup and transfer to the owner's Mac); this is not hosted CI. | Agreed (amended by owner, 2026-12-14) |
| D11 | Android | Android 12+ (**minSdk 31**). | Agreed |
| D12 | UI framework | **TBD in M2.** Candidates: egui/eframe, Slint (Tauri v2 spike abandoned, reason not recorded). Criteria in order: (1) runs on a real iPhone (gate, D17); (2) phone performance and app size (Android, iOS); (3) desktop performance; (4) packaging and maintenance; (5) licensing (Slint royalty-free licence acceptable to the owner, needs a narrow `deny.toml` exception if chosen). Evidence: `docs/spike-evidence/`. | Open (M2) |
| D13 | Complexity | Hard max cyclomatic complexity 7 per production function, enforced by `tools/complexity/check.sh`. See `docs/complexity.md`. | Agreed |
| D14 | Rust | Pinned toolchain 1.100.1 (`rust-toolchain.toml`), edition 2024, MSRV = pinned version. | Agreed |
| D15 | License | Project license **`MIT OR Apache-2.0`** (`LICENSE-MIT`, `LICENSE-APACHE`). Dependency license allow-list unchanged (`deny.toml`). | Agreed (owner, 2026-12-09) |
| D16 | Accessibility | **No accessibility requirements** (screen reader, keyboard navigation, adjustable text, non-gesture controls, colour-independence). Overrides the 'Accessibility and interaction' section of `CODING_AGENT_PROMPT.md` and every accessibility test, acceptance and beta-exit item there. | Agreed (owner, 2026-12-14) |
| D17 | iOS | The UI framework must be **proven on a real iPhone during M2**, before D12 is decided. iOS builds run on the owner's Mac (MacBookPro11,4; macOS via OpenCore Legacy Patcher if the test iPhone needs Xcode 15+) outside the Docker image - a documented exception to D9, as Apple tooling is macOS-only. Beta order is otherwise unchanged. | Agreed (owner, 2026-12-14) |
