mod assets;
mod core;

use core::app::App;
use core::window::WindowConfig;

fn main() {
    if let Err(e) = App::new(WindowConfig::new("작은 게임", 800, 600, 3)).and_then(App::run) {
        eprintln!("{e}");
    }
}
