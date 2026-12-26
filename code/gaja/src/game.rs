//! A whole game: every position so far, and how it can end.

use crate::board::{Board, START};
use crate::moves::{Move, ending, in_check, moves, play};

pub struct Game {
    /// Every position since the start. The last one is on the board now.
    pub past: Vec<Board>,
}

impl Game {
    pub fn start() -> Game {
        Game {
            past: vec![Board::read(START).unwrap()],
        }
    }

    pub fn now(&self) -> &Board {
        self.past.last().unwrap()
    }

    /// Play a move by its name, such as "e2e4". False if it is not allowed.
    pub fn play(&mut self, name: &str) -> bool {
        let list = moves(self.now());
        match list.into_iter().find(|next| next.name() == name) {
            Some(next) => {
                self.play_move(next);
                true
            }
            None => false,
        }
    }

    pub fn play_move(&mut self, next: Move) {
        self.past.push(play(self.now(), next));
    }

    /// Why the game is over, or None if it goes on.
    pub fn over(&self) -> Option<&'static str> {
        let now = self.now();
        if moves(now).is_empty() {
            return Some(ending(now));
        }
        if self.past.iter().filter(|old| old.same(now)).count() >= 3 {
            return Some("the same position for the third time: a draw");
        }
        if now.still >= 100 {
            return Some("fifty moves each and nothing has happened: a draw");
        }
        if now.squares.iter().flatten().count() == 2 {
            return Some("only the two kings are left: a draw");
        }
        None
    }

    pub fn check(&self) -> bool {
        in_check(self.now(), self.now().turn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(names: &str) -> Game {
        let mut game = Game::start();
        for name in names.split_whitespace() {
            assert!(game.play(name), "{name}");
        }
        game
    }

    #[test]
    fn only_allowed_moves_are_played() {
        let mut game = game("e2e4 e7e5");
        assert!(!game.play("e4e5"));
        assert!(!game.play("hello"));
        assert_eq!(game.past.len(), 3);
    }

    #[test]
    fn mate_ends_the_game() {
        let game = game("f2f3 e7e5 g2g4 d8h4");
        assert!(game.over().unwrap().ends_with("mate"));
    }

    #[test]
    fn the_third_time_is_a_draw() {
        let around = "g1f3 g8f6 f3g1 f6g8";
        assert!(game(around).over().is_none());
        assert!(game(&format!("{around} {around}")).over().is_some());
    }

    #[test]
    fn a_pawn_move_starts_the_counting_again() {
        assert_eq!(game("g1f3 g8f6 b1c3").now().still, 3);
        assert_eq!(game("g1f3 g8f6 b1c3 e7e5").now().still, 0);
        assert_eq!(game("e2e4 d7d5 g1f3 d5e4").now().still, 0);
    }
}
