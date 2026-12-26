//! The moves of the pieces. Still missing: check, castling, taking in passing, and a pawn that reaches the last row.

use crate::board::{Board, Kind, Side, name};

/// A move: from one square to another.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Move {
    pub from: usize,
    pub to: usize,
}

impl Move {
    pub fn name(self) -> String {
        format!("{}{}", name(self.from), name(self.to))
    }
}

/// How far a piece goes in one step: columns to the right, rows up.
type Step = (i32, i32);

const KNIGHT: [Step; 8] = [
    (1, 2),
    (2, 1),
    (2, -1),
    (1, -2),
    (-1, -2),
    (-2, -1),
    (-2, 1),
    (-1, 2),
];
const STRAIGHT: [Step; 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
const DIAGONAL: [Step; 4] = [(1, 1), (1, -1), (-1, -1), (-1, 1)];

/// The square one step away, or None if that is off the board.
fn step(from: usize, (right, up): Step) -> Option<usize> {
    let column = from as i32 % 8 + right;
    let row = from as i32 / 8 + up;
    if (0..8).contains(&column) && (0..8).contains(&row) {
        Some((row * 8 + column) as usize)
    } else {
        None
    }
}

/// Knight and king: one step in each direction.
fn one_step(board: &Board, from: usize, steps: &[Step], list: &mut Vec<Move>) {
    for &way in steps {
        if let Some(to) = step(from, way) {
            let own =
                board.squares[to].is_some_and(|piece| piece.side == board.turn);
            if !own {
                list.push(Move { from, to });
            }
        }
    }
}

/// Rook, bishop and queen: go on until something is in the way.
fn slide(board: &Board, from: usize, steps: &[Step], list: &mut Vec<Move>) {
    for &way in steps {
        let mut here = from;
        while let Some(to) = step(here, way) {
            match board.squares[to] {
                None => list.push(Move { from, to }),
                Some(piece) => {
                    if piece.side != board.turn {
                        list.push(Move { from, to });
                    }
                    break;
                }
            }
            here = to;
        }
    }
}

/// A pawn goes forward and takes to the side.
fn pawn(board: &Board, from: usize, list: &mut Vec<Move>) {
    let (up, first_row) = match board.turn {
        Side::White => (1, 1),
        Side::Black => (-1, 6),
    };
    if let Some(to) = step(from, (0, up))
        && board.squares[to].is_none()
    {
        list.push(Move { from, to });
        if from / 8 == first_row
            && let Some(to) = step(from, (0, 2 * up))
            && board.squares[to].is_none()
        {
            list.push(Move { from, to });
        }
    }
    for right in [-1, 1] {
        if let Some(to) = step(from, (right, up))
            && board.squares[to].is_some_and(|piece| piece.side != board.turn)
        {
            list.push(Move { from, to });
        }
    }
}

/// All the moves of the side whose turn it is.
pub fn moves(board: &Board) -> Vec<Move> {
    let mut list = Vec::new();
    for from in 0..64 {
        let Some(piece) = board.squares[from] else {
            continue;
        };
        if piece.side != board.turn {
            continue;
        }
        match piece.kind {
            Kind::Pawn => pawn(board, from, &mut list),
            Kind::Knight => one_step(board, from, &KNIGHT, &mut list),
            Kind::Bishop => slide(board, from, &DIAGONAL, &mut list),
            Kind::Rook => slide(board, from, &STRAIGHT, &mut list),
            Kind::Queen => {
                slide(board, from, &STRAIGHT, &mut list);
                slide(board, from, &DIAGONAL, &mut list);
            }
            Kind::King => {
                one_step(board, from, &STRAIGHT, &mut list);
                one_step(board, from, &DIAGONAL, &mut list);
            }
        }
    }
    list
}

/// The board after a move. The old board stays as it is.
pub fn play(board: &Board, played: Move) -> Board {
    let mut next = board.clone();
    next.squares[played.to] = next.squares[played.from];
    next.squares[played.from] = None;
    next.turn = board.turn.other();
    next
}

/// In how many ways can the next `depth` moves be played?
pub fn count(board: &Board, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    let mut ways = 0;
    for next in moves(board) {
        ways += count(&play(board, next), depth - 1);
    }
    ways
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::START;

    fn names(text: &str, from: &str) -> Vec<String> {
        let mut list: Vec<String> = moves(&Board::read(text).unwrap())
            .iter()
            .map(|m| m.name())
            .collect();
        list.retain(|m| m.starts_with(from));
        list.sort();
        list
    }

    #[test]
    fn the_position_of_chapter_1_has_fifteen_moves() {
        let position = "6k1/1p3ppp/p7/8/3n4/8/PP3PPP/1N4K1 w";
        assert_eq!(names(position, "").len(), 15);
        assert_eq!(names(position, "b1"), ["b1a3", "b1c3", "b1d2"]);
    }

    #[test]
    fn a_rook_stops_at_its_own_king_and_takes_the_knight() {
        let position = "6k1/1p3ppp/p7/8/3n4/8/PP3PPP/3R2K1 w";
        assert_eq!(
            names(position, "d1"),
            [
                "d1a1", "d1b1", "d1c1", "d1d2", "d1d3", "d1d4", "d1e1", "d1f1"
            ]
        );
    }

    #[test]
    fn pawns_go_forward_and_take_to_the_side() {
        let position = "6k1/8/8/3p2p1/3P1P2/8/1P6/6K1 w";
        assert_eq!(names(position, "b2"), ["b2b3", "b2b4"]);
        assert!(names(position, "d4").is_empty());
        assert_eq!(names(position, "f4"), ["f4f5", "f4g5"]);
    }

    #[test]
    fn playing_a_move_leaves_the_old_board_alone() {
        let before = Board::read(START).unwrap();
        let after = play(&before, Move { from: 12, to: 28 });
        assert!(before.squares[12].is_some() && before.squares[28].is_none());
        assert!(after.squares[12].is_none() && after.squares[28].is_some());
        assert!(after.turn == Side::Black);
    }

    #[test]
    fn the_first_three_counts_are_the_published_ones() {
        let board = Board::read(START).unwrap();
        assert_eq!(
            [count(&board, 1), count(&board, 2), count(&board, 3)],
            [20, 400, 8_902]
        );
    }

    #[test]
    fn the_fourth_count_is_too_high_until_we_know_check() {
        assert_eq!(count(&Board::read(START).unwrap(), 4), 197_742);
    }
}
