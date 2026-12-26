// The engine lives here, away from the page, so that the page never freezes.

const file = await fetch("engine.wasm");
const { instance } = await WebAssembly.instantiateStreaming(file);
const engine = instance.exports;

// The memory can grow while the engine works, and then the old view of it is
// gone. So we take a fresh one each time, after the engine has been called.
function view(length) {
  const place = engine.place();
  return new Uint8Array(engine.memory.buffer, place, length);
}

function ask(question) {
  const letters = new TextEncoder().encode(question);
  view(letters.length).set(letters);
  const length = engine.ask(letters.length);
  return new TextDecoder().decode(view(length));
}

onmessage = (message) => postMessage(ask(message.data));
postMessage("ready");
