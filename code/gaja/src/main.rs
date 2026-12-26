//! gaja, a small chess engine.

mod board;
mod moves;

use board::{Board, START};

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
            let depth = depth
                .parse()
                .map_err(|_| format!("{depth} is not a number of moves"))?;
            let board = Board::read(position.first().unwrap_or(&START))?;
            println!("{}", moves::count(&board, depth));
        }
        _ => println!(
            "gaja {}\n\n  show [position]\n  moves <position>\n  count <moves> [position]",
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
