//! Painting the culled year grid with the egui `Painter`.

use eframe::egui::{
    self, Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use spike_core::{
    COLS, Camera, Event, FrameStats, LABEL_W, MONTH_ABBR, Pattern, ROWS, SAFE_INSET, TITLE_H,
    WORLD_W, Year, cell_rect, day_label, dom_font, share, weekday_font,
};

const BLUE: Color32 = Color32::from_rgb(0, 110, 190);
const WEEKEND: Color32 = Color32::from_rgb(214, 232, 247);
const GRID: Color32 = Color32::from_rgb(120, 170, 215);
/// Cells after a month's last day (not a day).
const NON_DAY: Color32 = Color32::from_rgb(200, 200, 200);
/// Cells beyond the viewport that are still drawn.
pub const BUFFER: usize = 1;

/// One frame's drawing inputs.
pub struct Scene<'a> {
    pub year: &'a Year,
    pub events: &'a [Event],
    pub cov: &'a [Vec<u32>],
    pub cam: &'a Camera,
    pub origin: Pos2,
}

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

impl Scene<'_> {
    fn screen(&self, r: [f32; 4]) -> Rect {
        let s = self.cam.to_screen(r);
        Rect::from_min_size(self.origin + Vec2::new(s[0], s[1]), Vec2::new(s[2], s[3]))
    }

    /// Paint title, month labels and the visible cells. Returns the number of
    /// grid cells drawn.
    pub fn paint(&self, p: &Painter) -> usize {
        p.rect_filled(p.clip_rect(), 0.0, Color32::WHITE);
        let s = self.cam.scale;
        let title = self.screen([0.0, 0.0, WORLD_W, TITLE_H]);
        p.text(
            title.center(),
            Align2::CENTER_CENTER,
            format!("THE BIG CALENDAR {}", self.year.year),
            FontId::proportional((40.0 * s).round()),
            BLUE,
        );
        let range = self.cam.visible(BUFFER);
        let rows = MONTH_ABBR.iter().enumerate();
        for (row, abbr) in rows.take(range.rows.1).skip(range.rows.0) {
            let r = cell_rect(row, 0);
            let label = self.screen([0.0, r[1], LABEL_W, r[3]]);
            p.text(
                label.center(),
                Align2::CENTER_CENTER,
                *abbr,
                FontId::proportional((14.0 * s).round()),
                BLUE,
            );
            for col in range.cols.0..range.cols.1 {
                self.cell(p, row, col);
            }
        }
        range.len()
    }

    fn cell(&self, p: &Painter, row: usize, col: usize) {
        let rect = self.screen(cell_rect(row, col));
        let Some(day) = self.year.at(row, col) else {
            p.rect_filled(rect, 0.0, NON_DAY);
            p.rect_stroke(rect, 0.0, Stroke::new(0.5, GRID), StrokeKind::Inside);
            return;
        };
        if day.is_weekend() {
            p.rect_filled(rect, 0.0, WEEKEND);
        }
        let evs = &self.cov[day.ordinal as usize];
        for (i, &e) in evs.iter().enumerate() {
            let (y0, y1) = share(i, evs.len());
            let band = Rect::from_x_y_ranges(
                rect.x_range(),
                rect.top() + y0 * rect.height()..=rect.top() + y1 * rect.height(),
            );
            band_paint(p, band, &self.events[e as usize]);
        }
        p.rect_stroke(rect, 0.0, Stroke::new(0.5, GRID), StrokeKind::Inside);
        let fs = dom_font(rect.width());
        if fs >= 4.0 {
            p.text(
                rect.left_top() + Vec2::splat(fs * 0.2),
                Align2::LEFT_TOP,
                day.dom.to_string(),
                FontId::proportional(fs),
                BLUE,
            );
        }
        if let Some(wf) = weekday_font(rect.width(), rect.height()) {
            p.text(
                rect.left_top() + Vec2::new(fs * 0.2, fs * 1.4),
                Align2::LEFT_TOP,
                day.weekday_name(),
                FontId::proportional(wf),
                BLUE,
            );
        }
    }

    /// One AccessKit node per visible day (lazy labels: only built when an
    /// assistive technology is connected).
    pub fn a11y_nodes(&self, ui: &egui::Ui, clip: Rect) {
        let range = self.cam.visible(0);
        for row in range.rows.0..range.rows.1 {
            for col in range.cols.0..range.cols.1 {
                let Some(day) = self.year.at(row, col) else {
                    continue;
                };
                let rect = self.screen(cell_rect(row, col)).intersect(clip);
                let id = egui::Id::unique(("day", day.ordinal));
                let resp = ui.interact(rect, id, Sense::focusable_noninteractive());
                let cov = &self.cov[day.ordinal as usize];
                resp.widget_info(|| {
                    let label = day_label(self.year, day.ordinal, self.events, cov);
                    egui::WidgetInfo::labeled(egui::Role::Label, true, label)
                });
            }
        }
    }
}

/// Equal-share band: color + pattern + title so color is not the only cue.
fn band_paint(p: &Painter, band: Rect, ev: &Event) {
    p.rect_filled(band, 0.0, rgb(ev.color));
    if band.height() >= 8.0 {
        pattern(p, band, ev.pattern);
    }
    let fs = (band.height() * 0.4).min(22.0).round();
    if fs >= 7.0 && band.width() >= 30.0 {
        p.text(
            band.left_center() + Vec2::new(4.0, 0.0),
            Align2::LEFT_CENTER,
            &ev.title,
            FontId::proportional(fs),
            Color32::WHITE,
        );
    }
}

const STEP: f32 = 8.0;

fn pattern(p: &Painter, band: Rect, kind: Pattern) {
    let st = Stroke::new(1.0, Color32::from_white_alpha(110));
    let p = p.with_clip_rect(band.intersect(p.clip_rect()));
    match kind {
        Pattern::Solid => {}
        Pattern::Diagonal => {
            let mut x = band.left() - band.height();
            while x < band.right() {
                let a = Pos2::new(x, band.bottom());
                p.line_segment([a, a + Vec2::new(band.height(), -band.height())], st);
                x += STEP;
            }
        }
        Pattern::Lines => {
            let mut y = band.top() + STEP / 2.0;
            while y < band.bottom() {
                p.hline(band.x_range(), y, st);
                y += STEP;
            }
        }
        Pattern::Dots => dots(&p, band, st.color),
    }
}

fn dots(p: &Painter, band: Rect, color: Color32) {
    let mut y = band.top() + STEP / 2.0;
    while y < band.bottom() {
        let mut x = band.left() + STEP / 2.0;
        while x < band.right() {
            p.circle_filled(Pos2::new(x, y), 1.5, color);
            x += STEP;
        }
        y += STEP;
    }
}

/// Debug overlay: rendered cells and frame build time.
pub fn overlay(p: &Painter, rect: Rect, cells: usize, stats: &FrameStats) {
    let text = format!(
        "cells {cells}/{}  build {:.2} ms avg / {:.2} max",
        ROWS * COLS,
        stats.avg(),
        stats.max()
    );
    let pos = rect.left_top() + Vec2::new(8.0, 8.0 + SAFE_INSET[0]);
    let galley = p.layout_no_wrap(text, FontId::monospace(13.0), Color32::WHITE);
    p.rect_filled(
        Rect::from_min_size(pos, galley.size()).expand(4.0),
        3.0,
        Color32::from_black_alpha(180),
    );
    p.galley(pos, galley, Color32::WHITE);
}
