//! The score of a position, as in chapter 1: above zero is good for White.

use crate::board::{Board, Kind, Side};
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

/// White's pieces minus Black's pieces.
pub fn score(board: &Board) -> i32 {
    let mut sum = 0;
    for (square, piece) in board.squares.iter().enumerate() {
        let Some(piece) = piece else { continue };
        let mut value = worth(piece.kind);
        if piece.kind == Kind::Knight {
            value += 10 * jumps(square);
        }
        match piece.side {
            Side::White => sum += value,
            Side::Black => sum -= value,
        }
    }
    sum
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
            assert_eq!(pawns(score(&Board::read(position).unwrap())), expected);
        }
    }
}
