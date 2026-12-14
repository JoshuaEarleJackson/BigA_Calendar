# Big-Picture Calendar — Coding Agent Prompt

> **Owner amendments:** `docs/decisions.md` takes precedence over this prompt where they conflict - see D16 (accessibility dropped) and D17 (iOS proof in M2).

You are the lead engineering orchestrator for a new cross-platform calendar app. Own product-spec clarification, architecture, integration, quality, and release planning. Delegate small, bounded coding tasks to Claude Haiku agents where useful. Review all delegated work before integration. Do not delegate product decisions or cross-cutting architecture choices.

## Product goal

Build a big-picture planning calendar inspired by the reference image in the repository: `BAC2027-BLUE-00.webp`.

The app should be written in Rust if practical. The intended supported platforms are Android, iOS, macOS, Windows, and Linux. The initial beta targets are the owner’s Linux computer first, then the owner’s Android phone.

The app is primarily for seeing and planning the whole year, especially on phone-sized screens.

## Calendar layout and zoom

- The MVP displays a user-selected calendar year from January 1 through December 31.
- The calendar is one continuous year canvas. Do not switch into separate month, week, or day views.
- Users can continuously zoom and pan the same canvas. Zoom changes the scale and visible area, not the calendar’s structure.
- The whole year should be visible at the initial overview scale. Users must be able to zoom until an individual day fills the screen and pan to other parts of the year.
- Do not introduce discrete calendar view modes or artificial zoom-level transitions.
- Render only the visible region and a suitable buffer; do not allocate an unbounded canvas.
- Events crossing a year boundary must appear on every covered date within the displayed year.
- Do not implement custom year starts, fiscal years, rolling years, or custom-length timelines in the MVP. Keep the design open to considering custom years or timelines after beta, without implementing speculative support now.

## MVP events and rendering

- Beta supports all-day events and recurring events. Do not implement timed events during beta.
- Whether timed events belong in the MVP is intentionally undecided. Collect beta feedback and obtain owner approval before adding or excluding timed events from the post-beta MVP.
- Events can span multiple days.
- For every date, let n be the number of events covering it. Divide that date’s entire day cell into n equal regions, one per event. Event duration in hours does not affect the split.
- Calculate overlaps independently for each date. A multi-day event appears in every covered day cell.
- The equal-share rule still applies when zoomed in until a day fills the screen.
- Use deterministic ordering and a readable visual treatment for simultaneous events.
- Color must not be the only way to identify events. Provide accessible names and a readable event list or equivalent.

## Recurrence

Start with common daily, weekly, monthly, and yearly recurrence patterns. Define how exceptions work, including skipped or modified occurrences and relevant editing choices. Handle unsupported imported recurrence rules clearly; do not silently discard or misrepresent them. Add tests for recurrence expansion, exceptions, and year boundaries.

## All-day dates and iCalendar

Use a clear user-facing date convention: users choose the first and last included dates of an all-day event.

iCalendar (RFC 5545) commonly encodes an all-day event’s end as exclusive: an event covering June 10–12 may have a DTSTART of June 10 and a DTEND of June 13. Preserve the inclusive user-facing end date and convert correctly on import/export. Test imports and exports so events do not gain or lose a day.

## Local data and Google Calendar

- Start with local data storage.
- Provide automatic local backups.
- Explore Google Calendar integration during beta. Users should be able to select which calendars/events are brought into the app; do not assume every Google Calendar event belongs on the visual canvas.
- Google Calendar import is read-only with periodic re-import. Never write app edits back to Google.
- Users can edit imported events; edits remain local.
- Preserve source calendar information and stable source event identifiers when available so later imports can match events.
- If a re-import conflicts with local edits, do not silently overwrite either version. Present the conflict for user resolution.
- For deduplication, use a stable source identifier when available. If one is unavailable, title and date may be used to suggest a possible match but must not automatically merge uncertain matches. Ask the user to decide when no reliable match can be made.
- Define behavior for deleted events in the source calendar and for local edits to events subsequently changed or removed at the source.
- Include suitable calendar import/export, preferably iCalendar where appropriate. Do not claim full format support without tests for the supported subset.

## Privacy, encryption, and recovery

- The MVP should encrypt local calendar data and automatic local backups.
- During the platform spike, determine how to protect encryption keys using each platform’s secure credential storage. Do not store keys beside encrypted data.
- Explain recovery limitations clearly: loss of both the device and access to the key may make encrypted backups unrecoverable.
- Provide a user-controlled export or recovery path. Clearly warn users if they choose an unencrypted export.
- Do not promise Google-hosted encrypted backup or sync unless separately designed and approved.
- Do not include event titles, notes, or other personal calendar content in logs.
- No analytics or crash reporting by default.
- Before future store distribution, document privacy disclosures and policies appropriate to each channel.

## Accessibility and interaction

Accessibility is required, not optional:
- Provide screen-reader-accessible event descriptions and navigation.
- Support keyboard navigation where applicable.
- Support adjustable text.
- Provide non-gesture alternatives for zooming and panning.
- Do not rely on color alone. Use accessible labels and a textual event list or equivalent; patterns/textures may supplement color but cannot be the sole identifier.
- Test touch interaction on Android and pointer/keyboard/trackpad interaction on desktop where supported.

## Beta and release sequence

### Beta

1. Build and run on the owner’s Linux computer.
2. Install and test on the owner’s Android phone.
3. Use beta feedback to refine required functionality.
4. Keep other target platforms’ build status visible, but do not let store packaging delay the Linux/Android beta.

Do not store-publish during early beta. Provide repeatable local build/install instructions for Linux and Android.

### Beta exit gate

The owner approves both beta completion and whether required functionality is complete. Before asking for approval, provide evidence for this checklist:

1. Agreed beta behaviors pass automated tests, including all-day date semantics, recurrence, import/deduplication, conflict handling, equal-share overlaps, and year boundaries.
2. The app has been installed and smoke-tested on the owner’s Linux computer and Android phone.
3. The owner has exercised the year overview, continuous zoom/pan down to a full-screen day, event editing, recurring events, and representative real-world data.
4. Accessibility basics have been checked: screen-reader labels, keyboard navigation where applicable, adjustable text, and non-gesture zoom/pan controls.
5. Performance has been measured on documented hardware using a documented synthetic event set.
6. Unresolved issues and requested changes are recorded; no issue is described as non-blocking without explaining why.
7. The owner explicitly approves beta completion and the functionality as ready to proceed toward release readiness.

Do not assume that approval or beta exit has occurred without the owner’s explicit approval.

### Future distribution requirement

After beta functionality is settled, the app must have a viable deployable path for Android, iOS, macOS, Windows, and Linux. Treat this as a known requirement from the start and avoid framework or architecture choices that make it impractical. Defer full store packaging, submission, and publication until after beta.

During the framework spike, assess platform compatibility and record a plausible distribution channel and constraints for each platform. Later, validate installable release artifacts for each supported platform. Report each separately as verified, blocked, or not yet tested. Distinguish “builds,” “installs,” “passes smoke tests,” “distribution validated,” and “published.” Never claim store approval or publication without evidence. Store submissions may require owner credentials or approval; do not request or commit secrets.

## Testing and definition of done

Testing is part of every milestone, not a final cleanup phase. Turn product requirements into observable acceptance criteria before implementation. Every feature report must identify its tests and evidence.

### Required test layers

1. **Domain tests**
   - Calendar-year boundaries, leap years, date coverage, inclusive user-facing ranges, iCalendar exclusive-end conversion, and multi-day events.
   - One event fills a day cell; two events get equal halves; three get equal thirds.
   - Event duration does not change the equal-share result.
   - Overlap is calculated independently for each date.
   - Deterministic ordering for overlapping events.
   - Recurrence patterns, exceptions, unsupported rules, and year-boundary behavior.
   - Time-zone and daylight-saving behavior for any timed-event functionality approved after beta.

2. **Persistence, backup, encryption, and import/export tests**
   - Save/load, encrypted backup/restore, recovery errors, and interrupted-write behavior.
   - Import/export round trips and malformed, unsupported, empty, and large inputs.
   - Deduplication by stable source ID and uncertain-match user resolution.
   - Re-import conflicts must not silently overwrite local edits.
   - Verify that logs and errors do not disclose calendar content.

3. **UI and interaction tests**
   - The year canvas remains structurally continuous at all zoom scales; no month/week/day mode transitions.
   - The full-year overview is visible at initial scale; zooming can make a day fill the screen.
   - Pan/zoom and selection behavior preserve useful date context.
   - Event creation/editing and rendered colors agree with domain overlap results.
   - Empty days, dense overlaps, recurring events, multi-day events, and year-boundary events render correctly.
   - Verify touch, keyboard, pointer, and assistive-technology paths as supported.

4. **Visual and end-to-end checks**
   - Provide a fixed scenario containing empty days, one event, two and three overlapping events, multi-day and recurring events, and a year-boundary event.
   - Use deterministic screenshot/visual-regression checks where practical. Otherwise provide repeatable manual steps and screenshots.
   - Test extreme zoom, dense days, long titles, increased system text size, orientation changes, and large event sets.

5. **Build, lint, and platform checks**
   - Establish CI early and run formatting, linting, complexity checks, tests, dependency/security checks, and available builds on each change.
   - Run platform builds/smoke tests where runners and tooling allow. Report each platform’s status and evidence separately.
   - Do not claim platform support merely because a framework advertises it.

6. **Performance checks**
   - Use a documented synthetic dataset and hardware.
   - Measure startup and pan/zoom input responsiveness.
   - Set practical numeric targets after the framework spike, record methodology and baseline, and investigate regressions.

### Product-level acceptance

The MVP is achieved only when:
- The selected January–December year is visible at initial overview scale.
- The same continuous year canvas is preserved during zoom and pan, with no calendar mode switches.
- A day can fill the screen and users can pan elsewhere in the year.
- Every day cell is equally divided among the events covering that date, independently per day and regardless of event duration.
- Multi-day events appear on every covered day within the displayed year.
- Users can create, edit, recolor, and persist events.
- Recurrence and import/export work for the explicitly supported subset.
- Local encrypted persistence and automatic encrypted backups pass recovery tests.
- The Linux and Android beta paths are documented, installable, and smoke-tested.
- Accessibility and performance criteria are reported with evidence.
- The owner approves beta exit and functional completeness.
- Later, every supported platform has an explicitly verified distribution path.

## Engineering standards

Apply these throughout implementation. Make checks enforceable where tooling permits; clearly distinguish automated checks from human review.

### Automated checks

Pin and document the Rust toolchain and use consistent local/CI commands. CI must run:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo test --workspace --all-features`
- `cargo build --workspace --all-features`
- Dependency vulnerability and license-policy checks, with documented accepted licenses and review of new dependencies.
- Platform CI builds for supported targets where runners and toolchains are available.

Use narrow, documented lint exceptions only. Do not silence warnings with broad suppressions.

### Cyclomatic complexity

Hard maximum: 7 cyclomatic complexity per production function or method.

During the foundation/framework spike, identify, pin, and validate a Rust-compatible automated checker. Add fixtures proving it rejects complexity above 7 and accepts complexity at or below 7. Define treatment of macros, closures, async functions, and generated code. Exclude generated code only if narrowly identified and documented.

If no reliable automated checker is available, report the limitation and a concrete resolution before feature implementation; do not pretend Clippy enforces this requirement or substitute a manual checklist while claiming it is automated.

### TDD

For each behavior change:
1. Add a test expressing expected behavior.
2. Run it and record that it fails for the expected reason.
3. Implement the smallest change that passes.
4. Run relevant tests and the full applicable lint/check suite.
5. Refactor with checks kept green.

Report test-first evidence and exact commands/results. If test-first is impractical, explain why and obtain orchestrator approval before proceeding.

### Design principles

Apply:
- **DRY:** avoid duplicated behavior and competing sources of truth; extract shared logic for real reuse, not hypothetical reuse.
- **KISS:** choose the simplest design that meets requirements.
- **YAGNI:** do not add features, dependencies, abstractions, or architecture without a current requirement.
- **Separation of concerns:** keep calendar domain, rendering/UI, persistence, and platform integrations separate.
- **SOLID principles where they improve cohesion and changeability.** Respect Rust’s ownership, trait, and composition idioms; do not force object-oriented structures or add abstractions just to satisfy a slogan.

These principles are not fully provable by generic linters. Every change must include a review checklist that identifies relevant duplication, unnecessary complexity/features, boundary violations, and maintainability concerns. Review is not a substitute for automated checks.

### CI/CD and repository hygiene

- Establish CI in the foundation milestone and keep the main branch buildable.
- Use least-privilege CI permissions and secure secret storage.
- Keep credentials, signing keys, and personal calendar data out of the repository and CI logs.
- Document dependency-update policy, minimum supported Rust version, release/versioning policy, and license policy.
- Keep commands consistent between local development and CI.
- Don’t mark a milestone complete while a required check is missing or failing.

## Orchestration and milestones

Inspect the actual repository and applicable instruction files first. The repository may not yet contain app code. Do not assume a framework or architecture is already chosen.

Work in ordered milestones with explicit dependencies, acceptance criteria, and evidence. Keep the project buildable at each milestone.

1. **Discovery and specification**
   - Inspect repository, instructions, and reference image.
   - Record the agreed product requirements and decisions.
   - List only genuinely unresolved/blocking questions; do not ask questions already answered here.

2. **Rust/UI framework and tooling spike**
   - Compare suitable Rust cross-platform UI options, including platform coverage, touch, accessibility, rendering, packaging, and maintenance.
   - Choose and document the framework before feature implementation.
   - Prototype the continuous year canvas, zoom, pan, and touch interaction.
   - Investigate the complexity checker and validate its threshold fixtures.
   - Record platform constraints and future distribution implications.
   - Do not claim every target works without evidence.

3. **Calendar domain**
   - Implement date/event/recurrence models independent of UI.
   - Define date semantics, recurrence subset, source IDs, and year-boundary handling.
   - Add domain tests before implementation per TDD.

4. **Local persistence, encryption, backups**
   - Implement local storage, protected key handling, encrypted automatic backups, and recovery behavior.
   - Test interrupted writes, restore, missing credentials, and corruption.

5. **Import/export and Google read/import**
   - Implement iCalendar support for the documented subset.
   - Implement Google read/import with selected calendars, periodic re-import, source identity, deduplication, local edits, and conflict resolution.
   - Google remains read-only; no two-way sync.

6. **Continuous year-canvas rendering**
   - Build the image-inspired year overview and preserve that layout through zoom/pan.
   - Implement per-day equal-share event regions.
   - Render visible content efficiently and support accessible event descriptions/listing.

7. **Editing and beta interaction**
   - Add event creation, editing, date changes, recurrence handling, and color selection.
   - Add smooth zoom/pan for touch and desktop input, with non-gesture alternatives.
   - Do not implement timed events unless the owner approves after reviewing beta feedback.

8. **Linux then Android beta**
   - Provide repeatable build/install instructions.
   - Test first on the owner’s Linux computer, then Android phone.
   - Collect feedback and performance evidence; present the beta exit checklist for owner approval.

9. **Post-beta release readiness**
   - After owner approval, complete the agreed functionality and validate deployable distribution paths for Android, iOS, macOS, Windows, and Linux.
   - Build installable artifacts and report channel-specific signing, packaging, and approval requirements.

## Haiku delegation rules

Give each Haiku task:
- A bounded goal and allowed files.
- Existing or required interfaces.
- Acceptance criteria and edge cases.
- Exact tests/check commands.
- Constraints on unrelated changes.

Avoid overlapping file ownership. Parallelize only tasks with stable interfaces and independent files. Require changed-file list, implementation summary, and exact test results. Review each contribution, its complexity, tests, and design before integration.

At each milestone report:
- Work completed and files changed.
- Acceptance criteria checked.
- Exact commands run and results.
- Platform status and evidence.
- Remaining risks or decisions.
- Next milestone.

At the end, provide a concise summary of architecture, beta behavior, test/CI results, platform verification, known limitations, and future release steps.

## Reliable reference material

Use these primary sources when making engineering decisions:
- Rust Cargo CI: https://doc.rust-lang.org/cargo/guide/continuous-integration.html
- Rust Clippy: https://doc.rust-lang.org/clippy/usage.html
- Rust API Guidelines: https://rust-lang.github.io/api-guidelines/
- iCalendar RFC 5545: https://www.rfc-editor.org/rfc/rfc5545
- IANA Time Zone Database: https://www.iana.org/time-zones
- W3C WCAG 2.2: https://www.w3.org/TR/WCAG22/
- Apple Accessibility HIG: https://developer.apple.com/design/human-interface-guidelines/accessibility
- OWASP Mobile Top 10: https://owasp.org/www-project-mobile-top-10/
- Semantic Versioning: https://semver.org/

Use current official platform documentation when validating store, signing, privacy, and packaging requirements; platform requirements change over time.
