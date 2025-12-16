mod core;
use crate::core::chess::piece;
use crate::core::chess::board::{Board};
use crate::core::cli;
use crate::core::engine;

fn main() {
    let board = Board::new();
    while true {
        cli::interface::render(&board);
        
        let next_move = cli::prompt::get();
        if next_move.trim() == "exit" {
            print!("- Exiting Rust Chess. Goodbye and see you soon :)");
            break;
        }

    }
}
