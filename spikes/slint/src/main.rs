//! Desktop entry point. `SPIKE_EVENTS=synthetic` / `SPIKE_BENCH=1`, see
//! spike-core.

fn main() -> Result<(), slint::PlatformError> {
    spike_slint::run()
}
