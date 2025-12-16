#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    White,
    Black,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Archetype {
    // Is the chess piece; Used during creation of the Piece object.
    // The behavior is automatically set on the engine based on the piece's Archetype.
    King,
    Bishop,
    Tower,
    Queen,
    Pawn,
    Horse
}

#[derive(Debug, Clone, Copy)]
pub struct Piece {
    piece_archetype: Archetype,
    color: Color,
}

impl Piece {
    pub fn name(&self) -> char {
        match self.piece_archetype {
            Archetype::King => if self.color == Color::White { 'K' } else {'k'},
            Archetype::Bishop => if self.color == Color::White { 'B' } else {'b'},
            Archetype::Queen => if self.color == Color::White { 'Q' } else {'q'},
            Archetype::Tower => if self.color == Color::White { 'T' } else {'t'},
            Archetype::Pawn => if self.color == Color::White { 'P' } else {'p'},
            Archetype::Horse => if self.color == Color::White { 'H' } else {'h'},
            _ => { '*' },
        }
    }
}

pub fn new_piece(piece_archetype: Archetype, color: Color) -> Piece {
    Piece {
        piece_archetype,
        color
    }
}
