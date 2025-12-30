use crate::core::chess::piece::{self, Archetype, Color, Piece};
use serde::Deserialize;
use std::collections::HashSet;
use std::fs::File;
use std::path::Path;

pub struct Board {
    pub squares: [Option<Piece>; 64],
    pub turn: Color,
    pub files_set: HashSet<char>,
    pub ranks_set: HashSet<char>,
}

#[derive(Debug, Deserialize)]
struct Positions {
    rank: String,
    file: String,
    archetype: String,
    color: String,
}

fn get_piece(archetype_name: String) -> Option<Archetype> {
    match archetype_name.as_str() {
        "king" => Some(Archetype::King),
        "bishop" => Some(Archetype::Bishop),
        "queen" => Some(Archetype::Queen),
        "pawn" => Some(Archetype::Pawn),
        "tower" => Some(Archetype::Tower),
        "horse" => Some(Archetype::Horse),
        _ => None,
    }
}

fn get_color(color_name: String) -> Option<Color> {
    match color_name.as_str() {
        "white" => Some(Color::White),
        "black" => Some(Color::Black),
        _ => None,
    }
}

pub fn map_rank_to_int(rank_name: String) -> Option<i32> {
    match rank_name.as_str() {
        "a" => Some(0),
        "b" => Some(1),
        "c" => Some(2),
        "d" => Some(3),
        "e" => Some(4),
        "f" => Some(5),
        "g" => Some(6),
        "h" => Some(7),
        _ => None,
    }
}

pub fn map_rank_to_str(rank_number: i32) -> Option<String> {
    match rank_number {
        0 => Some(String::from("a")),
        1 => Some(String::from("b")),
        2 => Some(String::from("c")),
        3 => Some(String::from("d")),
        4 => Some(String::from("e")),
        5 => Some(String::from("f")),
        6 => Some(String::from("g")),
        7 => Some(String::from("h")),
        _ => None,
    }
}

impl Board {
    pub fn new() -> Self {
        let mut squares: [Option<Piece>; 64] = [None; 64];

        let file_path = Path::new("./positions/default.json");
        let file = File::open(file_path).expect("File may not exist exist!");
        let positions: Vec<Positions> =
            serde_json::from_reader(file).expect("Couldn't read from file!");

        for position in &positions {
            // Position
            let rank_name: String = position
                .rank
                .parse()
                .expect("Couldn't read 'rank' value provided in the JSON file to create a piece.");
            let rank: i32 = map_rank_to_int(rank_name)
                .expect("Couldn't read 'rank' value provided in the JSON file to create a piece.");

            let file = position
                .file
                .parse::<i32>()
                .expect("Couldn't read 'file' value provided in the JSON file to create a piece.");

            // Archetype
            let archetype_name = position.archetype.parse().expect(
                "Couldn't read 'archetype' value provided in the JSON file to create a piece.",
            );
            let archetype = get_piece(archetype_name).expect(
                "Couldn't read 'archetype' value provided in the JSON file to create a piece.",
            );

            // Color
            let color_name = position
                .color
                .parse()
                .expect("Couldn't read 'color' value provided in the JSON file to create a piece.");
            let color: Color = get_color(color_name)
                .expect("Couldn't read 'color' value provided in the JSON file to create a piece.");

            let new_piece = piece::new_piece(archetype, color);

            let idx: usize = match usize::try_from(63 - (8 * (file - 1) + rank)) {
                Ok(value) => value,
                Err(e) => panic!("Value out of range: {}", e),
            };

            squares[idx] = Some(new_piece);
        }

        let files_set = HashSet::from(['1', '2', '3', '4', '5', '6', '7', '8']);
        let ranks_set = HashSet::from(['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h']);

        Board {
            squares,
            turn: Color::White,
            files_set,
            ranks_set,
        }
    }

    pub fn get_by_str_coord(&self, coordinates: &str) -> Option<Piece> {
        let mut raw_coordinates = coordinates.chars();
        let raw_rank = raw_coordinates.next().expect("An error occured.");
        let raw_file = raw_coordinates.next().expect("An error occured");

        let rank: i32 = map_rank_to_int(String::from(raw_rank))
            .expect("An error occurred while unwrapping rank");
        let file: i32 = 8 - raw_file.to_digit(10).expect("An error occurred.") as i32;

        let coor_piece = self.get_by_int_coord(rank, file);

        match coor_piece {
            Some(value) => println!(
                "--- Piece: {} | rank: {} | file {}",
                value.name(),
                rank,
                file
            ),
            None => println!("--- Piece: ."),
        }

        coor_piece
    }

    pub fn get_by_int_coord(&self, rank: i32, file: i32) -> Option<Piece> {
        let idx: usize = match usize::try_from(8 * file + rank) {
            Ok(value) => value,
            Err(e) => panic!("Value out of range: {}", e),
        };

        self.squares[idx]
    }
}
