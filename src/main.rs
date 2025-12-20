mod core;
use crate::core::chess::board::Board;
use crate::core::chess::piece;
use crate::core::cli;
use crate::core::engine::runner;

fn main() {
    let chess_board = Board::new();
    loop {
        cli::interface::render(&chess_board);

        let next_move = cli::prompt::get();
        if next_move.trim() == "exit" {
            print!("- Exiting Rust Chess. Goodbye and see you soon :)");
            break;
        }

        runner::run(next_move, &chess_board);
    }
}
