//! gaja, a small chess engine.

mod board;
mod moves;
mod score;
mod search;

use board::{Board, START};

fn number(word: &str) -> Result<u32, String> {
    match word.parse() {
        Ok(depth) if depth > 0 => Ok(depth),
        _ => Err(format!("{word} is not a number of moves")),
    }
}

fn run(words: &[&str]) -> Result<(), String> {
    match words {
        ["show"] => Board::read(START)?.show(),
        ["show", position] => Board::read(position)?.show(),
        ["moves", position] => {
            let board = Board::read(position)?;
            let list = moves::moves(&board);
            let names: Vec<String> = list.iter().map(|m| m.name()).collect();
            if names.is_empty() {
                println!("{}", moves::ending(&board));
            } else {
                let word = if names.len() == 1 { "move" } else { "moves" };
                println!("{} {word}: {}", names.len(), names.join(" "));
            }
        }
        ["count", depth, position @ ..] if position.len() < 2 => {
            let board = Board::read(position.first().unwrap_or(&START))?;
            println!("{}", moves::count(&board, number(depth)?));
        }
        ["score", position] => {
            println!("{}", score::pawns(score::score(&Board::read(position)?)));
        }
        ["rank", depth, position] => {
            let board = Board::read(position)?;
            let mut last = None;
            for (next, score) in search::rank(&board, number(depth)?) {
                if last != Some(score) {
                    if last.is_some() {
                        println!();
                    }
                    print!("{:>5} ", score::pawns(score));
                    last = Some(score);
                }
                print!(" {}", next.name());
            }
            println!();
        }
        ["work", depth, position] => {
            let (board, depth) = (Board::read(position)?, number(depth)?);
            let mut seen = 0;
            let found = search::look(&board, depth, &mut seen);
            println!("every move:  {seen} positions, {}", score::pawns(found));
            seen = 0;
            let (low, high) = search::NOTHING_YET;
            let found = search::look_less(&board, depth, low, high, &mut seen);
            println!("with skips:  {seen} positions, {}", score::pawns(found));
        }
        _ => println!(
            "gaja {}\n\n  show [position]\n  moves <position>\n  count <moves> [position]\n  score <position>\n  rank <moves> <position>\n  work <moves> <position>",
            env!("CARGO_PKG_VERSION")
        ),
    }
    Ok(())
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    if let Err(problem) = run(&words) {
        eprintln!("{problem}");
        std::process::exit(1);
    }
}
