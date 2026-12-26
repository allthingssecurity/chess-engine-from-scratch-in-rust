//! Looking ahead: White takes the highest score, Black the lowest.

use crate::board::{Board, Side};
use crate::moves::{Move, in_check, moves, play};
use crate::score::score;

/// More than all the pieces together.
pub const MATE: i32 = 100_000;

/// Before the first move we are sure of nothing: the worst for each side.
pub const NOTHING_YET: (i32, i32) = (-2 * MATE, 2 * MATE);

/// The score when there are no moves. Mate with more moves left came sooner.
fn ending(board: &Board, depth: u32) -> i32 {
    if !in_check(board, board.turn) {
        return 0;
    }
    match board.turn {
        Side::White => -MATE - depth as i32,
        Side::Black => MATE + depth as i32,
    }
}

/// Look at every move and every answer, `depth` moves deep.
pub fn look(board: &Board, depth: u32, seen: &mut u64) -> i32 {
    *seen += 1;
    if depth == 0 {
        return score(board);
    }
    let list = moves(board);
    if list.is_empty() {
        return ending(board, depth);
    }
    let scores = list
        .iter()
        .map(|&next| look(&play(board, next), depth - 1, seen));
    match board.turn {
        Side::White => scores.max().unwrap(),
        Side::Black => scores.min().unwrap(),
    }
}

/// The same answer as `look`, without the moves that can't matter.
/// White is sure of `low` already, and Black is sure of `high`.
pub fn look_less(
    board: &Board,
    depth: u32,
    mut low: i32,
    mut high: i32,
    seen: &mut u64,
) -> i32 {
    *seen += 1;
    if depth == 0 {
        return score(board);
    }
    let list = moves(board);
    if list.is_empty() {
        return ending(board, depth);
    }
    for next in list {
        let found = look_less(&play(board, next), depth - 1, low, high, seen);
        match board.turn {
            Side::White => low = low.max(found),
            Side::Black => high = high.min(found),
        }
        if low >= high {
            break;
        }
    }
    match board.turn {
        Side::White => low,
        Side::Black => high,
    }
}

/// Every move with its score, the best one first.
pub fn rank(board: &Board, depth: u32) -> Vec<(Move, i32)> {
    let (low, high) = NOTHING_YET;
    let mut list: Vec<(Move, i32)> = moves(board)
        .into_iter()
        .map(|next| {
            let after = play(board, next);
            (next, look_less(&after, depth - 1, low, high, &mut 0))
        })
        .collect();
    list.sort_by_key(|&(_, score)| match board.turn {
        Side::White => -score,
        Side::Black => score,
    });
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRAP: &str = "6k1/5ppp/p7/1p6/3n4/2N5/PP3PPP/6K1 w";

    fn ranked(position: &str, depth: u32) -> Vec<(String, i32)> {
        let board = Board::read(position).unwrap();
        rank(&board, depth)
            .iter()
            .map(|(m, s)| (m.name(), *s))
            .collect()
    }

    #[test]
    fn one_move_falls_into_the_trap_and_two_moves_see_it() {
        assert_eq!(ranked(TRAP, 1)[0], ("c3b5".to_string(), 80));
        assert_eq!(ranked(TRAP, 2)[0].1, 0);
        assert!(ranked(TRAP, 2).contains(&("c3b5".to_string(), -280)));
    }

    #[test]
    fn the_rook_mates_on_the_last_row() {
        let list = ranked("6k1/1p3ppp/p7/8/8/8/PP3PPP/3R2K1 w", 2);
        assert!(list[0].0 == "d1d8" && list[0].1 >= MATE && list[1].1 < MATE);
    }

    #[test]
    fn a_quick_mate_is_better_than_a_slow_one() {
        // Both rooks can mate now, and later too.
        let list = ranked("7k/R7/1R6/8/8/8/8/6K1 w", 4);
        assert_eq!(list[0].0, "b6b8");
        assert!(list[0].1 > list[1].1 && list[1].1 >= MATE);
    }

    #[test]
    fn skipping_never_changes_the_answer() {
        let positions = [
            TRAP,
            crate::board::START,
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -",
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -",
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ -",
            "k7/8/1Q6/8/8/8/8/6K1 b",
        ];
        let (low, high) = NOTHING_YET;
        for position in positions {
            let board = Board::read(position).unwrap();
            for depth in 1..=3 {
                let (mut all, mut fewer) = (0, 0);
                assert_eq!(
                    look(&board, depth, &mut all),
                    look_less(&board, depth, low, high, &mut fewer),
                    "{position}, {depth} moves"
                );
                assert!(fewer <= all);
            }
        }
    }
}
