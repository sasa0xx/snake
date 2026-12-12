mod term;

use std::thread;
use std::time::Duration;
use term::*;

fn main() {
    let mut terminal = Term::new();
    terminal.initialize_game();

    thread::sleep(Duration::from_secs(2));
}
