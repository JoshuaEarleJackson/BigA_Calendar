//! THROWAWAY M2 spike code. Shared by spikes/egui and spikes/slint so both
//! prototypes draw the same model and the comparison is fair.
//! Never import this from crates/.

mod bench;
mod camera;
mod events;
mod year;

pub use bench::{Bench, FrameStats, Phase, epoch_ms, preset, view_from_env};
pub use camera::{Camera, CellRange};
pub use events::{Event, Pattern, coverage, day_label, demo_events, synthetic_events};
pub use year::{Day, MONTH_ABBR, MONTH_NAMES, WEEKDAY_NAMES, Year};

/// Year shown by every spike (hardcoded, spike scope).
pub const YEAR: i32 = 2027;
/// Columns: 6 (max Monday-start offset) + 31.
pub const COLS: usize = 37;
/// Month rows.
pub const ROWS: usize = 12;

/// World geometry in abstract units (screen px = world * camera scale).
pub const CELL_W: f32 = 30.0;
/// Cells are taller than wide, like the reference poster.
pub const CELL_H: f32 = 48.0;
/// Month label column width.
pub const LABEL_W: f32 = 60.0;
/// Title band height.
pub const TITLE_H: f32 = 70.0;
/// Outer margin.
pub const MARGIN: f32 = 10.0;
/// Whole world (poster) size.
pub const WORLD_W: f32 = LABEL_W + COLS as f32 * CELL_W + MARGIN;
/// Whole world (poster) size.
pub const WORLD_H: f32 = TITLE_H + ROWS as f32 * CELL_H + MARGIN;

/// `[top, bottom]` logical px reserved for the status bar and the
/// navigation/home bar on phones. SPIKE SHORTCUT: a fixed guess instead of the
/// real window insets (proper safe-area handling is M6). Zero on desktop.
#[cfg(any(target_os = "android", target_os = "ios"))]
pub const SAFE_INSET: [f32; 2] = [48.0, 48.0];
/// `[top, bottom]` safe-area inset; desktop windows have no system bars.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub const SAFE_INSET: [f32; 2] = [0.0, 0.0];

/// Number of events in the synthetic perf set.
pub const SYNTHETIC_COUNT: usize = 2000;

/// `SPIKE_EVENTS=synthetic` loads the 2,000-event set (desktop; Android uses
/// the demo set unless the spike passes `true` to [`load_events`]).
#[must_use]
pub fn use_synthetic() -> bool {
    std::env::var("SPIKE_EVENTS").is_ok_and(|v| v == "synthetic")
}

/// `SPIKE_BENCH=1` runs the scripted benchmark, prints results and exits.
#[must_use]
pub fn bench_requested() -> bool {
    std::env::var("SPIKE_BENCH").is_ok_and(|v| v == "1")
}

/// `SPIKE_FULLSCREEN=1`: start fullscreen (clean screenshots).
#[must_use]
pub fn fullscreen_requested() -> bool {
    std::env::var("SPIKE_FULLSCREEN").is_ok_and(|v| v == "1")
}

/// Demo events, plus the synthetic set when requested (or benchmarking).
#[must_use]
pub fn load_events(force_synthetic: bool) -> Vec<Event> {
    let mut ev = demo_events();
    if force_synthetic || use_synthetic() || bench_requested() {
        ev.extend(synthetic_events(SYNTHETIC_COUNT));
    }
    ev
}

/// World rectangle `[x, y, w, h]` of grid cell (row, col).
#[must_use]
pub fn cell_rect(row: usize, col: usize) -> [f32; 4] {
    [
        LABEL_W + col as f32 * CELL_W,
        TITLE_H + row as f32 * CELL_H,
        CELL_W,
        CELL_H,
    ]
}

/// Equal-share split: region `i` of `n` inside a day cell as `(y0, y1)`
/// fractions of the cell height (horizontal bands, top to bottom).
#[must_use]
pub fn share(i: usize, n: usize) -> (f32, f32) {
    let n = n.max(1) as f32;
    (i as f32 / n, (i as f32 + 1.0) / n)
}

/// Weekend columns (Monday-start grid): col % 7 is 5 (Sat) or 6 (Sun).
#[must_use]
pub fn is_weekend_col(col: usize) -> bool {
    col % 7 >= 5
}
