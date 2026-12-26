//! The score of a position: every piece brings one number, and the number
//! depends on what it is and where it stands. Above zero is good for White.

use crate::board::{Board, Kind, Piece, Side};
use crate::moves::jumps;
use crate::search::MATE;

/// What a kind of piece is worth, in hundredths of a pawn.
pub fn worth(kind: Kind) -> i32 {
    match kind {
        Kind::Pawn => 100,
        Kind::Knight => 300,
        Kind::Bishop => 300,
        Kind::Rook => 500,
        Kind::Queen => 900,
        Kind::King => 0,
    }
}

const KINDS: [Kind; 6] = [
    Kind::Pawn,
    Kind::Knight,
    Kind::Bishop,
    Kind::Rook,
    Kind::Queen,
    Kind::King,
];

/// How many numbers there are: six kinds of pieces on 64 squares.
pub const NUMBERS: usize = 6 * 64;

/// Which number belongs to this piece on this square? Black looks at the board
/// from the other end, so for Black we turn the rows around.
pub fn place(piece: Piece, square: usize) -> usize {
    let square = match piece.side {
        Side::White => square,
        Side::Black => square ^ 56,
    };
    piece.kind as usize * 64 + square
}

pub struct Table {
    /// In hundredths of a pawn.
    pub numbers: Vec<i32>,
}

impl Table {
    /// The score of chapter 1, written as a table.
    pub fn first() -> Table {
        let mut numbers = Vec::new();
        for kind in KINDS {
            for square in 0..64 {
                let knight = kind == Kind::Knight;
                let extra = if knight { 10 * jumps(square) } else { 0 };
                numbers.push(worth(kind) + extra);
            }
        }
        Table { numbers }
    }

    /// The table that we have learned in chapter 7.
    pub fn learned() -> Table {
        Table::read(include_str!("../../data/table.txt")).unwrap()
    }

    /// White's numbers minus Black's numbers.
    pub fn score(&self, board: &Board) -> i32 {
        let mut sum = 0;
        for (square, piece) in board.squares.iter().enumerate() {
            let Some(piece) = *piece else { continue };
            let number = self.numbers[place(piece, square)];
            match piece.side {
                Side::White => sum += number,
                Side::Black => sum -= number,
            }
        }
        sum
    }

    /// Six small boards, with row 8 at the top, as we look at them.
    pub fn write(&self) -> String {
        let mut text = String::new();
        for kind in KINDS {
            text += &format!("{kind:?}\n");
            for row in (0..8).rev() {
                for column in 0..8 {
                    let at = kind as usize * 64 + row * 8 + column;
                    text += &format!("{:5}", self.numbers[at]);
                }
                text.push('\n');
            }
        }
        text
    }

    pub fn read(text: &str) -> Result<Table, String> {
        let words = text.split_whitespace();
        let found: Vec<i32> =
            words.filter_map(|word| word.parse().ok()).collect();
        if found.len() != NUMBERS {
            return Err(format!(
                "a table has 384 numbers, not {}",
                found.len()
            ));
        }
        let turned = |at: usize| found[at ^ 56];
        Ok(Table {
            numbers: (0..NUMBERS).map(turned).collect(),
        })
    }
}

/// A score in pawns, with its sign: 80 is "+0.80".
pub fn pawns(score: i32) -> String {
    match score {
        0 => "0.00".to_string(),
        MATE.. => "White mates".to_string(),
        _ if score <= -MATE => "Black mates".to_string(),
        _ => format!("{:+.2}", score as f64 / 100.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scores_of_chapter_1() {
        let scores = [
            ("6k1/1p3ppp/p7/8/3n4/8/PP3PPP/1N4K1 w", "-0.50"),
            ("6k1/1p3ppp/p7/8/3n4/2N5/PP3PPP/6K1 b", "0.00"),
            ("6k1/5ppp/p7/1N6/3n4/8/PP3PPP/6K1 b", "+0.80"),
            ("6k1/5ppp/8/1p6/3n4/8/PP3PPP/6K1 w", "-2.80"),
        ];
        for (position, expected) in scores {
            let score = Table::first().score(&Board::read(position).unwrap());
            assert_eq!(pawns(score), expected);
        }
    }

    #[test]
    fn both_sides_are_treated_alike() {
        let table = Table::learned();
        let a = Board::read("4k3/pp6/8/3n4/8/8/P7/4KR2 w").unwrap();
        let b = Board::read("4kr2/p7/8/8/3N4/8/PP6/4K3 w").unwrap();
        assert_eq!(table.score(&a), -table.score(&b));
    }

    #[test]
    fn a_written_table_can_be_read_again() {
        let table = Table::learned();
        assert_eq!(Table::read(&table.write()).unwrap().numbers, table.numbers);
        assert!(Table::read("1 2 3").is_err());
    }
}
