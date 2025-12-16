use crate::core::chess::{board, piece::{ self, Archetype, Color, Piece }};
use std::path::Path;
use std::fs::File;
use serde::{ Deserialize, de::value };
use std::fmt;

pub struct Board {
    pub squares: [Option<Piece>; 64],
    pub turn: Color,
}

#[derive(Debug, Deserialize)]
struct Positions {
    rank: String,
    file: String,
    archetype: String,
    color: String
}

fn get_piece(archetype_name: String) -> Option<Archetype> {
    match archetype_name.as_str() {
        "king" => return Some(Archetype::King),
        "bishop" => return Some(Archetype::Bishop),
        "queen" => return Some(Archetype::Queen),
        "pawn" => return Some(Archetype::Pawn),
        "tower" => return Some(Archetype::Tower),
        "horse" => return Some(Archetype::Horse),
        _ => return None
    };
}

fn get_color(color_name: String) -> Option<Color> {
    match color_name.as_str() {
        "white" => return Some(Color::White),
        "black" => return Some(Color::Black),
        _ => return None
    }
}

fn get_rank(rank_name: String) -> Option<i32> {
    match rank_name.as_str() {
        "a" => return Some(0),
        "b" => return Some(1),
        "c" => return Some(2),
        "d" => return Some(3),
        "e" => return Some(4),
        "f" => return Some(5),
        "g" => return Some(6),
        "h" => return Some(7),
        _ => None

    }
}

impl Board {
    pub fn new() -> Self {
        let mut squares:[Option<Piece>; 64] = [None; 64];

        let file_path = Path::new("./positions/default.json");
        let file  = File::open(file_path)
        .expect("File may not exist exist!");
        let positions: Vec<Positions> = serde_json::from_reader(file)
        .expect("Couldn't read from file!");

        for position in &positions {
            // Position
            let rank_name: String = position.rank.parse().expect("Couldn't read 'rank' value provided in the JSON file to create a piece.");
            let rank: i32 = get_rank(rank_name).expect("Couldn't read 'rank' value provided in the JSON file to create a piece.");

            let file = position.file.parse::<i32>().expect("Couldn't read 'file' value provided in the JSON file to create a piece.");

            // Archetype
            let archetype_name = position.archetype.parse().expect("Couldn't read 'archetype' value provided in the JSON file to create a piece.");
            let archetype = get_piece(archetype_name).expect("Couldn't read 'archetype' value provided in the JSON file to create a piece.");

            // Color
            let color_name = position.color.parse().expect("Couldn't read 'color' value provided in the JSON file to create a piece.");
            let color: Color = get_color(color_name).expect("Couldn't read 'color' value provided in the JSON file to create a piece.");
            
            let new_piece = piece::new_piece(archetype, color);
            
            let idx: usize = match usize::try_from(63-(8*(file-1)+rank)) {
                Ok(value) => value,
                Err(e) => panic!("Value out of range: {}", e)
            };

            squares[idx] = Some(new_piece);
        };

        Board {
            squares,
            turn: Color::White,
        }

    }
    
    pub fn get_by_rank_file(&self, rank: i32, file: i32) -> Option<Piece> {
        
        let idx: usize = match usize::try_from(8*file+rank) {
            Ok(value) => value,
            Err(e) => panic!("Value out of range: {}", e)
        };

        return self.squares[idx];
    }

}

