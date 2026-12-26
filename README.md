# Chess Engine from Scratch in Rust: the code

This is the code for the book **Chess Engine from Scratch in Rust: One equation that plays chess, and how to read it**, by Shashank Mohan Jain.

The program is called **gaja**, an old Indian word for elephant. It knows the rules, looks ahead, and scores every position with one equation whose numbers it has learned. It plays in the terminal and, as WebAssembly, in the browser. It uses only the Rust standard library.

## Try it

You need git and Rust from [rustup](https://rustup.rs). The program was tested on macOS on an Apple M-series Mac.

```
git clone https://github.com/allthingssecurity/chess-engine-from-scratch-in-rust.git
cd chess-engine-from-scratch-in-rust/code
cargo run -q --release -- play
```

Type a move as two squares, such as `e2e4`. For the browser, run `rustup target add wasm32-unknown-unknown` once, then `web/build.sh` and `python3 -m http.server 8000 --directory web`, and open `http://localhost:8000/`.

## One tag for each chapter

`git checkout ch05` gives the code as it stands at the end of chapter 5.

| Tag | Chapter | What is new |
|---|---|---|
| `ch01` | A score for a position | the program can say its name |
| `ch02` | The board and the moves | the board, the moves, and counting them |
| `ch03` | The king comes first | check and the special moves |
| `ch04` | Looking ahead | the search |
| `ch05` | A game in the terminal | captures first, a budget, a whole game |
| `ch06` | A game in the browser | WebAssembly |
| `ch07` | Numbers learned from positions | a learned table |
| `ch08` | The first pattern | the equation of the book |
| `ch09` | Sixteen, then sixty-four | more patterns |
| `ch10` | Only what changed | the same scores, faster |
| `ch11` | Reading the patterns | `why` and `draw` |
| `ch12` | All the way to 1,024 | the large equation |
| `ch13` | How strong is it? | three ideas for the search, each tested |

## Thanks and licences

The code has the MIT licence, see `LICENSE`. The chess pieces in `code/web/pieces` were drawn by Colin M.L. Burnett and have their own licence there. The positions in `code/data/positions.txt` were scored by Stockfish.

`code/data/thousand.cheq` holds only learned numbers. The positions it was learned from came from games that engines played on the author's computer. Their scores came from a neural network that the author trained on the public collection [linrock/bullet-training-data](https://huggingface.co/datasets/linrock/bullet-training-data). None of that collection is in this repository. Its page names no licence.
