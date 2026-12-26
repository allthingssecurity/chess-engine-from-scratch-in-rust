// The page: it draws the board and passes your moves to the engine.

const at = (id) => document.getElementById(id);
const worker = new Worker("worker.js", { type: "module" });

let played = []; // the moves of the game, such as "e2e4"
let you = "white";
let now = null; // the engine's last answer
let picked = null; // the square you have clicked, such as "e2"
let busy = true;

// "a1" for 0, "h8" for 63
const name = (square) => "abcdefgh"[square % 8] + (Math.floor(square / 8) + 1);

function ask(budget) {
  busy = true;
  worker.postMessage([budget, ...played].join(" "));
}

worker.onmessage = (message) => {
  if (message.data === "ready") return ask(0);
  now = {};
  for (const line of message.data.split("\n")) {
    const space = line.indexOf(" ");
    now[line.slice(0, space)] = line.slice(space + 1);
  }
  now.moves = now.moves.split(" ").filter((move) => move !== "");
  if (now.played) played.push(now.played);
  busy = false;
  draw();
  const turn = played.length % 2 === 0 ? "white" : "black";
  if (now.over) {
    at("says").textContent = `The game is over: ${now.over}.`;
  } else if (turn !== you) {
    at("says").textContent = "gaja is thinking...";
    ask(at("budget").value);
  } else if (now.played) {
    at("says").textContent =
      `gaja played ${now.played}. It looked ${now.depth} moves ahead. ` +
      `Score: ${now.score}. Your move.`;
  } else {
    at("says").textContent = "Your move.";
  }
};

function draw() {
  const board = at("board");
  board.replaceChildren();
  for (let i = 0; i < 64; i++) {
    // The page fills from the top left, and White sits at the bottom.
    const square = you === "white" ? (7 - (i >> 3)) * 8 + (i & 7) : (i >> 3) * 8 + 7 - (i & 7);
    const place = name(square);
    const piece = now.board[square];
    const button = document.createElement("button");
    button.title = piece === "." ? place : `${piece} on ${place}`;
    if (((square >> 3) + square) % 2 === 0) button.classList.add("dark");
    if (played.at(-1)?.slice(0, 4).includes(place)) button.classList.add("last");
    if (place === picked) button.classList.add("picked");
    if (picked && now.moves.some((move) => move.startsWith(picked + place))) {
      button.classList.add("goal");
    }
    if (piece !== ".") {
      const side = piece === piece.toUpperCase() ? "w" : "b";
      const image = `pieces/${side}${piece.toLowerCase()}.svg`;
      button.style.backgroundImage = `url(${image})`;
    }
    button.onclick = () => click(place);
    board.append(button);
  }
}

async function click(place) {
  if (busy || now.over) return;
  const fits = now.moves.filter((move) => picked && move.startsWith(picked + place));
  if (fits.length === 0) {
    const mine = now.moves.some((move) => move.startsWith(place));
    picked = mine && place !== picked ? place : null;
    return draw();
  }
  const move = fits.length === 1 ? fits[0] : picked + place + (await choose());
  picked = null;
  played.push(move);
  ask(0);
}

// A pawn on the last row: which piece shall it become?
function choose() {
  const box = at("becomes");
  box.returnValue = "q";
  box.showModal();
  return new Promise((done) => {
    for (const button of box.children) {
      button.onclick = () => box.close(button.value);
    }
    box.onclose = () => done(box.returnValue || "q");
  });
}

function begin(side) {
  if (busy) return;
  [you, played, picked] = [side, [], null];
  ask(0);
}
at("white").onclick = () => begin("white");
at("black").onclick = () => begin("black");
at("back").onclick = () => {
  if (busy) return;
  const mine = played.length % 2 === (you === "white" ? 0 : 1);
  if (played.length < (you === "white" ? 1 : 2)) return;
  played.length -= mine ? 2 : 1;
  picked = null;
  ask(0);
};
