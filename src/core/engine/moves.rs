use crate::core::chess::{
    board::{self, Board},
    piece::Piece,
};

fn get_piece_from_position(p_start: &str, p_end: &str, chess_board: &Board) -> [Option<Piece>; 2] {
    let coord_piece_start = chess_board.get_by_str_coord(p_start);
    let coord_piece_end = chess_board.get_by_str_coord(p_end);

    [coord_piece_start, coord_piece_end]
}

fn validate_input(next_move: &str, p_start: &str, p_end: &str) -> bool {
    if next_move.len() != 6 {
        return false;
    }

    true
}

pub fn eval(next_move: String, chess_board: &Board) -> bool {
    let raw_positions: Vec<&str> = next_move.split(' ').collect();

    let p_start = raw_positions[0];
    let p_end = raw_positions[1];

    if !validate_input(&next_move, p_start, p_end) {
        return false;
    }

    get_piece_from_position(p_start, p_end, chess_board);
    true
}
