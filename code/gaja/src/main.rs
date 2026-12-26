//! gaja, a small chess engine.

mod board;
mod moves;

use board::{Board, START};

fn run(words: &[&str]) -> Result<(), String> {
    match words {
        ["show"] => Board::read(START)?.show(),
        ["show", position] => Board::read(position)?.show(),
        ["moves", position] => {
            let list = moves::moves(&Board::read(position)?);
            let names: Vec<String> = list.iter().map(|m| m.name()).collect();
            println!("{} moves: {}", names.len(), names.join(" "));
        }
        ["count", depth] => {
            let depth = depth
                .parse()
                .map_err(|_| format!("{depth} is not a number of moves"))?;
            println!("{}", moves::count(&Board::read(START)?, depth));
        }
        _ => println!(
            "gaja {}\n\n  show [position]\n  moves <position>\n  count <moves>",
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
