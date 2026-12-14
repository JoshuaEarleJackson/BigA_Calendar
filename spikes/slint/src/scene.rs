//! Builds the culled Slint models (screen coordinates) from the camera.

use slint::{Color, ModelRc, SharedString, VecModel};
use spike_core::{
    Camera, Event, LABEL_W, MONTH_ABBR, Pattern, TITLE_H, WORLD_W, Year, cell_rect, day_label,
    dom_font, share, weekday_font,
};

use crate::{Band, Blank, DayCell, Label};

/// Cells beyond the viewport that are still built.
const BUFFER: usize = 1;
const STEP: f32 = 8.0;

/// One frame's models.
pub struct Frame {
    pub cells: Vec<DayCell>,
    pub blanks: Vec<Blank>,
    pub labels: Vec<Label>,
    pub grid_cells: usize,
}

fn label(r: [f32; 4], text: String, font: f32) -> Label {
    Label {
        x: r[0],
        y: r[1],
        w: r[2],
        h: r[3],
        text: text.into(),
        font: font.round(),
    }
}

/// Build the visible scene.
pub fn build(year: &Year, events: &[Event], cov: &[Vec<u32>], cam: &Camera) -> Frame {
    let range = cam.visible(BUFFER);
    let mut f = Frame {
        cells: Vec::new(),
        blanks: Vec::new(),
        labels: vec![label(
            cam.to_screen([0.0, 0.0, WORLD_W, TITLE_H]),
            format!("THE BIG CALENDAR {}", year.year),
            40.0 * cam.scale,
        )],
        grid_cells: range.len(),
    };
    let rows = MONTH_ABBR.iter().enumerate();
    for (row, abbr) in rows.take(range.rows.1).skip(range.rows.0) {
        let r = cell_rect(row, 0);
        let lr = cam.to_screen([0.0, r[1], LABEL_W, r[3]]);
        f.labels
            .push(label(lr, (*abbr).to_owned(), 14.0 * cam.scale));
        for col in range.cols.0..range.cols.1 {
            let s = cam.to_screen(cell_rect(row, col));
            match year.at(row, col) {
                None => f.blanks.push(Blank {
                    x: s[0],
                    y: s[1],
                    w: s[2],
                    h: s[3],
                }),
                Some(d) => {
                    let c = &cov[d.ordinal as usize];
                    f.cells.push(DayCell {
                        x: s[0],
                        y: s[1],
                        w: s[2],
                        h: s[3],
                        dom: SharedString::from(d.dom.to_string()),
                        font: dom_font(s[2]),
                        weekday: d.weekday_name().into(),
                        weekday_font: weekday_font(s[2], s[3]).unwrap_or(0.0),
                        weekend: d.is_weekend(),
                        label: day_label(year, d.ordinal, events, c).into(),
                        bands: bands(events, c, s),
                    });
                }
            }
        }
    }
    f
}

fn bands(events: &[Event], cov: &[u32], s: [f32; 4]) -> ModelRc<Band> {
    let v: Vec<Band> = cov
        .iter()
        .enumerate()
        .map(|(i, &e)| {
            let ev = &events[e as usize];
            let (y0, y1) = share(i, cov.len());
            let h = (y1 - y0) * s[3];
            Band {
                y: y0 * s[3],
                h,
                color: Color::from_rgb_u8(ev.color[0], ev.color[1], ev.color[2]),
                title: ev.title.as_str().into(),
                font: if s[2] >= 30.0 {
                    (h * 0.4).min(22.0).round()
                } else {
                    0.0
                },
                pattern: if h >= 8.0 {
                    pattern(ev.pattern, s[2], h).into()
                } else {
                    SharedString::new()
                },
            }
        })
        .collect();
    ModelRc::new(VecModel::from(v))
}

/// SVG path commands in band-local pixels.
fn pattern(kind: Pattern, w: f32, h: f32) -> String {
    let mut out = String::new();
    match kind {
        Pattern::Solid => {}
        Pattern::Diagonal => {
            let mut x = -h;
            while x < w {
                out += &format!("M {x:.1} {h:.1} L {:.1} 0 ", x + h);
                x += STEP;
            }
        }
        Pattern::Lines => {
            let mut y = STEP / 2.0;
            while y < h {
                out += &format!("M 0 {y:.1} L {w:.1} {y:.1} ");
                y += STEP;
            }
        }
        Pattern::Dots => dots(&mut out, w, h),
    }
    out
}

fn dots(out: &mut String, w: f32, h: f32) {
    let mut y = STEP / 2.0;
    while y < h {
        let mut x = STEP / 2.0;
        while x < w {
            *out += &format!("M {x:.1} {y:.1} l 1 0 ");
            x += STEP;
        }
        y += STEP;
    }
}

/// Fill the models in place (keeps item instances alive where rows exist).
pub fn apply<T: Clone + 'static>(model: &VecModel<T>, rows: Vec<T>) {
    use slint::Model;
    let old = model.row_count();
    let new = rows.len();
    for (i, r) in rows.into_iter().enumerate() {
        if i < old {
            model.set_row_data(i, r);
        } else {
            model.push(r);
        }
    }
    for _ in new..old {
        model.remove(new);
    }
}
