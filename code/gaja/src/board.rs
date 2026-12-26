//! The board: 64 squares in one list, whose turn it is, and what the special
//! moves have to remember.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side {
    White,
    Black,
}

impl Side {
    pub fn other(self) -> Side {
        match self {
            Side::White => Side::Black,
            Side::Black => Side::White,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Piece {
    pub side: Side,
    pub kind: Kind,
}

impl Piece {
    /// 0 to 11, a number for each kind and side.
    pub fn number(self) -> usize {
        self.kind as usize * 2 + self.side as usize
    }
}

#[derive(Clone)]
pub struct Board {
    pub squares: [Option<Piece>; 64],
    pub turn: Side,
    /// May White castle short, White long, Black short, Black long?
    pub castling: [bool; 4],
    /// The square a pawn has just jumped over.
    pub passing: Option<usize>,
    /// Moves since a pawn moved or something was taken.
    pub still: u32,
}

/// The position every game of chess starts from.
pub const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -";

/// The number of a square: a1 is 0, b1 is 1, and h8 is 63.
pub fn square(column: usize, row: usize) -> usize {
    row * 8 + column
}

/// The name of a square: 0 is "a1".
pub fn name(square: usize) -> String {
    let column = b"abcdefgh"[square % 8] as char;
    format!("{column}{}", square / 8 + 1)
}

/// The number of a square from its name: "a1" is 0.
fn named(name: &str) -> Option<usize> {
    (0..64).find(|&square| self::name(square) == name)
}

/// The letter of a piece. White has capitals.
pub fn letter(piece: Piece) -> char {
    let small = match piece.kind {
        Kind::Pawn => 'p',
        Kind::Knight => 'n',
        Kind::Bishop => 'b',
        Kind::Rook => 'r',
        Kind::Queen => 'q',
        Kind::King => 'k',
    };
    if piece.side == Side::White {
        small.to_ascii_uppercase()
    } else {
        small
    }
}

/// The piece that a letter stands for.
fn piece(letter: char) -> Option<Piece> {
    let side = if letter.is_uppercase() {
        Side::White
    } else {
        Side::Black
    };
    let kind = match letter.to_ascii_lowercase() {
        'p' => Kind::Pawn,
        'n' => Kind::Knight,
        'b' => Kind::Bishop,
        'r' => Kind::Rook,
        'q' => Kind::Queen,
        'k' => Kind::King,
        _ => return None,
    };
    Some(Piece { side, kind })
}

impl Board {
    /// Read a position from its line of text.
    pub fn read(text: &str) -> Result<Board, String> {
        let mut parts = text.split_whitespace();
        let rows: Vec<&str> = parts.next().unwrap_or("").split('/').collect();
        if rows.len() != 8 {
            return Err(format!(
                "a position has 8 rows, and this one has {}",
                rows.len()
            ));
        }
        let mut squares = [None; 64];
        for (from_top, text) in rows.iter().enumerate() {
            let row = 7 - from_top;
            let mut column = 0;
            for sign in text.chars() {
                if let Some(empty) = sign.to_digit(10) {
                    column += empty as usize;
                } else {
                    let piece = piece(sign)
                        .ok_or(format!("no piece has the letter {sign}"))?;
                    if column < 8 {
                        squares[square(column, row)] = Some(piece);
                    }
                    column += 1;
                }
            }
            if column != 8 {
                return Err(format!(
                    "row {} has {column} squares, not 8",
                    row + 1
                ));
            }
        }
        let turn = match parts.next() {
            Some("w") => Side::White,
            Some("b") => Side::Black,
            _ => {
                return Err(
                    "after the rows comes w or b, for whose turn it is"
                        .to_string(),
                );
            }
        };
        let may = parts.next().unwrap_or("-");
        // Only believe it if the king and the rook are still at home.
        let castling = [('K', 4, 7), ('Q', 4, 0), ('k', 60, 63), ('q', 60, 56)]
            .map(|(sign, king, rook)| {
                let (k, r) = if king == 4 { ('K', 'R') } else { ('k', 'r') };
                may.contains(sign)
                    && squares[king] == piece(k)
                    && squares[rook] == piece(r)
            });
        let passing = named(parts.next().unwrap_or("-"))
            .filter(|&square| squares[square].is_none());
        let still = parts.next().and_then(|n| n.parse().ok()).unwrap_or(0);
        Ok(Board {
            squares,
            turn,
            castling,
            passing,
            still,
        })
    }

    /// Where is the king of this side?
    pub fn king(&self, side: Side) -> Option<usize> {
        let king = Some(Piece {
            side,
            kind: Kind::King,
        });
        self.squares.iter().position(|&piece| piece == king)
    }

    /// A number for the position. Two different positions nearly always get
    /// different numbers.
    pub fn key(&self) -> u64 {
        let mut key = self.turn as u64;
        for piece in self.squares {
            let number = piece.map_or(0, |piece| 1 + piece.number() as u64);
            key = (key ^ number).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            key = key.rotate_left(23);
        }
        key
    }

    /// The same position: the same pieces, and the same moves are possible.
    pub fn same(&self, other: &Board) -> bool {
        self.turn == other.turn
            && self.squares == other.squares
            && self.castling == other.castling
            && self.passing == other.passing
    }

    /// The 64 squares as 64 letters, from a1 to h8, with dots for the empty.
    pub fn letters(&self) -> String {
        self.squares
            .iter()
            .map(|square| square.map_or('.', letter))
            .collect()
    }

    /// Print the board, White at the bottom.
    pub fn show(&self) {
        for row in (0..8).rev() {
            print!("{} ", row + 1);
            for column in 0..8 {
                match self.squares[square(column, row)] {
                    Some(piece) => print!(" {}", letter(piece)),
                    None => print!(" ."),
                }
            }
            println!();
        }
        println!("   a b c d e f g h");
        println!("{:?} to move", self.turn);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_have_the_right_numbers_and_names() {
        assert_eq!(
            (square(0, 0), square(1, 0), square(3, 3), square(7, 7)),
            (0, 1, 27, 63)
        );
        assert_eq!(
            (name(0), name(1), name(27), name(63)),
            ("a1".into(), "b1".into(), "d4".into(), "h8".into())
        );
    }

    #[test]
    fn reading_puts_the_pieces_on_their_squares() {
        let board =
            Board::read("6k1/1p3ppp/p7/8/3n4/8/PP3PPP/1N4K1 w").unwrap();
        assert_eq!(
            board.squares[1],
            Some(Piece {
                side: Side::White,
                kind: Kind::Knight
            })
        );
        assert_eq!(
            board.squares[27],
            Some(Piece {
                side: Side::Black,
                kind: Kind::Knight
            })
        );
        assert_eq!(board.squares.iter().flatten().count(), 14);
        assert!(board.turn == Side::White);
    }

    #[test]
    fn reading_keeps_what_the_special_moves_need() {
        let board = Board::read("4k2r/8/8/8/4P3/8/8/R3K3 b KQkq e3").unwrap();
        assert_eq!(board.castling, [false, true, true, false]);
        assert_eq!(board.passing, Some(20));
    }

    #[test]
    fn broken_positions_are_refused() {
        for text in [
            "",
            "8/8 w",
            "9/8/8/8/8/8/8/8 w",
            "ppppppppp/8/8/8/8/8/8/8 w",
            "x7/8/8/8/8/8/8/8 w",
            "8/8/8/8/8/8/8/8",
        ] {
            assert!(Board::read(text).is_err(), "{text}");
        }
    }
}
