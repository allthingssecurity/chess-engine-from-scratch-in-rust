//! Two equations play against each other, with the same search.

use crate::game::Game;
use crate::moves::moves;
use crate::quick::Quick;
use crate::search::{Ideas, think};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// An equation, and the ideas that its search uses.
pub type Player<'a> = (&'a Quick, Ideas);

/// Numbers that look random, but are the same each time.
pub struct Dice(pub u64);

impl Dice {
    pub fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize % limit
    }
}

/// Six moves by chance, so that the games are not all the same.
fn opening(number: u64) -> Game {
    let mut dice = Dice((number + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    loop {
        let mut game = Game::start();
        for _ in 0..6 {
            let list = moves(game.now());
            if !list.is_empty() {
                game.play_move(list[dice.below(list.len())]);
            }
        }
        if game.over().is_none() {
            return game;
        }
    }
}

/// Play to the end. 1 if White wins, -1 if Black wins, 0 for a draw.
fn finish(mut game: Game, white: Player, black: Player, budget: u64) -> i32 {
    while game.over().is_none() {
        let white_moves = game.past.len() % 2 == 1;
        let (quick, ideas) = if white_moves { white } else { black };
        match think(&game.past, quick, ideas, budget) {
            Some(found) => game.play_move(found.best),
            None => break,
        }
    }
    match (
        moves(game.now()).is_empty() && game.check(),
        game.past.len() % 2,
    ) {
        (false, _) => 0,
        (true, 1) => -1,
        (true, _) => 1,
    }
}

/// `pairs` openings, each played twice with the colours changed. The result is
/// how often the first equation has won, drawn and lost.
pub fn contest(a: Player, b: Player, pairs: u64, budget: u64) -> [u64; 3] {
    let next = AtomicU64::new(0);
    let sums = [const { AtomicU64::new(0) }; 3];
    let hands = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..hands.div_ceil(2) {
            scope.spawn(|| {
                loop {
                    let number = next.fetch_add(1, Relaxed);
                    if number >= pairs {
                        break;
                    }
                    let first = finish(opening(number), a, b, budget);
                    let second = -finish(opening(number), b, a, budget);
                    for result in [first, second] {
                        sums[(1 - result) as usize].fetch_add(1, Relaxed);
                    }
                }
            });
        }
    });
    sums.map(|sum| sum.load(Relaxed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::score::Equation;

    #[test]
    fn a_equation_against_itself_is_even() {
        let quick = Quick::new(&Equation::first());
        let player = (&quick, Ideas::ALL);
        let [won, drawn, lost] = contest(player, player, 4, 300);
        assert_eq!((won, won + drawn + lost), (lost, 8));
    }

    #[test]
    fn the_openings_are_different_and_repeaequation() {
        let line = |n| opening(n).now().letters();
        assert_eq!(line(3), line(3));
        assert_ne!(line(3), line(4));
    }
}
