use crate::core::engine::{events, moves};
use crate::core::chess::board::Board;

pub fn run(next_move: String, board: &Board) -> bool {
    if ! moves::eval(next_move, board) {
        return false;
    }

    return true;
}
