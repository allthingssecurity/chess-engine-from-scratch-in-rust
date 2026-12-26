//! The moves of the pieces, and the rule that the king comes first.

use crate::board::{Board, Kind, Piece, Side, name, square};

/// A move: from one square to another.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Move {
    pub from: usize,
    pub to: usize,
    /// What a pawn turns into on the last row.
    pub becomes: Option<Kind>,
}

impl Move {
    pub fn name(self) -> String {
        let becomes = match self.becomes {
            Some(Kind::Queen) => "q",
            Some(Kind::Rook) => "r",
            Some(Kind::Bishop) => "b",
            Some(Kind::Knight) => "n",
            _ => "",
        };
        format!("{}{}{becomes}", name(self.from), name(self.to))
    }
}

/// A move that changes nothing but the square.
fn plain(from: usize, to: usize) -> Move {
    Move {
        from,
        to,
        becomes: None,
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

/// How many squares can a knight jump to from here, on an empty board?
pub fn jumps(square: usize) -> i32 {
    KNIGHT
        .iter()
        .filter(|&&way| step(square, way).is_some())
        .count() as i32
}

/// Knight and king: one step in each direction.
fn one_step(board: &Board, from: usize, steps: &[Step], list: &mut Vec<Move>) {
    for &way in steps {
        if let Some(to) = step(from, way) {
            let own =
                board.squares[to].is_some_and(|piece| piece.side == board.turn);
            if !own {
                list.push(plain(from, to));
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
                None => list.push(plain(from, to)),
                Some(piece) => {
                    if piece.side != board.turn {
                        list.push(plain(from, to));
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
        arrive(from, to, list);
        if from / 8 == first_row
            && let Some(to) = step(from, (0, 2 * up))
            && board.squares[to].is_none()
        {
            list.push(plain(from, to));
        }
    }
    for right in [-1, 1] {
        if let Some(to) = step(from, (right, up)) {
            let other =
                board.squares[to].is_some_and(|piece| piece.side != board.turn);
            if other || board.passing == Some(to) {
                arrive(from, to, list);
            }
        }
    }
}

/// A pawn on the last row turns into another piece. Elsewhere it stays a pawn.
fn arrive(from: usize, to: usize, list: &mut Vec<Move>) {
    if to / 8 == 0 || to / 8 == 7 {
        for kind in [Kind::Queen, Kind::Rook, Kind::Bishop, Kind::Knight] {
            list.push(Move {
                from,
                to,
                becomes: Some(kind),
            });
        }
    } else {
        list.push(plain(from, to));
    }
}

/// The king goes two squares towards a rook, and the rook jumps over him.
fn castle(board: &Board, from: usize, list: &mut Vec<Move>) {
    let first = if board.turn == Side::White { 0 } else { 2 };
    let other = board.turn.other();
    if board.castling[first] {
        let between = [from + 1, from + 2];
        if between.iter().all(|&s| board.squares[s].is_none())
            && !attacked(board, from, other)
            && !attacked(board, from + 1, other)
        {
            list.push(plain(from, from + 2));
        }
    }
    if board.castling[first + 1] {
        let between = [from - 1, from - 2, from - 3];
        if between.iter().all(|&s| board.squares[s].is_none())
            && !attacked(board, from, other)
            && !attacked(board, from - 1, other)
        {
            list.push(plain(from, from - 2));
        }
    }
}

/// Does this piece stand one step away from the square?
fn near(board: &Board, square: usize, steps: &[Step], piece: Piece) -> bool {
    for &way in steps {
        if let Some(at) = step(square, way)
            && board.squares[at] == Some(piece)
        {
            return true;
        }
    }
    false
}

/// Is this piece, or a queen of its side, the first one we meet on the way?
fn far(board: &Board, square: usize, steps: &[Step], piece: Piece) -> bool {
    let queen = Piece {
        kind: Kind::Queen,
        ..piece
    };
    for &way in steps {
        let mut here = square;
        while let Some(at) = step(here, way) {
            if let Some(first) = board.squares[at] {
                if first == piece || first == queen {
                    return true;
                }
                break;
            }
            here = at;
        }
    }
    false
}

/// Could a piece of this side take something on the square?
pub fn attacked(board: &Board, square: usize, side: Side) -> bool {
    let back = if side == Side::White { -1 } else { 1 };
    let piece = |kind| Piece { side, kind };
    near(board, square, &KNIGHT, piece(Kind::Knight))
        || far(board, square, &STRAIGHT, piece(Kind::Rook))
        || far(board, square, &DIAGONAL, piece(Kind::Bishop))
        || near(board, square, &[(-1, back), (1, back)], piece(Kind::Pawn))
        || near(board, square, &STRAIGHT, piece(Kind::King))
        || near(board, square, &DIAGONAL, piece(Kind::King))
}

/// Is the king of this side attacked?
pub fn in_check(board: &Board, side: Side) -> bool {
    match board.king(side) {
        Some(square) => attacked(board, square, side.other()),
        None => false,
    }
}

/// All the moves of the side whose turn it is.
pub fn moves(board: &Board) -> Vec<Move> {
    moves_with(board, |_| true)
}

/// Only the moves for which `wanted` says yes. It is asked first, because
/// finding out whether the king is safe takes much longer.
pub fn moves_with(board: &Board, wanted: impl Fn(Move) -> bool) -> Vec<Move> {
    let mut list = tries(board);
    list.retain(|&next| {
        wanted(next) && !in_check(&play(board, next), board.turn)
    });
    list
}

/// Why there are no more moves.
pub fn ending(board: &Board) -> &'static str {
    if in_check(board, board.turn) {
        "no moves, and the king is attacked: mate"
    } else {
        "no moves, but the king is safe: a draw"
    }
}

/// What the pieces can do, before we ask whether the king is safe.
fn tries(board: &Board) -> Vec<Move> {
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
                castle(board, from, &mut list);
            }
        }
    }
    list
}

/// What this move takes.
pub fn taken(board: &Board, next: Move) -> Option<Kind> {
    let pawn = board.squares[next.from].map(|piece| piece.kind);
    if board.passing == Some(next.to) && pawn == Some(Kind::Pawn) {
        return Some(Kind::Pawn);
    }
    board.squares[next.to].map(|piece| piece.kind)
}

/// The board after a move. The old board stays as it is.
pub fn play(board: &Board, played: Move) -> Board {
    let Move { from, to, becomes } = played;
    let mut next = board.clone();
    next.squares[to] = next.squares[from];
    next.squares[from] = None;
    next.turn = board.turn.other();
    next.passing = None;
    next.still += 1;

    let kind = board.squares[from].map(|piece| piece.kind);
    if kind == Some(Kind::Pawn) || board.squares[to].is_some() {
        next.still = 0;
    }
    if kind == Some(Kind::Pawn) {
        if from.abs_diff(to) == 16 {
            next.passing = Some((from + to) / 2);
        }
        if board.passing == Some(to) {
            next.squares[square(to % 8, from / 8)] = None;
        }
        if let Some(kind) = becomes {
            next.squares[to] = Some(Piece {
                side: board.turn,
                kind,
            });
        }
    }
    if kind == Some(Kind::King) && from.abs_diff(to) == 2 {
        let (rook, over) = if to > from {
            (from + 3, from + 1)
        } else {
            (from - 4, from - 1)
        };
        next.squares[over] = next.squares[rook];
        next.squares[rook] = None;
    }
    for corner in [from, to] {
        match corner {
            7 => next.castling[0] = false,
            0 => next.castling[1] = false,
            4 => next.castling[0..2].fill(false),
            63 => next.castling[2] = false,
            56 => next.castling[3] = false,
            60 => next.castling[2..4].fill(false),
            _ => {}
        }
    }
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

    const HARD: &str =
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -";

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
        let after = play(&before, plain(12, 28));
        assert!(before.squares[12].is_some() && before.squares[28].is_none());
        assert!(after.squares[12].is_none() && after.squares[28].is_some());
        assert!(after.turn == Side::Black && after.passing == Some(20));
    }

    #[test]
    fn check_leaves_one_move() {
        let position =
            "rnbqkbnr/ppppp1pp/5p2/7Q/8/4P3/PPPP1PPP/RNB1KBNR b KQkq -";
        assert_eq!(names(position, ""), ["g7g6"]);
    }

    #[test]
    fn mate_and_stalemate_have_no_moves() {
        let mate = Board::read(
            "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq -",
        )
        .unwrap();
        assert!(moves(&mate).is_empty() && in_check(&mate, Side::White));
        let stalemate = Board::read("k7/8/1Q6/8/8/8/8/6K1 b - -").unwrap();
        assert!(
            moves(&stalemate).is_empty() && !in_check(&stalemate, Side::Black)
        );
    }

    fn counts(position: &str, published: &[u64]) {
        let board = Board::read(position).unwrap();
        for (depth, &number) in (1..).zip(published) {
            assert_eq!(
                count(&board, depth),
                number,
                "{position}, {depth} moves"
            );
        }
    }

    #[test]
    fn the_start_has_the_published_counts() {
        counts(START, &[20, 400, 8_902, 197_281, 4_865_609]);
    }

    #[test]
    fn the_difficult_position_has_the_published_counts() {
        counts(HARD, &[48, 2_039, 97_862, 4_085_603]);
    }

    #[test]
    fn two_more_positions_have_the_published_counts() {
        counts(
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -",
            &[14, 191, 2_812, 43_238, 674_624],
        );
        counts(
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ -",
            &[44, 1_486, 62_379, 2_103_487],
        );
    }
}
