mod app;
mod game;

use crate::app::App;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions::default();

    eframe::run_native(
        "Wordle",
        native_options,
        Box::new(|_cc| Ok(Box::new(App::new()))),
    )
}
