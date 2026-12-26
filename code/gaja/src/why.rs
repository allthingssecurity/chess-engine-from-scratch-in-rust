//! Asking the equation for its reasons.

use crate::board::{Board, Kind, Side};
use crate::score::{Equation, PLACES, fit, group, view};
use std::fmt::Write;

/// What each piece is worth here: the score with it, less the score without
/// it. The kings can't be taken away.
pub fn pieces(equation: &Equation, board: &Board) -> [Option<i32>; 64] {
    let score = equation.score(board);
    std::array::from_fn(|square| {
        let piece = board.squares[square]?;
        if piece.kind == Kind::King {
            return None;
        }
        let mut without = board.clone();
        without.squares[square] = None;
        Some(score - equation.score(&without))
    })
}

/// What each pattern brings to the score, in pawns. Above zero is good for
/// White.
pub fn patterns(equation: &Equation, board: &Board) -> Vec<f32> {
    let sides = [board.turn, board.turn.other()];
    let views = sides.map(|side| view(board, side));
    let sign = if board.turn == Side::White { 1.0 } else { -1.0 };
    let mut brings = vec![0.0; equation.patterns];
    for (side, places) in views.iter().enumerate() {
        let at = equation.worth_at(group(places.len()), side);
        let sums = equation.sums(places);
        for (pattern, sum) in sums.into_iter().enumerate() {
            brings[pattern] += sign * equation.worth[at + pattern] * fit(sum);
        }
    }
    brings
}

/// A picture of one pattern: twelve small boards, as an SVG file. Green adds
/// to the sum, and red takes away from it.
pub fn drawing(equation: &Equation, pattern: usize) -> String {
    const NAMES: [&str; 6] =
        ["pawn", "knight", "bishop", "rook", "queen", "king"];
    let mut svg = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 330\" \
         font-family=\"sans-serif\" font-size=\"15\">\n\
         <path d=\"M0 0h900v330H0z\" fill=\"white\"/>\n",
    );
    for place in 0..PLACES {
        let (kind, square) = (place / 64 % 6, place % 64);
        let half = place / (PLACES / 2);
        let left = 10 + 148 * kind;
        let top = 30 + 160 * half;
        if square == 0 {
            let whose = ["own", "other"][half];
            let (x, y, name) = (left + 64, top - 8, NAMES[kind]);
            _ = writeln!(
                svg,
                "<text x=\"{x}\" y=\"{y}\" text-anchor=\"middle\">\
                 {whose} {name}</text>"
            );
        }
        let row = square / 8;
        // There is never a pawn on the first or the last row.
        let empty = kind == 0 && (row == 0 || row == 7);
        let number = equation.numbers[place * equation.patterns + pattern];
        let colour = if empty { "#ddd".into() } else { colour(number) };
        let (x, y) = (left + 16 * (square % 8), top + 16 * (7 - row));
        _ = writeln!(
            svg,
            "<rect x=\"{x}\" y=\"{y}\" width=\"16\" height=\"16\" \
             fill=\"{colour}\"/>"
        );
    }
    svg + "</svg>\n"
}

/// White for zero, and darker the further away from it. Half is the darkest.
fn colour(number: f32) -> String {
    let strength = (number.abs() * 2.0).min(1.0);
    let full = if number > 0.0 {
        [31, 111, 95]
    } else {
        [168, 68, 44]
    };
    let [r, g, b] = full
        .map(|part| (255.0 - (255.0 - part as f32) * strength).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_add_up_to_the_score() {
        let equation = Equation::best();
        for turn in ["w", "b"] {
            let text = format!("4k3/pp6/8/3n4/8/8/P7/4KR2 {turn}");
            let board = Board::read(&text).unwrap();
            let brings: f32 = patterns(&equation, &board).iter().sum();
            let mut only_table = Equation::best();
            only_table.worth.fill(0.0);
            let table = only_table.score(&board) as f32 / 100.0;
            let score = equation.score(&board) as f32 / 100.0;
            assert!((table + brings - score).abs() < 0.02);
            let worth = pieces(&equation, &board);
            assert!(worth[5].unwrap() > 0 && worth[35].unwrap() < 0);
            assert!(worth[4].is_none() && worth[20].is_none());
        }
    }

    #[test]
    fn a_drawing_has_all_the_squares() {
        let svg = drawing(&Equation::best(), 0);
        assert_eq!(svg.matches("<rect").count(), PLACES);
        assert_eq!([colour(0.0), colour(9.0)], ["#ffffff", "#1f6f5f"]);
    }
}
