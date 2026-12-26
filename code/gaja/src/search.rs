//! Looking ahead: White takes the highest score, Black the lowest.

use crate::board::{Board, Side};
use crate::moves::{Move, in_check, moves, moves_with, play, taken};
use crate::quick::{Quick, Sums};
use crate::score::worth;

/// More than all the pieces together.
pub const MATE: i32 = 100_000;

/// Before the first move we are sure of nothing: the worst for each side.
const NOTHING_YET: (i32, i32) = (-2 * MATE, 2 * MATE);

/// What the engine found out about a position.
pub struct Thought {
    pub best: Move,
    pub score: i32,
    /// How many moves ahead it has looked.
    pub depth: u32,
    /// How many positions it has seen.
    pub seen: u64,
}

pub struct Search<'a> {
    quick: &'a Quick,
    seen: u64,
    budget: u64,
    /// The positions of the game, and then those on the way to this one.
    past: Vec<Board>,
}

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

/// How promising is a move, before we look at it? Best is to take a large
/// piece with a small one.
fn promise(board: &Board, next: Move) -> i32 {
    let gain = taken(board, next).map_or(0, |kind| 10 * worth(kind));
    let turned = next.becomes.map_or(0, |kind| 10 * worth(kind));
    if gain + turned == 0 {
        return 0;
    }
    let own = board.squares[next.from].map_or(0, |piece| worth(piece.kind));
    gain + turned - own
}

impl<'a> Search<'a> {
    pub fn new(past: &[Board], quick: &'a Quick, budget: u64) -> Self {
        Search {
            quick,
            seen: 0,
            budget,
            past: past.to_vec(),
        }
    }

    /// Look `depth` moves ahead, and then finish what is being taken.
    fn look(
        &mut self,
        board: &Board,
        sums: &Sums,
        mut depth: u32,
        mut low: i32,
        mut high: i32,
    ) -> i32 {
        if board.still >= 100 || self.been_here(board) {
            return 0;
        }
        if depth == 0 && in_check(board, board.turn) {
            depth = 1;
        }
        if depth == 0 {
            return self.settle(board, sums, low, high);
        }
        self.seen += 1;
        let mut list = moves(board);
        if list.is_empty() {
            return ending(board, depth);
        }
        list.sort_by_cached_key(|&next| -promise(board, next));
        self.past.push(board.clone());
        for next in list {
            let after = play(board, next);
            let new = self.quick.after(sums, board, &after);
            let found = self.look(&after, &new, depth - 1, low, high);
            match board.turn {
                Side::White => low = low.max(found),
                Side::Black => high = high.min(found),
            }
            if low >= high || self.seen >= self.budget {
                break;
            }
        }
        self.past.pop();
        match board.turn {
            Side::White => low,
            Side::Black => high,
        }
    }

    /// Only look at moves that take something, until there are none left.
    fn settle(
        &mut self,
        board: &Board,
        sums: &Sums,
        mut low: i32,
        mut high: i32,
    ) -> i32 {
        self.seen += 1;
        // Nobody has to take. The side to move may leave things as they are.
        let now = self.quick.score(board, sums);
        match board.turn {
            Side::White => low = low.max(now),
            Side::Black => high = high.min(now),
        }
        if low < high {
            let mut list = moves_with(board, |next| promise(board, next) != 0);
            list.sort_by_cached_key(|&next| -promise(board, next));
            for next in list {
                let after = play(board, next);
                let new = self.quick.after(sums, board, &after);
                let found = self.settle(&after, &new, low, high);
                match board.turn {
                    Side::White => low = low.max(found),
                    Side::Black => high = high.min(found),
                }
                if low >= high {
                    break;
                }
            }
        }
        match board.turn {
            Side::White => low,
            Side::Black => high,
        }
    }

    /// Was there the same position before, in the game or on the way here?
    fn been_here(&self, board: &Board) -> bool {
        let still = board.still as usize;
        self.past
            .iter()
            .rev()
            .take(still)
            .any(|old| old.same(board))
    }
}

/// Look one move ahead, then two, then three, until the budget is spent.
pub fn think(past: &[Board], quick: &Quick, budget: u64) -> Option<Thought> {
    let board = past.last()?;
    let mut list = moves(board);
    list.sort_by_cached_key(|&next| -promise(board, next));
    let mut search = Search::new(past, quick, u64::MAX);
    let mut thought = None;
    for depth in 1..=100 {
        let (mut low, mut high) = NOTHING_YET;
        let mut best = *list.first()?;
        for &next in &list {
            let after = play(board, next);
            let found =
                search.look(&after, &quick.sums(&after), depth - 1, low, high);
            if search.seen >= search.budget {
                return thought;
            }
            match board.turn {
                Side::White if found > low => (low, best) = (found, next),
                Side::Black if found < high => (high, best) = (found, next),
                _ => {}
            }
        }
        let score = if board.turn == Side::White { low } else { high };
        thought = Some(Thought {
            best,
            score,
            depth,
            seen: search.seen,
        });
        // The best move goes to the front for the next round.
        list.retain(|&next| next != best);
        list.insert(0, best);
        search.budget = budget;
        if score.abs() >= MATE || search.seen >= budget {
            break;
        }
    }
    thought
}

/// Every move with its score, the best one first.
pub fn rank(board: &Board, quick: &Quick, depth: u32) -> Vec<(Move, i32)> {
    let (low, high) = NOTHING_YET;
    let mut list: Vec<(Move, i32)> = moves(board)
        .into_iter()
        .map(|next| {
            let mut search =
                Search::new(std::slice::from_ref(board), quick, u64::MAX);
            let after = play(board, next);
            (
                next,
                search.look(&after, &quick.sums(&after), depth - 1, low, high),
            )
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
    use crate::score::Equation;

    fn first() -> Quick {
        Quick::new(&Equation::first())
    }

    const TRAP: &str = "6k1/5ppp/p7/1p6/3n4/2N5/PP3PPP/6K1 w";

    fn ranked(position: &str, depth: u32) -> Vec<(String, i32)> {
        let board = Board::read(position).unwrap();
        rank(&board, &first(), depth)
            .iter()
            .map(|(m, s)| (m.name(), *s))
            .collect()
    }

    fn best(position: &str, budget: u64) -> Thought {
        think(&[Board::read(position).unwrap()], &first(), budget).unwrap()
    }

    /// The slow and simple way: no skipping, no order.
    fn plain(board: &Board, depth: u32) -> i32 {
        let deeper = depth == 0 && in_check(board, board.turn);
        let depth = if deeper { 1 } else { depth };
        let mut list = moves(board);
        if depth > 0 && list.is_empty() {
            return ending(board, depth);
        }
        let mut scores = Vec::new();
        if depth == 0 {
            scores.push(Equation::first().score(board));
            list.retain(|&next| promise(board, next) != 0);
        }
        for next in list {
            let after = play(board, next);
            scores.push(if depth == 0 {
                settled(&after)
            } else {
                plain(&after, depth - 1)
            });
        }
        match board.turn {
            Side::White => scores.into_iter().max().unwrap(),
            Side::Black => scores.into_iter().min().unwrap(),
        }
    }

    fn settled(board: &Board) -> i32 {
        let list = moves(board).into_iter().filter(|&n| promise(board, n) != 0);
        let scores = list
            .map(|n| settled(&play(board, n)))
            .chain([Equation::first().score(board)]);
        match board.turn {
            Side::White => scores.max().unwrap(),
            Side::Black => scores.min().unwrap(),
        }
    }

    #[test]
    fn it_never_plans_to_take_the_pawn() {
        for depth in 1..=5 {
            let list = ranked(TRAP, depth);
            let takes = list.iter().find(|(name, _)| name == "c3b5").unwrap();
            assert_eq!((list[0].1, takes.1), (0, -280), "{depth} moves");
        }
    }

    #[test]
    fn skipping_and_order_never_change_the_answer() {
        let positions = [
            TRAP,
            crate::board::START,
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -",
            "r3k3/1p3p2/8/3n4/8/2N5/1P3P2/R3K3 b - -",
            "k7/8/1Q6/8/8/8/8/6K1 b",
        ];
        for position in positions {
            let board = Board::read(position).unwrap();
            for depth in 1..=2 {
                let equation = first();
                let (low, high) = NOTHING_YET;
                let found = Search::new(&[], &equation, u64::MAX).look(
                    &board,
                    &equation.sums(&board),
                    depth,
                    low,
                    high,
                );
                assert_eq!(found, plain(&board, depth), "{position}, {depth}");
            }
        }
    }

    #[test]
    fn it_mates() {
        assert_eq!(
            best("6k1/1p3ppp/p7/8/8/8/PP3PPP/3R2K1 w", 1000).best.name(),
            "d1d8"
        );
        assert_eq!(
            best("3r2k1/5ppp/8/8/8/8/5PPP/6K1 b", 1000).best.name(),
            "d8d1"
        );
        // Two rooks: mate at once, though it could also wait.
        assert_eq!(best("7k/R7/1R6/8/8/8/8/6K1 w", 10_000).best.name(), "b6b8");
    }

    #[test]
    fn the_budget_is_kept_and_the_answer_is_always_the_same() {
        let (a, b) = (
            best(crate::board::START, 5000),
            best(crate::board::START, 5000),
        );
        assert!(a.seen <= 5000 && a.depth >= 2);
        assert_eq!((a.best, a.score, a.seen), (b.best, b.score, b.seen));
    }

    #[test]
    fn a_side_that_is_losing_goes_for_the_repeated_position() {
        // White is a queen down. The game already had the position after Kh1.
        let board = Board::read("6k1/8/8/8/8/5q2/8/6K1 w - - 4").unwrap();
        let king = moves(&board)
            .into_iter()
            .find(|m| m.name() == "g1h2")
            .unwrap();
        let before = play(&board, king);
        let other = play(&board, moves(&board)[0]);
        let past = [before, other, board];
        assert_eq!(think(&past, &first(), 2000).unwrap().best, king);
        assert_eq!(think(&past, &first(), 2000).unwrap().score, 0);
    }
}
