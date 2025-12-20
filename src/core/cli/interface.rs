use crate::core::chess::{board::Board, piece::Piece, board::map_rank_to_str};

fn rank_frame() {
    print!("  ");

    for i in 0..8 {
        let rank = map_rank_to_str(i).expect("An error occurred");
        print!("{} ", rank);
    }

    print!("\n");
}

fn file_frame(i: i32) {
    print!("{} ", 8-i);
}

pub fn render(chess_board: &Board) {
    rank_frame();

    for i in 0..8 {

        file_frame(i);

        for j in 0..8 {
            let element = chess_board.get_by_int_coord(j, i);
            match element {
                Some(piece) => print!("{} ", piece.name()),
                _ => print!(". "),
            }
        }

        file_frame(i);

        print!("\n");
    }

    rank_frame();
}
