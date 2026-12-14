# Cyclomatic complexity gate

**Rule:** hard maximum cyclomatic complexity (CCN) of **7** per function or
method. Enforced automatically by `tools/complexity/check.sh` (part of
`ci/check.sh`). **Clippy does not enforce this rule.** Clippy's
`cognitive_complexity` lint measures something else and is not used.

## Tool

**lizard 1.26.1** (`lizard --languages rust --csv`), installed pinned in the
dev image (`pipx install lizard==1.26.1`). `check.sh` applies the threshold
itself and prints one `file:function:ccn` line per offender, exit 1 on any
offender, exit 2 for a missing path (lizard silently accepts missing paths).

Scope: `crates/` and `app/` (when it exists). Tests inside those trees are
gated too (no exemption; keeps the rule simple and tests readable).
Fixtures under `tools/complexity/fixtures/` are only checked by `test.sh`.

### Why lizard and not rust-code-analysis

Both were installed in the dev image and run on the same fixtures
(rust-code-analysis-cli 0.0.25, `-m -O json`, function-space `cyclomatic.sum`):

| Fixture / function | McCabe (as written) | lizard 1.26.1 | rust-code-analysis 0.0.25 |
|---|---|---|---|
| `cc_7.rs` `classify` (6 `if`) | 7 | **7** pass | 7 |
| `cc_8.rs` `classify` (7 `if`) | 8 | **8** fail | 8 |
| `closure_case.rs` `bucket_all` (outer 3 `if` + `for`, closure 3 `if`) | 8 | **8** | 9 (outer, adds closure's base 1) + 4 (closure space) |
| `async_case.rs` `load` (async fn, 7 `if`) | 8 | **8** | 8 |
| `async_case.rs` `spawn_like` (async block, 2 `if`) | 3 | **3** | 3 |
| `match_case.rs` `weekday_name` (8 arms) | 8 | **8** | 9 (counts every arm) |
| `match_case.rs` `is_weekend` (3 arms, one `5 \| 6`) | 3 | **3** | 4 |
| `question_mark_case.rs` `parse_all` (7 `?`) | 8 | **8** | 8 |
| `macro_case.rs` `checked` (7 `&&`/`\|\|` inside `assert!`) | 8 | **8** | 1 (macro args invisible) |

rust-code-analysis was rejected because: it counts every `match` arm (a
7-variant `match` would fail the gate on its own), it double-counts closures
(+1 base each, folded into the parent's sum), it ignores everything inside
macro invocations, and its last release (0.0.25) is from January 2023 with a
correspondingly old tree-sitter Rust grammar. lizard matches McCabe on every
fixture and is actively maintained with explicit Rust handling.

## Counting rules (lizard 1.26.1, verified)

CCN = 1 + one per decision point. Fixture evidence above; other rows were
verified with an ad-hoc probe file in the dev container.

| Construct | Counted | Notes |
|---|---|---|
| `if`, `else if`, `if let`, let-chains `&&` | +1 each `if`, +1 each `&&`/`\|\|` | `else` alone: 0 |
| `while`, `while let`, `for` | +1 | |
| `loop` | 0 | its exits are counted where the `if`/`break` condition is |
| `match` | +1 per arm after the first; `if` guards +1 | `A \| B` patterns: 0 |
| `let ... else` | +1 | |
| `&&`, `\|\|` | +1 each | bitwise `\|`, closure `\|\|`: 0 |
| `?` operator | **+1 each** | it is an early-return branch (fixture `question_mark_case.rs`) |
| `where` clause | +1 | lizard quirk: over-counts by one; accepted as conservative |
| Closures | **counted toward the enclosing function**, no extra base | fixture `closure_case.rs` |
| `async fn`, `async` blocks, async closures | counted like normal code; no exemption | fixture `async_case.rs` |
| Nested `fn` items | separate function; not added to the outer one | |
| Methods in `impl` / trait default methods | each a separate function | |

### Macros

Code is analysed **as written, never expanded** (lizard is a tokenizer; it
does not run rustc).

- Decision points written inside macro invocation arguments
  (`assert!(a || b)`, `vec![...]`, `format!`) **count** toward the enclosing
  function (fixture `macro_case.rs`).
- Code *produced* by a macro (derive macros, `macro_rules!` expansion,
  proc-macros) is never seen and never counted.
- Functions written inside a `macro_rules!` definition body are **not
  reported**. Keep `macro_rules!` bodies trivial; any non-trivial logic
  belongs in a normal function the macro calls. This is a review-checklist
  item, not automated.

### Generated code

There is no generated code in the source tree today. Build-script output goes
to `OUT_DIR` under the target dir, which is not scanned. If generated sources
are ever committed, exclude them **narrowly** by adding an exact glob to
`EXCLUDES` in `check.sh` and documenting it here (path, generator, reason).

### Known limitation

lizard needs reasonably formatted code to recognise function boundaries
(e.g. a whole `#[cfg(test)] mod tests { #[test] fn t() {...} }` on one line
was not reported in a probe). `ci/check.sh` runs `cargo fmt --check` first,
so gated code is always rustfmt-formatted, the form validated here.

## Reproduce

```sh
scripts/dev.sh tools/complexity/test.sh    # fixtures: cc_7 passes, cc_8 etc. fail
scripts/dev.sh tools/complexity/check.sh   # the gate itself
scripts/dev.sh lizard -l rust --csv tools/complexity/fixtures   # raw numbers
```
