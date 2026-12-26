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

/// The places in a view: six kinds of own pieces on 64 squares, and then the
/// same for the pieces of the other side.
pub const PLACES: usize = 2 * 6 * 64;

/// How many groups there are, by the number of pieces on the board.
pub const GROUPS: usize = 8;

/// How a side turns the board. Black turns the rows around, and a side whose
/// king is on the right half turns the columns around too.
pub fn turn(board: &Board, side: Side) -> usize {
    let rows = if side == Side::White { 0 } else { 56 };
    match board.king(side) {
        Some(king) if king % 8 >= 4 => rows ^ 7,
        _ => rows,
    }
}

/// The place of a piece in the view of a side that turns the board like this.
pub fn place(piece: Piece, square: usize, side: Side, turn: usize) -> usize {
    let half = if piece.side == side { 0 } else { PLACES / 2 };
    half + piece.kind as usize * 64 + (square ^ turn)
}

/// The board as one side sees it: the places of all the pieces.
pub fn view(board: &Board, side: Side) -> Vec<usize> {
    let turn = turn(board, side);
    let pieces = board.squares.iter().enumerate();
    pieces
        .filter_map(|(square, piece)| {
            piece.map(|piece| place(piece, square, side, turn))
        })
        .collect()
}

/// The group of a position: 0 with up to 5 pieces, 7 with 30 and more.
pub fn group(pieces: usize) -> usize {
    (pieces.saturating_sub(2) / 4).min(GROUPS - 1)
}

/// Everything is in pawns, seen by the side whose turn it is. In each pair the
/// first number is for that side and the second for the other one.
pub struct Equation {
    /// How many patterns there are.
    pub patterns: usize,
    /// A number for each group.
    pub base: Vec<f32>,
    /// A pair for each place.
    pub table: Vec<[f32; 2]>,
    /// The sum of each pattern begins with this.
    pub start: Vec<f32>,
    /// What a piece adds to the sums: a row of patterns for each place.
    pub numbers: Vec<f32>,
    /// A row of patterns for the first side and one for the other, per group.
    pub worth: Vec<f32>,
}

impl Equation {
    /// The score of chapter 1, written as an equation.
    pub fn first() -> Equation {
        let mut own = Vec::new();
        for kind in KINDS {
            for square in 0..64 {
                let knight = kind == Kind::Knight;
                let extra = if knight { 10 * jumps(square) } else { 0 };
                own.push((worth(kind) + extra) as f32 / 100.0);
            }
        }
        // Each side adds its own pieces, and subtracts nothing.
        let table = (0..PLACES).map(|at| match own.get(at) {
            Some(&number) => [number, -number],
            None => [0.0, 0.0],
        });
        Equation {
            patterns: 0,
            base: vec![0.0; GROUPS],
            table: table.collect(),
            start: Vec::new(),
            numbers: Vec::new(),
            worth: Vec::new(),
        }
    }

    /// The equation that the engine plays with.
    pub fn best() -> Equation {
        let file = include_bytes!("../../data/thousand.cheq");
        Equation::read(file).unwrap()
    }

    /// The sums of all patterns for one view of the board.
    pub fn sums(&self, places: &[usize]) -> Vec<f32> {
        let mut sums = self.start.clone();
        for &at in places {
            let row = &self.numbers[at * self.patterns..][..self.patterns];
            for (sum, number) in sums.iter_mut().zip(row) {
                *sum += number;
            }
        }
        sums
    }

    /// Where the numbers of worth begin for a group and a side.
    pub fn worth_at(&self, group: usize, side: usize) -> usize {
        (group * 2 + side) * self.patterns
    }

    /// The score in pawns, seen by the side of the first view.
    pub fn value(&self, views: &[Vec<usize>; 2]) -> f32 {
        let group = group(views[0].len());
        let mut value = self.base[group];
        for (side, places) in views.iter().enumerate() {
            for &at in places {
                value += self.table[at][side];
            }
            let worth = &self.worth[self.worth_at(group, side)..];
            for (sum, worth) in self.sums(places).iter().zip(worth) {
                value += worth * fit(*sum);
            }
        }
        value
    }

    /// The score in hundredths of a pawn. Above zero is good for White.
    pub fn score(&self, board: &Board) -> i32 {
        let sides = [board.turn, board.turn.other()];
        let value = self.value(&sides.map(|side| view(board, side)));
        let value = (value * 100.0).round() as i32;
        match board.turn {
            Side::White => value,
            Side::Black => -value,
        }
    }

    /// All the numbers as bytes, four for each. This is the file format.
    pub fn write(&self) -> Vec<u8> {
        let mut bytes = b"CHEQ".to_vec();
        bytes.extend(1u32.to_le_bytes());
        bytes.extend((self.patterns as u32).to_le_bytes());
        // In the file the scores are in hundredths of a pawn.
        let mut put = |numbers: &[f32], unit: f32| {
            for number in numbers {
                bytes.extend((number * unit).to_le_bytes());
            }
        };
        put(self.table.as_flattened(), 100.0);
        put(&self.base, 100.0);
        put(&self.numbers, 1.0);
        put(&self.start, 1.0);
        put(&self.worth, 100.0);
        bytes
    }

    pub fn read(bytes: &[u8]) -> Result<Equation, String> {
        let head: [u32; 3] = std::array::from_fn(|i| {
            let four = bytes.get(4 * i..4 * i + 4).unwrap_or(&[0; 4]);
            u32::from_le_bytes(four.try_into().unwrap())
        });
        if head[0] != u32::from_le_bytes(*b"CHEQ")
            || !(1..=3).contains(&head[1])
        {
            return Err("this is not an equation that we can read".to_string());
        }
        let patterns = head[2] as usize;
        if patterns > 4096 {
            return Err("these are too many patterns".to_string());
        }
        // Version 3 has one more number at the front, which is 1 for us, and
        // it needs only two bytes for what a piece adds, in steps of 1/255.
        let short = head[1] == 3;
        let mut rest = &bytes[if short { 16 } else { 12 }..];
        let mut take = |count: usize, size: usize, unit: f32| {
            let part;
            (part, rest) = rest
                .split_at_checked(count * size)
                .ok_or("the file is too short")?;
            let number = |bytes: &[u8]| match *bytes {
                [a, b] => f32::from(i16::from_le_bytes([a, b])),
                [a, b, c, d] => f32::from_le_bytes([a, b, c, d]),
                _ => 0.0,
            };
            Ok::<Vec<f32>, String>(
                part.chunks(size)
                    .map(|bytes| number(bytes) / unit)
                    .collect(),
            )
        };
        let (size, unit) = if short { (2, 255.0) } else { (4, 1.0) };
        let table = take(2 * PLACES, 4, 100.0)?;
        let equation = Equation {
            patterns,
            table: table.as_chunks().0.to_vec(),
            base: take(GROUPS, 4, 100.0)?,
            numbers: take(PLACES * patterns, size, unit)?,
            start: take(patterns, size, unit)?,
            worth: take(2 * GROUPS * patterns, 4, 100.0)?,
        };
        if !rest.is_empty() {
            return Err("the file is too long".to_string());
        }
        Ok(equation)
    }
}

/// How well does a pattern fit, from 0 to 1? Cut off the sum and square it.
pub fn fit(sum: f32) -> f32 {
    let cut = sum.clamp(0.0, 1.0);
    cut * cut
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

    const GAME: &str =
        "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq -";

    fn board(text: &str) -> Board {
        Board::read(text).unwrap()
    }

    #[test]
    fn the_scores_of_chapter_1() {
        let scores = [
            ("6k1/1p3ppp/p7/8/3n4/8/PP3PPP/1N4K1 w", "-0.50"),
            ("6k1/1p3ppp/p7/8/3n4/2N5/PP3PPP/6K1 b", "0.00"),
            ("6k1/5ppp/p7/1N6/3n4/8/PP3PPP/6K1 b", "+0.80"),
            ("6k1/5ppp/8/1p6/3n4/8/PP3PPP/6K1 w", "-2.80"),
        ];
        for (position, expected) in scores {
            assert_eq!(
                pawns(Equation::first().score(&board(position))),
                expected
            );
        }
    }

    #[test]
    fn turning_the_board_changes_only_the_sign() {
        let equation = Equation::best();
        let a = board("4k3/pp6/8/3n4/8/8/P7/4KR2 w");
        let turned = board("4kr2/p7/8/8/3N4/8/PP6/4K3 b");
        assert_eq!(equation.score(&a), -equation.score(&turned));
        let left_and_right = board("3k4/6pp/8/4n3/8/8/7P/2RK4 w");
        assert_eq!(equation.score(&a), equation.score(&left_and_right));
    }

    #[test]
    fn a_written_equation_can_be_read_again() {
        let equation = Equation::best();
        let again = Equation::read(&equation.write()).unwrap();
        assert_eq!(again.patterns, 1024);
        assert_eq!(again.score(&board(GAME)), equation.score(&board(GAME)));
        for bytes in [&b""[..], b"CHEQ", b"something else, and long enough"] {
            assert!(Equation::read(bytes).is_err());
        }
        assert!(Equation::read(&equation.write()[1..]).is_err());
    }

    #[test]
    fn the_groups_go_by_the_number_of_pieces() {
        let groups = [2, 5, 6, 9, 10, 29, 30, 32].map(group);
        assert_eq!(groups, [0, 0, 1, 1, 2, 6, 7, 7]);
    }

    #[test]
    fn two_bishops_are_worth_more_than_twice_one() {
        assert_eq!(
            [0.0, 0.5, 1.0, 1.5, -0.5].map(fit),
            [0.0, 0.25, 1.0, 1.0, 0.0]
        );
    }
}
