//! Finding the numbers: guess the score of a position, look how wrong it was,
//! and move the numbers a little.

use crate::board::{Board, Side};
use crate::contest::Dice;
use crate::score::{Equation, NUMBERS, Pattern, place, view};

/// A position with its score, ready to be learned from.
pub struct Example {
    /// Which number of the table each piece uses, and with which sign.
    pieces: Vec<(usize, f32)>,
    /// Which numbers of a pattern the pieces use, seen by White and by Black.
    views: [Vec<usize>; 2],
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
        let mut views = [Vec::new(), Vec::new()];
        for (square, piece) in board.squares.iter().enumerate() {
            if let Some(piece) = *piece {
                let sign = if piece.side == Side::White { 1.0 } else { -1.0 };
                pieces.push((place(piece, square), sign));
                views[0].push(view(piece, square, Side::White));
                views[1].push(view(piece, square, Side::Black));
            }
        }
        Ok(Example {
            pieces,
            views,
            chance: chance(score / 100.0),
        })
    }

    /// The sum of a pattern, cut off below 0 and above 1.
    fn cut(&self, pattern: &Pattern, side: usize) -> f32 {
        let numbers = self.views[side].iter().map(|&at| pattern.numbers[at]);
        (pattern.start + numbers.sum::<f32>()).clamp(0.0, 1.0)
    }

    /// The score by our equation, in pawns.
    fn score(&self, equation: &Equation) -> f32 {
        let mut sum = 0.0;
        for &(at, sign) in &self.pieces {
            sum += sign * equation.table[at];
        }
        for pattern in &equation.patterns {
            let [white, black] = [0, 1].map(|side| self.cut(pattern, side));
            sum += pattern.worth * (white * white - black * black);
        }
        sum
    }
}

/// How far off are we on average? 0.10 means ten chances in a hundred.
pub fn error(examples: &[Example], equation: &Equation) -> f32 {
    let off = |e: &Example| (chance(e.score(equation)) - e.chance).abs();
    examples.iter().map(off).sum::<f32>() / examples.len() as f32
}

/// Go through all the examples once and nudge the numbers.
pub fn nudge(examples: &[Example], equation: &mut Equation, rate: f32) {
    for example in examples {
        let error = example.chance - chance(example.score(equation));
        for &(at, sign) in &example.pieces {
            equation.table[at] += rate * error * sign;
        }
        for pattern in &mut equation.patterns {
            nudge_pattern(example, pattern, rate * error);
        }
    }
}

fn nudge_pattern(example: &Example, pattern: &mut Pattern, step: f32) {
    let worth = pattern.worth;
    let cuts = [0, 1].map(|side| example.cut(pattern, side));
    for (side, sign) in [(0, 1.0), (1, -1.0)] {
        let cut = cuts[side];
        pattern.worth += step * sign * cut * cut;
        // Where the sum was cut off, a small change makes no difference.
        if cut > 0.0 && cut < 1.0 {
            let change = 0.4 * step * sign * worth * 2.0 * cut;
            pattern.start += change;
            for &at in &example.views[side] {
                pattern.numbers[at] += change;
            }
        }
    }
}

/// An equation that knows nothing: zeros in the table. The patterns begin with
/// small numbers by chance, or they would all become the same.
pub fn blank(patterns: usize) -> Equation {
    let mut dice = Dice(2026);
    let mut small = || dice.below(2001) as f32 / 20_000.0 - 0.05;
    Equation {
        table: vec![0.0; NUMBERS],
        patterns: (0..patterns)
            .map(|number| Pattern {
                start: 0.3,
                numbers: (0..2 * NUMBERS).map(|_| small()).collect(),
                worth: if number % 2 == 0 { 0.5 } else { -0.5 },
            })
            .collect(),
    }
}

/// Learn from the examples in `rounds` rounds, with smaller and smaller steps.
/// Each round is reported with the error on the examples kept aside.
pub fn learn(
    examples: &[Example],
    aside: &[Example],
    patterns: usize,
    rounds: u32,
    mut report: impl FnMut(u32, f32),
) -> Equation {
    let mut equation = blank(patterns);
    report(0, error(aside, &equation));
    for round in 1..=rounds {
        let left = (rounds + 1 - round) as f32 / rounds as f32;
        nudge(examples, &mut equation, 0.05 * left);
        report(round, error(aside, &equation));
    }
    equation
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
        let mut equation = blank(0);
        for _ in 0..500 {
            nudge(&examples, &mut equation, 0.5);
        }
        assert!((equation.table[12] - 1.0).abs() < 0.001);
    }

    #[test]
    fn every_nudge_goes_the_right_way() {
        // A tiny step must make the error of this one position smaller.
        let line =
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w 150";
        let example = [Example::read(line).unwrap()];
        for patterns in [0, 1, 4] {
            let mut equation = blank(patterns);
            for _ in 0..50 {
                let before = error(&example, &equation);
                nudge(&example, &mut equation, 0.01);
                let after = error(&example, &equation);
                assert!(after < before || after < 1e-4, "{before} {after}");
            }
        }
    }

    #[test]
    fn learning_and_the_engine_count_in_the_same_way() {
        let position =
            "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R b";
        let example = Example::read(&format!("{position} 0")).unwrap();
        let equation = Equation::learned();
        let engine = equation.score(&Board::read(position).unwrap());
        let ours = (example.score(&equation) * 100.0).round() as i32;
        assert!((engine - ours).abs() <= 1, "{engine} {ours}");
    }

    #[test]
    fn broken_lines_are_refused() {
        assert!(Example::read("4k3/8/8/8/8/8/4P3/4K3 w").is_err());
        assert!(Example::read("nonsense w 3").is_err());
        assert!(Example::read("").is_err());
    }
}
