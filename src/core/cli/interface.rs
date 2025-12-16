use crate::core::chess::{board::Board, piece::Piece};

fn get_rank(rank_number: i32) -> Option<String> {
    match rank_number {
        0 => return Some(String::from("a")),
        1 => return Some(String::from("b")),
        2 => return Some(String::from("c")),
        3 => return Some(String::from("d")),
        4 => return Some(String::from("e")),
        5 => return Some(String::from("f")),
        6 => return Some(String::from("g")),
        7 => return Some(String::from("h")),
        _ => None
    }
}

fn rank_frame() {
    print!("  ");

    for i in 0..8 {
        let rank = get_rank(i).expect("An error occurred");
        print!("{} ", rank);
    }

    print!("\n");
}

fn file_frame(i: i32) {
    print!("{} ", 8-i);
}

pub fn render(board: &Board) {
    rank_frame();

    for i in 0..8 {

        file_frame(i);

        for j in 0..8 {
            let element = board.get_by_rank_file(j, i);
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
