//! gaja, a small chess engine.

use gaja::board::{Board, START, Side};
use gaja::game::Game;
use gaja::learn::Example;
use gaja::quick::Quick;
use gaja::score::Equation;
use gaja::search::Ideas;
use gaja::{contest, learn, moves, score, search, why};
use std::io::Write;

fn number(word: &str) -> Result<u32, String> {
    match word.parse() {
        Ok(depth) if depth > 0 => Ok(depth),
        _ => Err(format!("{word} is not a number of moves")),
    }
}

/// How many positions the engine looks at before it answers.
const BUDGET: u64 = 200_000;

fn told(found: &search::Thought) -> String {
    format!(
        "{}  {}  {} moves ahead, {} positions",
        found.best.name(),
        score::pawns(found.score),
        found.depth,
        found.seen
    )
}

/// A game in the terminal. You have the pieces of this side.
fn play(you: Side) -> Result<(), String> {
    let mut game = Game::start();
    game.now().show();
    while game.over().is_none() {
        if game.now().turn != you {
            if let Some(found) = search::think(
                &game.past,
                &Quick::new(&Equation::best()),
                Ideas::ALL,
                BUDGET,
            ) {
                println!("gaja> {}", told(&found));
                game.play_move(found.best);
                game.now().show();
            }
            continue;
        }
        if game.check() {
            println!("your king is attacked");
        }
        print!("you> ");
        std::io::stdout().flush().map_err(|e| e.to_string())?;
        let mut line = String::new();
        if std::io::stdin().read_line(&mut line).unwrap_or(0) == 0 {
            println!();
            return Ok(());
        }
        match line.trim() {
            "stop" => return Ok(()),
            "back" if game.past.len() > 2 => {
                game.past.truncate(game.past.len() - 2);
                game.now().show();
            }
            name => {
                if !game.play(name) {
                    println!("not a move here; type it like e2e4");
                }
            }
        }
    }
    println!("{}", game.over().unwrap_or_default());
    Ok(())
}

fn read(file: &str) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))
}

/// The words after a plus are the ideas that the search may use.
fn ideas(name: &str) -> Result<Ideas, String> {
    let mut ideas = Ideas::default();
    for word in name.split('+').skip(1) {
        match word {
            "remember" => ideas.remember = true,
            "count" => ideas.count = true,
            "skim" => ideas.skim = true,
            _ => return Err(format!("I don't know the idea {word}")),
        }
    }
    Ok(ideas)
}

/// "first" is the score of chapter 1, and anything else is a file.
fn equation(name: &str) -> Result<Equation, String> {
    match name.split('+').next().unwrap_or(name) {
        "first" => Ok(Equation::first()),
        file => Equation::read(
            &std::fs::read(file).map_err(|e| format!("{file}: {e}"))?,
        ),
    }
}

/// The score, the patterns that matter most, and what each piece is worth.
fn why(board: &Board) {
    let equation = Equation::best();
    let brings = why::patterns(&equation, board);
    let score = equation.score(board);
    let all: f32 = brings.iter().sum();
    println!("score     {:>5}", score::pawns(score));
    println!("table     {:+.2}", score as f32 / 100.0 - all);
    println!("patterns  {all:+.2}");
    let mut order: Vec<usize> = (0..brings.len()).collect();
    order.sort_by(|&a, &b| brings[b].abs().total_cmp(&brings[a].abs()));
    for &pattern in order.iter().take(3) {
        println!("  number {pattern:2}  {:+.2}", brings[pattern]);
    }
    println!();
    let worth = why::pieces(&equation, board);
    for row in (0..8).rev() {
        print!("{}", row + 1);
        for column in 0..8 {
            let square = row * 8 + column;
            match (worth[square], board.squares[square]) {
                (Some(worth), _) => print!("{:>7}", score::pawns(worth)),
                (None, Some(_)) => print!("{:>7}", "king"),
                (None, None) => print!("{:>7}", "."),
            }
        }
        println!();
    }
    for column in "abcdefgh".chars() {
        print!("{column:>7}");
    }
    println!();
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
            println!(
                "{}",
                score::pawns(Equation::best().score(&Board::read(position)?))
            );
        }
        ["why", position] => why(&Board::read(position)?),
        ["draw", pattern, to] => {
            let equation = Equation::best();
            let pattern = pattern
                .parse()
                .ok()
                .filter(|&pattern| pattern < equation.patterns)
                .ok_or("there is no such pattern")?;
            std::fs::write(to, why::drawing(&equation, pattern))
                .map_err(|e| format!("{to}: {e}"))?;
        }
        ["rank", depth, position] => {
            let board = Board::read(position)?;
            let mut last = None;
            for (next, score) in search::rank(
                &board,
                &Quick::new(&Equation::best()),
                number(depth)?,
            ) {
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
        ["best", budget, position] => {
            let board = Board::read(position)?;
            match search::think(
                &[board],
                &Quick::new(&Equation::best()),
                Ideas::ALL,
                number(budget)?.into(),
            ) {
                Some(found) => println!("{}", told(&found)),
                None => println!("there is no move"),
            }
        }
        ["learn", patterns, from, to] => {
            let text = read(from)?;
            let mut examples = Vec::new();
            for line in text.lines() {
                examples.push(Example::read(line)?);
            }
            if examples.len() < 20 {
                return Err("these are too few positions".to_string());
            }
            // One in twenty is kept aside, to test on.
            let aside =
                examples.split_off(examples.len() - examples.len() / 20);
            println!("{} positions, {} aside", examples.len(), aside.len());
            let patterns =
                patterns.parse().map_err(|_| "how many patterns?")?;
            let found = learn::learn(
                &examples,
                &aside,
                patterns,
                10,
                |round, error| {
                    println!("round {round:2}  error {error:.4}");
                },
            );
            std::fs::write(to, found.write()).map_err(|e| e.to_string())?;
        }
        ["match", a, b, pairs] => {
            let one = (&Quick::new(&equation(a)?), ideas(a)?);
            let two = (&Quick::new(&equation(b)?), ideas(b)?);
            let [won, drawn, lost] =
                contest::contest(one, two, number(pairs)?.into(), 5000);
            println!("{a} against {b}: {won} won, {drawn} drawn, {lost} lost");
        }
        ["play"] => play(Side::White)?,
        ["play", "black"] => play(Side::Black)?,
        _ => println!(
            "gaja {}\n\n  show [position]\n  moves <position>\n  count <moves> [position]\n  score <position>\n  why <position>\n  draw <pattern> <svg file>\n  rank <moves> <position>\n  best <positions> <position>\n  play [black]\n  learn <patterns> <positions file> <equation file>\n  match <equation> <equation> <pairs of games>",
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
