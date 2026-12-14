//! Continuous pan/zoom camera over the world (poster) rectangle.
//! screen = world * scale + offset.

use crate::{CELL_H, CELL_W, COLS, LABEL_W, ROWS, TITLE_H, WORLD_H, WORLD_W};

/// Camera state for one viewport.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    /// Screen px per world unit.
    pub scale: f32,
    /// Screen position of world origin.
    pub offset: [f32; 2],
    /// Viewport size in screen px.
    pub viewport: [f32; 2],
}

/// Inclusive-exclusive grid ranges intersecting the viewport (+ buffer).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellRange {
    /// Rows `[r0, r1)`.
    pub rows: (usize, usize),
    /// Columns `[c0, c1)`.
    pub cols: (usize, usize),
}

impl CellRange {
    /// Number of grid cells in the range (incl. blank ones).
    #[must_use]
    pub fn len(&self) -> usize {
        (self.rows.1 - self.rows.0) * (self.cols.1 - self.cols.0)
    }

    /// True when nothing is visible.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Camera {
    /// Camera showing the whole year in a `w` x `h` viewport.
    #[must_use]
    pub fn fit(w: f32, h: f32) -> Self {
        let mut c = Self {
            scale: 1.0,
            offset: [0.0, 0.0],
            viewport: [w.max(1.0), h.max(1.0)],
        };
        c.scale = c.min_scale();
        c.clamp();
        c
    }

    /// Whole year visible.
    #[must_use]
    pub fn min_scale(&self) -> f32 {
        (self.viewport[0] / WORLD_W).min(self.viewport[1] / WORLD_H)
    }

    /// One day cell fills the viewport in its limiting dimension.
    #[must_use]
    pub fn max_scale(&self) -> f32 {
        (self.viewport[0] / CELL_W).min(self.viewport[1] / CELL_H)
    }

    /// New viewport size; keeps the world point at the viewport centre.
    pub fn resize(&mut self, w: f32, h: f32) {
        let centre = self.to_world([self.viewport[0] / 2.0, self.viewport[1] / 2.0]);
        self.viewport = [w.max(1.0), h.max(1.0)];
        self.scale = self.scale.clamp(self.min_scale(), self.max_scale());
        self.offset = [
            w / 2.0 - centre[0] * self.scale,
            h / 2.0 - centre[1] * self.scale,
        ];
        self.clamp();
    }

    /// Zoom by `factor` keeping the world point under `focal` (screen) fixed.
    pub fn zoom_at(&mut self, focal: [f32; 2], factor: f32) {
        let world = self.to_world(focal);
        self.scale = (self.scale * factor).clamp(self.min_scale(), self.max_scale());
        self.offset = [
            focal[0] - world[0] * self.scale,
            focal[1] - world[1] * self.scale,
        ];
        self.clamp();
    }

    /// Zoom around the viewport centre (buttons, keyboard).
    pub fn zoom_centre(&mut self, factor: f32) {
        self.zoom_at([self.viewport[0] / 2.0, self.viewport[1] / 2.0], factor);
    }

    /// Pan by a screen-space delta.
    pub fn pan(&mut self, dx: f32, dy: f32) {
        self.offset[0] += dx;
        self.offset[1] += dy;
        self.clamp();
    }

    /// Centre world point `p` at the current scale.
    pub fn centre_on(&mut self, p: [f32; 2]) {
        self.offset = [
            self.viewport[0] / 2.0 - p[0] * self.scale,
            self.viewport[1] / 2.0 - p[1] * self.scale,
        ];
        self.clamp();
    }

    /// The year can never be lost: when the world is smaller than the
    /// viewport on an axis it is centred, otherwise no gap past its edges.
    fn clamp(&mut self) {
        for (axis, world) in [(0, WORLD_W), (1, WORLD_H)] {
            let size = world * self.scale;
            let vp = self.viewport[axis];
            self.offset[axis] = if size <= vp {
                (vp - size) / 2.0
            } else {
                self.offset[axis].clamp(vp - size, 0.0)
            };
        }
    }

    /// Screen -> world.
    #[must_use]
    pub fn to_world(&self, p: [f32; 2]) -> [f32; 2] {
        [
            (p[0] - self.offset[0]) / self.scale,
            (p[1] - self.offset[1]) / self.scale,
        ]
    }

    /// World rect -> screen rect, both `[x, y, w, h]`.
    #[must_use]
    pub fn to_screen(&self, r: [f32; 4]) -> [f32; 4] {
        [
            r[0] * self.scale + self.offset[0],
            r[1] * self.scale + self.offset[1],
            r[2] * self.scale,
            r[3] * self.scale,
        ]
    }

    /// Grid cells intersecting the viewport, grown by `buffer` cells.
    #[must_use]
    pub fn visible(&self, buffer: usize) -> CellRange {
        let tl = self.to_world([0.0, 0.0]);
        let br = self.to_world(self.viewport);
        let span = |lo: f32, hi: f32, origin: f32, size: f32, n: usize| {
            let a = ((lo - origin) / size).floor().max(0.0) as usize;
            let b = ((hi - origin) / size).ceil().max(0.0) as usize;
            (a.saturating_sub(buffer).min(n), (b + buffer).min(n))
        };
        CellRange {
            rows: span(tl[1], br[1], TITLE_H, CELL_H, ROWS),
            cols: span(tl[0], br[0], LABEL_W, CELL_W, COLS),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_shows_everything_and_max_fills_viewport() {
        let mut c = Camera::fit(1280.0, 800.0);
        assert_eq!(c.visible(0).len(), ROWS * COLS);
        c.zoom_centre(1e6);
        assert!((c.scale - c.max_scale()).abs() < 1e-3);
        // The day cell fills the viewport height (limiting dimension).
        let s = c.to_screen(crate::cell_rect(5, 10));
        assert!((s[3] - 800.0).abs() < 1e-2 && s[2] <= 1280.0, "{s:?}");
        assert!(c.visible(0).rows.1 - c.visible(0).rows.0 <= 2);
        c.zoom_centre(1e-6);
        assert!((c.scale - c.min_scale()).abs() < 1e-6);
    }

    #[test]
    fn pan_is_clamped() {
        let mut c = Camera::fit(800.0, 600.0);
        c.zoom_centre(10.0);
        c.pan(1e7, 1e7);
        assert_eq!(c.offset, [0.0, 0.0]);
        c.pan(-1e9, -1e9);
        let br = c.to_world(c.viewport);
        assert!((br[0] - WORLD_W).abs() < 1e-2 && (br[1] - WORLD_H).abs() < 1e-2);
    }

    #[test]
    fn zoom_keeps_focal_point() {
        let mut c = Camera::fit(800.0, 600.0);
        c.zoom_centre(4.0);
        let before = c.to_world([300.0, 200.0]);
        c.zoom_at([300.0, 200.0], 1.5);
        let after = c.to_world([300.0, 200.0]);
        assert!((before[0] - after[0]).abs() < 1e-3 && (before[1] - after[1]).abs() < 1e-3);
    }
}
