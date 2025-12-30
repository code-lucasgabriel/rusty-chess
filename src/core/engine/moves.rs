use crate::core::chess::{
    board::{self, Board},
    piece::Piece,
};

fn get_piece_from_position(p_start: &str, p_end: &str, chess_board: &Board) -> [Option<Piece>; 2] {
    let coord_piece_start = chess_board.get_by_str_coord(p_start);
    let coord_piece_end = chess_board.get_by_str_coord(p_end);

    [coord_piece_start, coord_piece_end]
}

fn validate_input(position: &str, chess_board: &Board) -> bool {
    if position.len() != 2 {
        return false;
    }

    let mut pos_iter = position.chars();
    let rank = pos_iter
        .next()
        .expect("Something went wrong whilst reading the position.");
    let file = pos_iter
        .next()
        .expect("Something went wrong whilst reading the position");

    println!("rank file {} {}", rank, file);

    if !chess_board.files_set.contains(&file) || !chess_board.ranks_set.contains(&rank) {
        println!("THIS IS A BAD MOVE BRO");
        return false;
    }

    true
}

pub fn eval(next_move: String, chess_board: &Board) -> bool {
    let raw_positions: Vec<&str> = next_move.trim_end().split(' ').collect();

    let p_start = raw_positions[0];
    let p_end = raw_positions[1];

    if !validate_input(p_start, chess_board) | !validate_input(p_end, chess_board) {
        println!("jsoidaj asiodj oaisjdoi");
        return false;
    }
    println!("No thats fine kkk");

    get_piece_from_position(p_start, p_end, chess_board);
    true
}
