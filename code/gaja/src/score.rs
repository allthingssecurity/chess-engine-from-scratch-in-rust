//! The equation: a table, where every piece brings one number, and patterns,
//! which look at all the pieces together. Above zero is good for White.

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

/// The same for a pattern, which sees the board from one side. It has 384
/// numbers for the pieces of that side, and 384 for the pieces of the other.
pub fn view(piece: Piece, square: usize, side: Side) -> usize {
    let own = Piece { side, ..piece };
    if piece.side == side {
        place(own, square)
    } else {
        NUMBERS + place(own, square)
    }
}

pub struct Pattern {
    /// The sum begins with this.
    pub start: f32,
    /// What each piece adds to the sum.
    pub numbers: Vec<f32>,
    /// What it is worth in pawns if the pattern fits completely.
    pub worth: f32,
}

impl Pattern {
    /// How well does the pattern fit for this side? From 0 to 1.
    pub fn fit(&self, board: &Board, side: Side) -> f32 {
        let mut sum = self.start;
        for (square, piece) in board.squares.iter().enumerate() {
            if let Some(piece) = *piece {
                sum += self.numbers[view(piece, square, side)];
            }
        }
        let cut = sum.clamp(0.0, 1.0);
        cut * cut
    }
}

pub struct Equation {
    /// In pawns.
    pub table: Vec<f32>,
    pub patterns: Vec<Pattern>,
}

impl Equation {
    /// The score of chapter 1, written as an equation.
    pub fn first() -> Equation {
        let mut numbers = Vec::new();
        for kind in KINDS {
            for square in 0..64 {
                let knight = kind == Kind::Knight;
                let extra = if knight { 10 * jumps(square) } else { 0 };
                numbers.push((worth(kind) + extra) as f32 / 100.0);
            }
        }
        Equation {
            table: numbers,
            patterns: Vec::new(),
        }
    }

    /// The equation that we have learned in chapter 8.
    pub fn learned() -> Equation {
        Equation::read(include_str!("../../data/one.txt")).unwrap()
    }

    /// The first part: every piece brings its number. In pawns.
    pub fn table_score(&self, board: &Board) -> f32 {
        let mut sum = 0.0;
        for (square, piece) in board.squares.iter().enumerate() {
            let Some(piece) = *piece else { continue };
            let number = self.table[place(piece, square)];
            match piece.side {
                Side::White => sum += number,
                Side::Black => sum -= number,
            }
        }
        sum
    }

    /// Both parts together, in hundredths of a pawn.
    pub fn score(&self, board: &Board) -> i32 {
        let mut sum = self.table_score(board);
        for pattern in &self.patterns {
            let white = pattern.fit(board, Side::White);
            let black = pattern.fit(board, Side::Black);
            sum += pattern.worth * (white - black);
        }
        (sum * 100.0).round() as i32
    }

    /// Everything as small boards, with row 8 at the top, as we look at them.
    pub fn write(&self) -> String {
        let mut text = String::new();
        boards(&mut text, &self.table, "in the table");
        for pattern in &self.patterns {
            text += "\nPattern\nstart and worth\n";
            text += &format!("{:.3} {:.3}\n", pattern.start, pattern.worth);
            let (own, other) = pattern.numbers.split_at(NUMBERS);
            boards(&mut text, own, "of this side");
            boards(&mut text, other, "of the other side");
        }
        text
    }

    pub fn read(text: &str) -> Result<Equation, String> {
        let words = text.split_whitespace();
        let found: Vec<f32> =
            words.filter_map(|word| word.parse().ok()).collect();
        let one = 2 + 2 * NUMBERS;
        if found.len() < NUMBERS || !(found.len() - NUMBERS).is_multiple_of(one)
        {
            return Err(format!("{} numbers don't fit", found.len()));
        }
        let turned =
            |part: &[f32]| (0..part.len()).map(|at| part[at ^ 56]).collect();
        let (table, rest) = found.split_at(NUMBERS);
        Ok(Equation {
            table: turned(table),
            patterns: rest
                .chunks(one)
                .map(|part| Pattern {
                    start: part[0],
                    worth: part[1],
                    numbers: turned(&part[2..]),
                })
                .collect(),
        })
    }
}

fn boards(text: &mut String, numbers: &[f32], whose: &str) {
    for kind in KINDS {
        *text += &format!("{kind:?} {whose}\n");
        for row in (0..8).rev() {
            for column in 0..8 {
                let at = kind as usize * 64 + row * 8 + column;
                *text += &format!("{:7.3}", numbers[at]);
            }
            text.push('\n');
        }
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
            let score =
                Equation::first().score(&Board::read(position).unwrap());
            assert_eq!(pawns(score), expected);
        }
    }

    #[test]
    fn both_sides_are_treated_alike() {
        let equation = Equation::learned();
        let a = Board::read("4k3/pp6/8/3n4/8/8/P7/4KR2 w").unwrap();
        let b = Board::read("4kr2/p7/8/8/3N4/8/PP6/4K3 w").unwrap();
        assert_eq!(equation.score(&a), -equation.score(&b));
    }

    #[test]
    fn a_written_equation_can_be_read_again() {
        let equation = Equation::learned();
        let again = Equation::read(&equation.write()).unwrap();
        assert_eq!(again.table, equation.table);
        assert_eq!(again.patterns.len(), equation.patterns.len());
        assert_eq!(again.patterns[0].numbers, equation.patterns[0].numbers);
        assert!(Equation::read("1 2 3").is_err());
    }

    #[test]
    fn two_bishops_are_worth_more_than_twice_one() {
        // The pattern of section 8.2: every own bishop adds a half.
        let mut numbers = vec![0.0; 2 * NUMBERS];
        numbers[2 * 64..3 * 64].fill(0.5);
        let pattern = Pattern {
            start: 0.0,
            numbers,
            worth: 0.4,
        };
        let fit = |text| pattern.fit(&Board::read(text).unwrap(), Side::White);
        assert_eq!(fit("4k3/8/8/8/8/8/8/4K3 w"), 0.0);
        assert_eq!(fit("4k3/8/8/8/8/8/8/2B1K3 w"), 0.25);
        assert_eq!(fit("4k3/8/8/8/8/8/8/2B1KB2 w"), 1.0);
        assert_eq!(fit("4k3/8/8/8/8/8/2B5/2B1KB2 w"), 1.0);
        assert_eq!(fit("2b1kb2/8/8/8/8/8/8/4K3 w"), 0.0);
    }
}
