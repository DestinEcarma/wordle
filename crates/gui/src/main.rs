mod app;
mod miscs;

use crate::app::App;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions::default();

    eframe::run_native(
        "Wordle",
        native_options,
        Box::new(|_cc| Ok(Box::new(App::default()))),
    )
}
