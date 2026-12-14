//! THROWAWAY M2 spike: egui/eframe year canvas. Never import from crates/.

mod draw;
mod input;

use eframe::egui;
use spike_core::{Bench, Camera, Event, FrameStats, Year, coverage, epoch_ms};

/// The spike app state.
pub struct SpikeApp {
    year: Year,
    events: Vec<Event>,
    cov: Vec<Vec<u32>>,
    cam: Option<Camera>,
    stats: FrameStats,
    bench: Option<Bench>,
    first_frame: bool,
}

impl SpikeApp {
    fn new(synthetic: bool) -> Self {
        let year = Year::new(spike_core::YEAR);
        let events = spike_core::load_events(synthetic);
        let cov = coverage(&events, year.days.len());
        Self {
            year,
            events,
            cov,
            cam: None,
            stats: FrameStats::default(),
            bench: spike_core::bench_requested().then(Bench::new),
            first_frame: true,
        }
    }
}

/// The camera for this frame: created (fitted, plus any `SPIKE_VIEW` preset)
/// on the first frame, then kept in sync with the window size.
fn sync_camera(cam: &mut Option<Camera>, w: f32, h: f32) -> &mut Camera {
    let cam = cam.get_or_insert_with(|| {
        let mut c = Camera::fit(w, h);
        if let Some(v) = spike_core::view_from_env() {
            spike_core::preset(v, &mut c);
        }
        c
    });
    if cam.viewport != [w, h] {
        cam.resize(w, h);
    }
    cam
}

impl SpikeApp {
    fn toggle_synthetic(&mut self) {
        let synthetic = self.events.len() <= spike_core::demo_events().len();
        self.events = spike_core::load_events(synthetic);
        self.cov = coverage(&self.events, self.year.days.len());
    }
}

impl eframe::App for SpikeApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        // Full CPU time of the previous frame (ui + tessellation + render
        // submission, excluding vsync wait), as reported by eframe.
        let prev_frame_ms = frame.info().cpu_usage.unwrap_or(0.0) * 1000.0;
        let rect = ui.max_rect();
        let resp = ui.allocate_rect(rect, egui::Sense::click_and_drag());
        let cam = sync_camera(&mut self.cam, rect.width(), rect.height());
        match &mut self.bench {
            Some(b) => {
                if !b.begin_frame(cam) {
                    ui.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            None => input::handle(ui, &resp, rect, cam),
        }
        let scene = draw::Scene {
            year: &self.year,
            events: &self.events,
            cov: &self.cov,
            cam,
            origin: rect.min,
        };
        let cells = scene.paint(&ui.painter_at(rect));
        scene.a11y_nodes(ui, rect);
        let toggle = input::controls(ui, rect, cam);
        self.stats.push(prev_frame_ms);
        draw::overlay(&ui.painter_at(rect), rect, cells, &self.stats);
        if let Some(b) = &mut self.bench {
            b.end_frame(prev_frame_ms, cells);
            ui.request_repaint();
        }
        if toggle {
            self.toggle_synthetic();
        }
        if self.first_frame {
            self.first_frame = false;
            println!("STARTUP first_frame_epoch_ms={}", epoch_ms());
        }
    }
}

/// `SPIKE_RENDERER=glow` selects OpenGL instead of the default wgpu (not on
/// iOS: no OpenGL there, wgpu/Metal only).
fn renderer() -> eframe::Renderer {
    #[cfg(not(target_os = "ios"))]
    if std::env::var("SPIKE_RENDERER").is_ok_and(|v| v == "glow") {
        return eframe::Renderer::Glow;
    }
    eframe::Renderer::Wgpu
}

/// Desktop (and iOS) entry point.
///
/// # Errors
/// When eframe cannot create a window/renderer.
pub fn run_desktop() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("BigA spike - egui")
            .with_inner_size([1280.0, 800.0])
            .with_fullscreen(spike_core::fullscreen_requested()),
        renderer: renderer(),
        ..Default::default()
    };
    eframe::run_native(
        "biga-spike-egui",
        options,
        Box::new(|_cc| Ok(Box::new(SpikeApp::new(false)))),
    )
}

/// Android entry point (GameActivity).
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: egui_winit::winit::platform::android::activity::AndroidApp) {
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "biga-spike-egui",
        options,
        Box::new(|_cc| Ok(Box::new(SpikeApp::new(false)))),
    );
}
