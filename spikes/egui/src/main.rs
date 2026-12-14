//! Desktop entry point. `SPIKE_EVENTS=synthetic` / `SPIKE_BENCH=1`, see
//! spike-core.

fn main() -> eframe::Result {
    spike_egui::run_desktop()
}
