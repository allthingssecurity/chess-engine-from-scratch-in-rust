//! gaja for the browser. The page writes a question into our memory, calls
//! `ask`, and reads the answer from the same place.

use gaja::game::Game;
use gaja::quick::Quick;
use gaja::score::{Equation, pawns};
use gaja::{moves, search};
use std::cell::RefCell;

/// Room for one question or one answer. A long game needs about 3,000 bytes.
const ROOM: usize = 1 << 16;

thread_local! {
    static TEXT: RefCell<Vec<u8>> = RefCell::new(vec![0; ROOM]);
}

/// Where the shared piece of memory begins.
#[unsafe(no_mangle)]
pub extern "C" fn place() -> *mut u8 {
    TEXT.with_borrow_mut(|text| text.as_mut_ptr())
}

/// The question is `length` bytes long. The result is the length of the answer.
#[unsafe(no_mangle)]
pub extern "C" fn ask(length: usize) -> usize {
    TEXT.with_borrow_mut(|text| {
        let length = length.min(ROOM);
        let question = String::from_utf8_lossy(&text[..length]).into_owned();
        let answer = answer(&question);
        let length = answer.len().min(ROOM);
        text[..length].copy_from_slice(&answer.as_bytes()[..length]);
        length
    })
}

/// A question is a budget and then all the moves of the game so far. With a
/// budget of 0 the engine doesn't think. The answer has one thing on a line.
fn answer(question: &str) -> String {
    let mut words = question.split_whitespace();
    let budget = words.next().and_then(|word| word.parse().ok()).unwrap_or(0);
    let mut game = Game::start();
    for name in words {
        if !game.play(name) {
            return format!("error {name} is not a move here");
        }
    }
    let mut told = String::new();
    if budget > 0
        && game.over().is_none()
        && let Some(found) = search::think(
            &game.past,
            &Quick::new(&Equation::best()),
            search::Ideas::ALL,
            budget,
        )
    {
        game.play_move(found.best);
        told = format!(
            "played {}\nscore {}\ndepth {}\n",
            found.best.name(),
            pawns(found.score),
            found.depth
        );
    }
    let list = moves::moves(game.now());
    let names: Vec<String> = list.iter().map(|next| next.name()).collect();
    format!(
        "{told}board {}\nmoves {}\nover {}",
        game.now().letters(),
        names.join(" "),
        game.over().unwrap_or("")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_answers_a_question() {
        let told = answer("1000 e2e4");
        assert!(told.starts_with("played "), "{told}");
        assert!(told.contains("\nboard ") && told.ends_with("over "));
        let quiet = answer("0");
        assert!(quiet.starts_with("board RNBQKBNR"), "{quiet}");
        assert!(quiet.contains("moves b1c3 b1a3"), "{quiet}");
    }

    #[test]
    fn it_refuses_a_wrong_move_and_knows_the_end() {
        assert_eq!(answer("0 e2e5"), "error e2e5 is not a move here");
        assert!(answer("9 f2f3 e7e5 g2g4 d8h4").ends_with("mate"));
    }

    #[test]
    fn it_goes_through_the_shared_memory() {
        let question = b"0 e2e4";
        TEXT.with_borrow_mut(|text| text[..6].copy_from_slice(question));
        let length = ask(question.len());
        TEXT.with_borrow(|text| {
            assert!(text[..length].starts_with(b"board RNBQKBNR"));
        });
        assert!(!place().is_null());
    }
}
