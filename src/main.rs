#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    #[cfg(all(feature = "agent-server", debug_assertions))]
    if std::env::var_os("CHRISTMAS_RIDE_TEST_SILENT").is_some() {
        hearken::audio::set_output_suspended(true);
    }
    std::process::exit(santas_world_tour::run());
}
