//! Export representative read-only illustration fixtures for visual review.
//! Use examples/walk for input through real gameplay and synchronized captions.
use santas_world_tour::{geography::WEATHER_CITIES, Page, Ride, Title, World};
use hearken::{visuals::save_bmp, Headless, Key};
use std::path::PathBuf;
fn main() -> std::io::Result<()> {
    let dest = PathBuf::from(std::env::args_os().nth(1).expect("output directory"));
    std::fs::create_dir_all(&dest)?;
    let mut h = Headless::<Ride>::new(World::default(), Title::default());
    h.press(Key::Return);
    for city in WEATHER_CITIES {
        h.app.ctx.game.book.run.at = city;
        for page in [Page::Postcard, Page::Letter] {
            h.app.ctx.game.book.run.change(page);
            let mut scene = h.app.visual_scene();
            scene.caption.clear();
            scene.captions.clear();
            save_bmp(
                &scene,
                (1000, 600),
                &dest.join(format!("{page:?}-{:02}.bmp", city as u8)),
            )
            .unwrap();
        }
    }
    Ok(())
}
