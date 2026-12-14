//! Pointer/touch/keyboard input and the on-screen (non-gesture) controls.

use eframe::egui::{self, Key, Rect, Vec2};
use spike_core::{Camera, SAFE_INSET};

const KEY_PAN: f32 = 60.0;
const STEP_ZOOM: f32 = 1.25;

/// Drag / touch-drag pans; wheel, ctrl+wheel, trackpad and touch pinch zoom
/// around the pointer; keyboard +/- zoom, arrows pan.
pub fn handle(ui: &egui::Ui, resp: &egui::Response, rect: Rect, cam: &mut Camera) {
    let (zoom, wheel, pan, focal) = ui.input(|i| {
        let focal = i.pointer.hover_pos().unwrap_or(rect.center()) - rect.min;
        let wheel = if i.modifiers.ctrl || i.multi_touch().is_some() {
            0.0
        } else {
            i.smooth_scroll_delta().y
        };
        let touch_pan = i.multi_touch().map_or(Vec2::ZERO, |t| t.translation_delta);
        (i.zoom_delta(), wheel, touch_pan + key_pan(i), focal)
    });
    if resp.dragged() {
        let d = resp.drag_delta();
        cam.pan(d.x, d.y);
    }
    cam.pan(pan.x, pan.y);
    let factor = zoom * (wheel * 0.002).exp();
    if (factor - 1.0).abs() > f32::EPSILON {
        cam.zoom_at([focal.x, focal.y], factor);
    }
    ui.input(|i| key_zoom(i, cam));
}

/// Keyboard +/- zoom around the viewport centre.
fn key_zoom(i: &egui::InputState, cam: &mut Camera) {
    if i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals) {
        cam.zoom_centre(STEP_ZOOM);
    }
    if i.key_pressed(Key::Minus) {
        cam.zoom_centre(1.0 / STEP_ZOOM);
    }
}

fn key_pan(i: &egui::InputState) -> Vec2 {
    let mut v = Vec2::ZERO;
    for (key, dir) in [
        (Key::ArrowLeft, Vec2::X),
        (Key::ArrowRight, -Vec2::X),
        (Key::ArrowUp, Vec2::Y),
        (Key::ArrowDown, -Vec2::Y),
    ] {
        if i.key_pressed(key) {
            v += dir * KEY_PAN;
        }
    }
    v
}

/// On-screen buttons (bottom right, above the navigation bar inset). Returns
/// true when "2k events" was toggled.
pub fn controls(ui: &egui::Ui, rect: Rect, cam: &mut Camera) -> bool {
    let mut toggle = false;
    egui::Area::new(egui::Id::unique("controls"))
        .fixed_pos(rect.right_bottom() - Vec2::new(330.0, 110.0 + SAFE_INSET[1]))
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    button(ui, "+", || cam.zoom_centre(STEP_ZOOM));
                    button(ui, "-", || cam.zoom_centre(1.0 / STEP_ZOOM));
                    button(ui, "Fit", || cam.refit());
                    button(ui, "2k events", || toggle = true);
                });
                ui.horizontal(|ui| {
                    button(ui, "Left", || cam.pan(KEY_PAN * 3.0, 0.0));
                    button(ui, "Up", || cam.pan(0.0, KEY_PAN * 3.0));
                    button(ui, "Down", || cam.pan(0.0, -KEY_PAN * 3.0));
                    button(ui, "Right", || cam.pan(-KEY_PAN * 3.0, 0.0));
                });
            });
        });
    toggle
}

fn button(ui: &mut egui::Ui, text: &str, mut on_click: impl FnMut()) {
    if ui
        .add(egui::Button::new(text).min_size(Vec2::splat(44.0)))
        .clicked()
    {
        on_click();
    }
}
