//! Finding the numbers: guess the score of a position, look how wrong it was,
//! and move the numbers a little.

use crate::board::{Board, Side};
use crate::contest::Dice;
use crate::score::{Equation, GROUPS, PLACES, group, view};

/// A position with its score, ready to be learned from.
pub struct Example {
    /// The board as seen by the side whose turn it is, and by the other side.
    views: [Vec<usize>; 2],
    /// The chance of the side whose turn it is, from 0 to 1.
    chance: f32,
}

/// The chance with a score in pawns: 0.5 when the score is 0.
pub fn chance(score: f32) -> f32 {
    1.0 / (1.0 + (-score / 4.0).exp())
}

impl Example {
    /// Read a line like "8/5k2/8/8/8/8/4P3/4K3 w 95". The last number is the
    /// score in hundredths of a pawn, from White's side.
    pub fn read(line: &str) -> Result<Example, String> {
        let (position, score) =
            line.rsplit_once(' ').ok_or("a line needs a score")?;
        let score: f32 = score
            .parse()
            .map_err(|_| format!("{score} is not a score"))?;
        let board = Board::read(position)?;
        let sign = if board.turn == Side::White { 1.0 } else { -1.0 };
        let sides = [board.turn, board.turn.other()];
        Ok(Example {
            views: sides.map(|side| view(&board, side)),
            chance: chance(sign * score / 100.0),
        })
    }
}

/// How far off are we on average? 0.10 means ten chances in a hundred.
pub fn error(examples: &[Example], equation: &Equation) -> f32 {
    let off = |e: &Example| (chance(equation.value(&e.views)) - e.chance).abs();
    examples.iter().map(off).sum::<f32>() / examples.len() as f32
}

/// Go through all the examples once and nudge the numbers.
pub fn nudge(examples: &[Example], equation: &mut Equation, rate: f32) {
    for example in examples {
        let guess = chance(equation.value(&example.views));
        nudge_one(example, equation, rate * (example.chance - guess));
    }
}

fn nudge_one(example: &Example, equation: &mut Equation, step: f32) {
    let patterns = equation.patterns;
    let group = group(example.views[0].len());
    equation.base[group] += step;
    for (side, places) in example.views.iter().enumerate() {
        let worth = equation.worth_at(group, side);
        let mut changes = equation.sums(places);
        for (pattern, change) in changes.iter_mut().enumerate() {
            let cut = change.clamp(0.0, 1.0);
            // Where the sum was cut off, a small change makes no difference.
            let inside = cut > 0.0 && cut < 1.0;
            let effect = equation.worth[worth + pattern] * 2.0 * cut;
            *change = if inside { 0.4 * step * effect } else { 0.0 };
            equation.worth[worth + pattern] += step * cut * cut;
            equation.start[pattern] += *change;
        }
        for &at in places {
            equation.table[at][side] += step;
            let row = &mut equation.numbers[at * patterns..][..patterns];
            for (number, change) in row.iter_mut().zip(&changes) {
                *number += change;
            }
        }
    }
}

/// An equation that knows nothing: zeros in the table. The patterns begin with
/// small numbers by chance, or they would all become the same.
pub fn blank(patterns: usize) -> Equation {
    let mut dice = Dice(2026);
    let mut small = || dice.below(2001) as f32 / 20_000.0 - 0.05;
    let numbers = (0..PLACES * patterns).map(|_| small()).collect();
    let worth = (0..2 * GROUPS * patterns).map(|at| {
        let (row, pattern) = (at / patterns, at % patterns);
        if (row + pattern).is_multiple_of(2) {
            0.5
        } else {
            -0.5
        }
    });
    Equation {
        patterns,
        base: vec![0.0; GROUPS],
        table: vec![[0.0; 2]; PLACES],
        start: vec![0.3; patterns],
        numbers,
        worth: worth.collect(),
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
        let value = |e: &Example| equation.value(&e.views);
        assert!((value(&examples[0]) - 1.0).abs() < 0.001);
        assert!((value(&examples[1]) + 1.0).abs() < 0.001);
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
    fn broken_lines_are_refused() {
        assert!(Example::read("4k3/8/8/8/8/8/4P3/4K3 w").is_err());
        assert!(Example::read("nonsense w 3").is_err());
        assert!(Example::read("").is_err());
    }
}
