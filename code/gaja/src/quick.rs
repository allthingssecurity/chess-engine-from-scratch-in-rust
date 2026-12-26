//! The equation made quick: whole numbers, and sums that are kept from move
//! to move. Only the pieces that moved are worked out again.

use crate::board::{Board, Piece, Side};
use crate::score::{Equation, GROUPS, PLACES, group, place, turn};

/// The sums of the patterns are in steps of 1/255, so 255 is a full fit.
const FULL: f32 = 255.0;

/// No number is larger than this. The start and 32 pieces then stay below
/// 32,768 together, and fit into 16 bits.
const LARGEST: f32 = 990.0;

/// Scores are in thousandths of a pawn.
const THOUSAND: f32 = 1000.0;

pub struct Quick {
    patterns: usize,
    base: [i32; GROUPS],
    table: Vec<[i32; 2]>,
    start: Vec<i16>,
    numbers: Vec<i16>,
    worth: Vec<i16>,
}

/// What one side has added up for a position.
#[derive(Clone, PartialEq, Debug)]
struct Half {
    /// How this side turns the board.
    turn: usize,
    /// The sum of the table if it is this side's turn, and if it is not.
    table: [i32; 2],
    patterns: Vec<i16>,
}

/// The sums of both sides, White's first.
#[derive(Clone, PartialEq, Debug)]
pub struct Sums([Half; 2]);

impl Quick {
    pub fn new(equation: &Equation) -> Quick {
        let whole = |number: f32, unit: f32| (number * unit).round() as i32;
        let small = |number: &f32, unit: f32, largest: f32| {
            (number * unit).round().clamp(-largest, largest) as i16
        };
        let numbers = equation.numbers.iter();
        let start = equation.start.iter();
        let worth = equation.worth.iter();
        Quick {
            patterns: equation.patterns,
            base: std::array::from_fn(|i| whole(equation.base[i], THOUSAND)),
            table: (0..PLACES)
                .map(|at| equation.table[at].map(|x| whole(x, THOUSAND)))
                .collect(),
            start: start.map(|x| small(x, FULL, LARGEST)).collect(),
            numbers: numbers.map(|x| small(x, FULL, LARGEST)).collect(),
            worth: worth.map(|x| small(x, THOUSAND, 32767.0)).collect(),
        }
    }

    /// Add up everything, for a position that we have not seen before.
    pub fn sums(&self, board: &Board) -> Sums {
        Sums([Side::White, Side::Black].map(|side| self.half(board, side)))
    }

    fn half(&self, board: &Board, side: Side) -> Half {
        let mut half = Half {
            turn: turn(board, side),
            table: [0, 0],
            patterns: self.start.clone(),
        };
        for (square, piece) in board.squares.iter().enumerate() {
            if let Some(piece) = *piece {
                self.change::<1>(&mut half, piece, square, side);
            }
        }
        half
    }

    /// The sums after a move: take away what was there, add what is there now.
    pub fn after(&self, sums: &Sums, old: &Board, new: &Board) -> Sums {
        let mut sums = sums.clone();
        for (half, side) in sums.0.iter_mut().zip([Side::White, Side::Black]) {
            if turn(new, side) != half.turn {
                // The king went to the other half, and all places change.
                *half = self.half(new, side);
                continue;
            }
            for square in 0..64 {
                let (was, is) = (old.squares[square], new.squares[square]);
                if was == is {
                    continue;
                }
                if let Some(piece) = was {
                    self.change::<-1>(half, piece, square, side);
                }
                if let Some(piece) = is {
                    self.change::<1>(half, piece, square, side);
                }
            }
        }
        sums
    }

    /// Add a piece to the sums of a side, or take it away. SIGN is 1 or -1.
    fn change<const SIGN: i16>(
        &self,
        half: &mut Half,
        piece: Piece,
        square: usize,
        side: Side,
    ) {
        let at = place(piece, square, side, half.turn);
        for (sum, number) in half.table.iter_mut().zip(self.table[at]) {
            *sum += i32::from(SIGN) * number;
        }
        let row = &self.numbers[at * self.patterns..][..self.patterns];
        for (sum, number) in half.patterns.iter_mut().zip(row) {
            *sum += SIGN * number;
        }
    }

    /// The score in hundredths of a pawn. Above zero is good for White.
    pub fn score(&self, board: &Board, sums: &Sums) -> i32 {
        let group = group(board.squares.iter().flatten().count());
        let halves = match board.turn {
            Side::White => [&sums.0[0], &sums.0[1]],
            Side::Black => [&sums.0[1], &sums.0[0]],
        };
        let mut value = self.base[group];
        let mut fits = 0;
        for (i, half) in halves.into_iter().enumerate() {
            value += half.table[i];
            let row = &self.worth[(group * 2 + i) * self.patterns..];
            for (&sum, &worth) in half.patterns.iter().zip(row) {
                let cut = i32::from(sum.clamp(0, 255));
                fits += i64::from(cut * cut * i32::from(worth));
            }
        }
        value += (fits / (255 * 255)) as i32;
        let score = (value as f32 / 10.0).round() as i32;
        match board.turn {
            Side::White => score,
            Side::Black => -score,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contest::Dice;
    use crate::game::Game;
    use crate::moves::{moves, play};

    #[test]
    fn keeping_the_sums_is_the_same_as_adding_up_again() {
        let equation = Equation::best();
        let quick = Quick::new(&equation);
        let mut dice = Dice(7);
        for _ in 0..20 {
            let mut board = Game::start().now().clone();
            let mut sums = quick.sums(&board);
            for _ in 0..200 {
                let list = moves(&board);
                if list.is_empty() {
                    break;
                }
                let next = play(&board, list[dice.below(list.len())]);
                sums = quick.after(&sums, &board, &next);
                assert_eq!(sums, quick.sums(&next));
                let slow = equation.score(&next);
                assert!((quick.score(&next, &sums) - slow).abs() <= 10);
                board = next;
            }
        }
    }
}
