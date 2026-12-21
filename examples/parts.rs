//! Export the named readings without calling any service.
fn main() {
    println!(
        "{}",
        serde_json::to_string_pretty(&christmas_ride::voices::script()).unwrap()
    );
}
