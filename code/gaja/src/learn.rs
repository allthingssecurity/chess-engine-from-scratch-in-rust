//! Finding the numbers: guess the score of a position, look how wrong it was,
//! and move the numbers a little.

use crate::board::{Board, Side};
use crate::score::{NUMBERS, Table, place};

/// A position with its score, ready to be learned from.
pub struct Example {
    /// Which number each piece brings, and whether it is added or subtracted.
    pieces: Vec<(usize, f32)>,
    /// White's chance, from 0 to 1.
    chance: f32,
}

/// White's chance with a score in pawns: 0.5 when the score is 0.
pub fn chance(score: f32) -> f32 {
    1.0 / (1.0 + (-score / 4.0).exp())
}

impl Example {
    /// Read a line like "8/5k2/8/8/8/8/4P3/4K3 w 95". The last number is the
    /// score in hundredths of a pawn.
    pub fn read(line: &str) -> Result<Example, String> {
        let (position, score) =
            line.rsplit_once(' ').ok_or("a line needs a score")?;
        let score: f32 = score
            .parse()
            .map_err(|_| format!("{score} is not a score"))?;
        let board = Board::read(position)?;
        let mut pieces = Vec::new();
        for (square, piece) in board.squares.iter().enumerate() {
            if let Some(piece) = *piece {
                let sign = if piece.side == Side::White { 1.0 } else { -1.0 };
                pieces.push((place(piece, square), sign));
            }
        }
        Ok(Example {
            pieces,
            chance: chance(score / 100.0),
        })
    }

    /// The score by our numbers, in pawns.
    fn score(&self, numbers: &[f32]) -> f32 {
        self.pieces
            .iter()
            .map(|&(at, sign)| sign * numbers[at])
            .sum()
    }
}

/// How far off are we on average? 0.10 means ten chances in a hundred.
pub fn error(examples: &[Example], numbers: &[f32]) -> f32 {
    let off = |e: &Example| (chance(e.score(numbers)) - e.chance).abs();
    examples.iter().map(off).sum::<f32>() / examples.len() as f32
}

/// Go through all the examples once and nudge the numbers.
pub fn nudge(examples: &[Example], numbers: &mut [f32], rate: f32) {
    for example in examples {
        let guess = chance(example.score(numbers));
        let error = example.chance - guess;
        for &(at, sign) in &example.pieces {
            numbers[at] += rate * error * sign;
        }
    }
}

/// Turn pawns into hundredths of a pawn, for the engine.
pub fn table(numbers: &[f32]) -> Table {
    Table {
        numbers: numbers.iter().map(|n| (n * 100.0).round() as i32).collect(),
    }
}

/// Learn from the examples in `rounds` rounds, with smaller and smaller steps.
/// Each round is reported with the error on the examples kept aside.
pub fn learn(
    examples: &[Example],
    aside: &[Example],
    rounds: u32,
    mut report: impl FnMut(u32, f32),
) -> Table {
    let mut numbers = vec![0.0; NUMBERS];
    report(0, error(aside, &numbers));
    for round in 1..=rounds {
        let left = (rounds + 1 - round) as f32 / rounds as f32;
        nudge(examples, &mut numbers, 0.05 * left);
        report(round, error(aside, &numbers));
    }
    table(&numbers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chances_are_what_they_should_be() {
        assert_eq!(chance(0.0), 0.5);
        assert!(chance(3.0) > 0.67 && chance(3.0) < 0.69);
        assert!((chance(2.0) + chance(-2.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn it_finds_what_a_pawn_is_worth() {
        // One pawn more is always scored as +1.00 here.
        let lines = [
            "4k3/8/8/8/8/8/4P3/4K3 w 100",
            "4k3/4p3/8/8/8/8/8/4K3 w -100",
        ];
        let examples: Vec<Example> =
            lines.iter().map(|l| Example::read(l).unwrap()).collect();
        let mut numbers = vec![0.0; NUMBERS];
        for _ in 0..500 {
            nudge(&examples, &mut numbers, 0.5);
        }
        assert_eq!(table(&numbers).numbers[12], 100);
    }

    #[test]
    fn broken_lines_are_refused() {
        assert!(Example::read("4k3/8/8/8/8/8/4P3/4K3 w").is_err());
        assert!(Example::read("nonsense w 3").is_err());
        assert!(Example::read("").is_err());
    }
}
