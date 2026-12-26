"""Make the file of scored positions for chapter 7: games that Stockfish plays against itself from random openings, with some
random moves, and its score of each quiet position. Usage: make_positions.py SEED GAMES OUT [NODES]"""
import chess, chess.engine, random, sys
seed, games, out = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]; nodes = int(sys.argv[4]) if len(sys.argv) > 4 else 4000
random.seed(seed); seen = set()
e = chess.engine.SimpleEngine.popen_uci("stockfish"); e.configure({"Threads": 1, "Hash": 16})
with open(out, "w") as f:
    for g in range(games):
        b = chess.Board()
        for _ in range(random.choice((6, 7, 8, 9))):
            m = list(b.legal_moves)
            if not m: break
            b.push(random.choice(m))
        for ply in range(160):
            if b.is_game_over() or b.can_claim_draw(): break
            r = e.play(b, chess.engine.Limit(nodes=nodes), info=chess.engine.INFO_SCORE, game=g)
            s = r.info["score"].white().score(mate_score=3000)
            quiet = not b.is_check() and not b.is_capture(r.move) and not r.move.promotion
            key = b.board_fen() + ("w" if b.turn else "b")
            if quiet and key not in seen and abs(s) < 2000:
                seen.add(key); f.write(f"{key[:-1]} {key[-1]} {s}\n")
            if abs(s) > 1500 and random.random() < 0.3: break
            b.push(r.move if random.random() > 0.12 else random.choice(list(b.legal_moves)))
e.quit()
