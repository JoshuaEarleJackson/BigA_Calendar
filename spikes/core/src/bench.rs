//! Frame statistics overlay and the scripted benchmark (`SPIKE_BENCH=1`).
//!
//! Benchmark: three phases, each 30 warm-up + 240 measured frames, with a
//! continuous repaint every frame:
//! - `full`: whole-year fit (pan is clamped to a no-op at this scale)
//! - `mid`: 4x the fit scale (about one quarter of the year), panning
//! - `max`: max zoom (one day fills the viewport), panning 9 px/frame
//!
//! "cpu" = time the app spends building the frame (framework-specific, see
//! each spike), "wall" = interval between successive frame starts (includes
//! vsync, so it is capped at the display refresh rate).

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::Camera;

const WARMUP: usize = 30;
const FRAMES: usize = 240;
const PAN_PX: f32 = 9.0;

/// Benchmark phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Whole year.
    Full,
    /// 4x fit scale.
    Mid,
    /// Max zoom.
    Max,
}

const PHASES: [(Phase, &str); 3] = [(Phase::Full, "full"), (Phase::Mid, "mid"), (Phase::Max, "max")];

/// Milliseconds since the Unix epoch (startup measurement across processes).
#[must_use]
pub fn epoch_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
}

/// Rolling frame-time window for the debug overlay.
#[derive(Default)]
pub struct FrameStats {
    samples: Vec<f32>,
    next: usize,
}

impl FrameStats {
    const WINDOW: usize = 120;

    /// Record one frame time in ms.
    pub fn push(&mut self, ms: f32) {
        if self.samples.len() < Self::WINDOW {
            self.samples.push(ms);
        } else {
            self.samples[self.next] = ms;
        }
        self.next = (self.next + 1) % Self::WINDOW;
    }

    /// Mean over the window.
    #[must_use]
    pub fn avg(&self) -> f32 {
        if self.samples.is_empty() {
            return 0.0;
        }
        self.samples.iter().sum::<f32>() / self.samples.len() as f32
    }

    /// Max over the window.
    #[must_use]
    pub fn max(&self) -> f32 {
        self.samples.iter().copied().fold(0.0, f32::max)
    }
}

fn p95(v: &mut [f32]) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    v[((v.len() as f32 * 0.95) as usize).min(v.len() - 1)]
}

fn avg(v: &[f32]) -> f32 {
    v.iter().sum::<f32>() / v.len().max(1) as f32
}

/// Scripted benchmark driver. Call [`Bench::begin_frame`] before laying out a
/// frame and [`Bench::end_frame`] after.
pub struct Bench {
    frame: usize,
    dir: f32,
    last_start: Option<Instant>,
    cpu: Vec<f32>,
    wall: Vec<f32>,
    cells: Vec<f32>,
    /// One result line per finished phase.
    pub results: Vec<String>,
}

impl Default for Bench {
    fn default() -> Self {
        Self::new()
    }
}

impl Bench {
    /// New benchmark at frame 0.
    #[must_use]
    pub fn new() -> Self {
        Self {
            frame: 0,
            dir: -1.0,
            last_start: None,
            cpu: Vec::new(),
            wall: Vec::new(),
            cells: Vec::new(),
            results: Vec::new(),
        }
    }

    /// Current phase, `None` when finished.
    #[must_use]
    pub fn phase(&self) -> Option<Phase> {
        PHASES.get(self.frame / (WARMUP + FRAMES)).map(|p| p.0)
    }

    /// Drive the camera for this frame. Returns false when the benchmark is
    /// finished (results are in [`Bench::results`] and were printed).
    pub fn begin_frame(&mut self, cam: &mut Camera) -> bool {
        let Some(phase) = self.phase() else {
            return false;
        };
        let k = self.frame % (WARMUP + FRAMES);
        if k == 0 {
            preset(phase, cam);
        } else {
            let before = cam.offset;
            cam.pan(self.dir * PAN_PX, 0.0);
            if (cam.offset[0] - before[0]).abs() < f32::EPSILON {
                self.dir = -self.dir;
            }
        }
        let now = Instant::now();
        if k > WARMUP
            && let Some(last) = self.last_start
        {
            self.wall.push(now.duration_since(last).as_secs_f32() * 1000.0);
        }
        self.last_start = Some(now);
        true
    }

}

/// `SPIKE_VIEW=full|mid|max`: initial view preset (screenshots).
#[must_use]
pub fn view_from_env() -> Option<Phase> {
    let v = std::env::var("SPIKE_VIEW").ok()?;
    PHASES.iter().find(|p| p.1 == v).map(|p| p.0)
}

/// Put the camera into a benchmark/screenshot preset.
pub fn preset(phase: Phase, cam: &mut Camera) {
        *cam = Camera::fit(cam.viewport[0], cam.viewport[1]);
        match phase {
            Phase::Full => {}
            Phase::Mid => cam.zoom_centre(4.0),
            Phase::Max => {
                cam.zoom_centre(f32::MAX);
                // 10 June 2027: row 5, col 1 + 9 (June starts on Tuesday).
                let r = crate::cell_rect(5, 10);
                cam.centre_on([r[0] + r[2] / 2.0, r[1] + r[3] / 2.0]);
            }
        }
}

impl Bench {

    /// Record the frame's build time and rendered cell count.
    pub fn end_frame(&mut self, cpu_ms: f32, cells: usize) {
        let k = self.frame % (WARMUP + FRAMES);
        if k >= WARMUP {
            self.cpu.push(cpu_ms);
            self.cells.push(cells as f32);
        }
        if k == WARMUP + FRAMES - 1 {
            self.finish_phase();
        }
        self.frame += 1;
    }

    fn finish_phase(&mut self) {
        let name = PHASES[self.frame / (WARMUP + FRAMES)].1;
        let wall_max = self.wall.iter().copied().fold(0.0, f32::max);
        let line = format!(
            "BENCH phase={name} frames={} cpu_avg_ms={:.2} cpu_p95_ms={:.2} wall_avg_ms={:.2} wall_p95_ms={:.2} wall_max_ms={:.2} cells_avg={:.0}",
            self.cpu.len(),
            avg(&self.cpu),
            p95(&mut self.cpu),
            avg(&self.wall),
            p95(&mut self.wall),
            wall_max,
            avg(&self.cells),
        );
        println!("{line}");
        self.results.push(line);
        self.cpu.clear();
        self.wall.clear();
        self.cells.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_three_phases() {
        let mut b = Bench::new();
        let mut cam = Camera::fit(800.0, 600.0);
        let mut n = 0;
        while b.begin_frame(&mut cam) {
            b.end_frame(1.0, 10);
            n += 1;
        }
        assert_eq!(n, 3 * (WARMUP + FRAMES));
        assert_eq!(b.results.len(), 3);
    }
}
