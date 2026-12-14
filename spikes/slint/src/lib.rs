//! THROWAWAY M2 spike: Slint year canvas. Never import from crates/.

mod scene;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use slint::{ComponentHandle, ModelRc, RenderingState, VecModel};
use spike_core::{Bench, COLS, Camera, Event, FrameStats, Phase, ROWS, Year, coverage, epoch_ms};

slint::include_modules!();

struct State {
    year: Year,
    events: Vec<Event>,
    cov: Vec<Vec<u32>>,
    cam: Camera,
    cells: Rc<VecModel<DayCell>>,
    blanks: Rc<VecModel<Blank>>,
    labels: Rc<VecModel<Label>>,
    stats: FrameStats,
    bench: Option<Bench>,
    update_ms: f32,
    render_start: Option<Instant>,
    grid_cells: usize,
    first_frame: bool,
    /// `SPIKE_VIEW` preset, applied once the real viewport size is known.
    pending_view: Option<Phase>,
}

type Shared = Rc<RefCell<State>>;

impl State {
    fn new() -> Self {
        let year = Year::new(spike_core::YEAR);
        let events = spike_core::load_events(false);
        let cov = coverage(&events, year.days.len());
        Self {
            year,
            events,
            cov,
            // Nominal size; `sync_viewport` refits once the window is known.
            cam: Camera::fit(1280.0, 800.0),
            cells: Rc::new(VecModel::default()),
            blanks: Rc::new(VecModel::default()),
            labels: Rc::new(VecModel::default()),
            stats: FrameStats::default(),
            bench: spike_core::bench_requested().then(Bench::new),
            update_ms: 0.0,
            render_start: None,
            grid_cells: 0,
            first_frame: true,
            pending_view: spike_core::view_from_env(),
        }
    }

    /// Track the window size. On Wayland the size is only final after the
    /// first configure, so the view preset waits for a real size.
    fn sync_viewport(&mut self, w: f32, h: f32) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        if self.cam.viewport != [w, h] {
            self.cam.resize(w, h);
        }
        if let Some(v) = self.pending_view.take() {
            spike_core::preset(v, &mut self.cam);
        }
    }

    /// Rebuild the culled models for the current camera.
    fn refresh(&mut self, ui: &AppWindow) {
        let t0 = Instant::now();
        let size = ui.window().size().to_logical(ui.window().scale_factor());
        self.sync_viewport(size.width, size.height);
        let f = scene::build(&self.year, &self.events, &self.cov, &self.cam);
        self.grid_cells = f.grid_cells;
        scene::apply(&self.cells, f.cells);
        scene::apply(&self.blanks, f.blanks);
        scene::apply(&self.labels, f.labels);
        ui.set_overlay(
            format!(
                "cells {}/{}  frame cpu {:.2} ms avg / {:.2} max",
                self.grid_cells,
                ROWS * COLS,
                self.stats.avg(),
                self.stats.max()
            )
            .into(),
        );
        self.update_ms = t0.elapsed().as_secs_f32() * 1000.0;
    }

    fn toggle_events(&mut self) {
        let synthetic = self.events.len() <= spike_core::demo_events().len();
        self.events = spike_core::load_events(synthetic);
        self.cov = coverage(&self.events, self.year.days.len());
    }
}

fn with(state: &Shared, ui: &slint::Weak<AppWindow>, f: impl FnOnce(&mut State)) {
    let Some(ui) = ui.upgrade() else { return };
    let mut s = state.borrow_mut();
    f(&mut s);
    s.refresh(&ui);
}

fn wire_callbacks(ui: &AppWindow, state: &Shared) {
    let (s, w) = (state.clone(), ui.as_weak());
    ui.on_zoom(move |k, x, y| with(&s, &w, |st| st.cam.zoom_at([x, y], k)));
    let (s, w) = (state.clone(), ui.as_weak());
    ui.on_pan(move |dx, dy| with(&s, &w, |st| st.cam.pan(dx, dy)));
    let (s, w) = (state.clone(), ui.as_weak());
    ui.on_fit(move || with(&s, &w, |st| st.cam.refit()));
    let (s, w) = (state.clone(), ui.as_weak());
    ui.on_toggle_events(move || with(&s, &w, State::toggle_events));
    let (s, w) = (state.clone(), ui.as_weak());
    ui.on_resized(move || with(&s, &w, |_| {}));
}

/// Rendering notifier: frame CPU time = model update + render, bench driver.
fn on_render(state: &Shared, ui: &slint::Weak<AppWindow>, rs: &RenderingState) {
    let mut s = state.borrow_mut();
    match rs {
        RenderingState::BeforeRendering => s.render_start = Some(Instant::now()),
        RenderingState::AfterRendering => {
            let render = s
                .render_start
                .map_or(0.0, |t| t.elapsed().as_secs_f32() * 1000.0);
            let ms = s.update_ms + render;
            s.stats.push(ms);
            if s.first_frame {
                s.first_frame = false;
                println!("STARTUP first_frame_epoch_ms={}", epoch_ms());
            }
            let cells = s.grid_cells;
            if let Some(b) = &mut s.bench {
                b.end_frame(ms, cells);
                let (st, w) = (state.clone(), ui.clone());
                slint::Timer::single_shot(Duration::ZERO, move || bench_step(&st, &w));
            }
        }
        _ => {}
    }
}

fn bench_step(state: &Shared, ui: &slint::Weak<AppWindow>) {
    let Some(win) = ui.upgrade() else { return };
    let mut s = state.borrow_mut();
    let State { bench, cam, .. } = &mut *s;
    let running = bench.as_mut().is_some_and(|b| b.begin_frame(cam));
    if !running {
        let _ = slint::quit_event_loop();
        return;
    }
    s.refresh(&win);
    win.window().request_redraw();
}

/// Create the window and run the event loop.
///
/// # Errors
/// When Slint cannot create a window.
pub fn run() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    let state: Shared = Rc::new(RefCell::new(State::new()));
    {
        let s = state.borrow();
        ui.set_cells(ModelRc::from(s.cells.clone()));
        ui.set_blanks(ModelRc::from(s.blanks.clone()));
        ui.set_labels(ModelRc::from(s.labels.clone()));
    }
    ui.set_safe_top(spike_core::SAFE_INSET[0]);
    ui.set_safe_bottom(spike_core::SAFE_INSET[1]);
    wire_callbacks(&ui, &state);
    let (s, w) = (state.clone(), ui.as_weak());
    ui.window()
        .set_rendering_notifier(move |rs, _| on_render(&s, &w, &rs))
        .map_err(|e| slint::PlatformError::Other(e.to_string()))?;
    if spike_core::fullscreen_requested() {
        ui.window().set_fullscreen(true);
    }
    ui.show()?;
    state.borrow_mut().refresh(&ui);
    ui.run()
}

/// Android entry point (NativeActivity).
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("slint android init");
    run().expect("slint run");
}
