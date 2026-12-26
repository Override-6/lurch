// Picks how to draw, asks the browser what is printed on the keys, then starts the game.
const asked = new URLSearchParams(location.search);
const $ = id => document.getElementById(id);
const said = text => { $('said').textContent = text; };

async function drawing() {
  // Some browsers offer a WebGPU worked out on the processor: far too slow.
  const gpu = asked.get('draw') === 'webgl2' ? null : await navigator.gpu?.requestAdapter().catch(() => null);
  if (gpu && !gpu.isFallbackAdapter && !gpu.info?.isFallbackAdapter && gpu.info?.architecture !== 'swiftshader') {
    globalThis.lurchCard = gpu.info?.description || [gpu.info?.vendor, gpu.info?.architecture].filter(Boolean).join(' ');
    return 'webgpu';
  }
  if (document.createElement('canvas').getContext('webgl2')) return 'webgl2';
  return null;
}

async function labels() {
  const map = await navigator.keyboard?.getLayoutMap?.().catch(() => null);
  return map ? [...map].map(([code, label]) => `${code} ${label}`).join('\n') : '';
}

// The game moves once for each frame it draws, so its frame rate has to be the player's cap and
// not the screen's: frames are called at `lurchFps` (set by the game) in place of the browser's
// own pace. A timer is late by up to some milliseconds, so the last stretch is spent on messages,
// which come back at once.
function pace() {
  const own = window.requestAnimationFrame.bind(window);
  const { port1, port2 } = new MessageChannel();
  let waiting = new Map(), next = 0, due = 0, cost = 0, running = false;
  const turn = () => {
    const now = performance.now();
    if (now < due) {
      if (due - now > 8) setTimeout(() => port2.postMessage(0), due - now - 6);
      else port2.postMessage(0);
      return;
    }
    running = false;
    const calls = waiting;
    waiting = new Map();
    for (const f of calls.values()) f(now);
    // A cap out of this computer's reach leaves the browser no time to show what is drawn, and
    // frames come in fits: hold what it can do evenly, with some time to spare.
    cost += (performance.now() - now - cost) * 0.05;
    const period = Math.max(1000 / (globalThis.lurchFps || 60), cost * 1.08);
    due = Math.max(due + period, now + period - 2);
  };
  port1.onmessage = turn;
  window.requestAnimationFrame = f => {
    waiting.set(++next, f);
    if (!running) {
      running = true;
      // Out of sight, the browser's pace: next to nothing.
      if (document.hidden) own(turn); else port2.postMessage(0);
    }
    return next;
  };
  window.cancelAnimationFrame = id => { waiting.delete(id); };
}

async function main() {
  const how = await drawing();
  if (!how) return said('This browser offers neither WebGPU nor WebGL2, and the game draws on the graphics card. Try an up to date Chrome, Edge or Firefox.');
  globalThis.lurchKeys = await labels();
  const game = await import(`./${how}/lurch-game.js`);
  const bytes = await fetch(`./${how}/lurch-game_bg.wasm`);
  if (!bytes.ok) return said(`The game could not be loaded (${bytes.status}).`);
  const module = await WebAssembly.compileStreaming(bytes);
  said(`Ready. Render backend: ${how === 'webgpu' ? 'WebGPU' : 'WebGL2'}.`);
  const locks = !!navigator.keyboard?.lock;
  $('keys').textContent = locks
    ? 'Fullscreen is safer: Ctrl + W and the like stay in the game. In a window, they are the browser\'s.'
    : 'This browser keeps Ctrl + W and the like for itself: if you crouch with Ctrl, bind crouch to another key in the settings.';
  const start = async full => {
    $('full').disabled = $('here').disabled = true;
    if (full) {
      await document.documentElement.requestFullscreen().catch(() => {});
      await navigator.keyboard?.lock?.().catch(() => {});
    }
    $('front').hidden = true;
    addEventListener('beforeunload', e => e.preventDefault());
    addEventListener('contextmenu', e => e.preventDefault());
    $('lurch').focus();
    if (asked.get('pace') !== 'screen') pace();
    // The game never returns: it leaves by throwing.
    await game.default({ module_or_path: module }).catch(e => { if (!`${e}`.includes('Using exceptions for control flow')) throw e; });
  };
  $('full').onclick = () => start(true);
  $('here').onclick = () => start(false);
  $('full').disabled = $('here').disabled = false;
  if (asked.has('now')) start(false);
}

main().catch(e => { console.error(e); $('front').hidden = false; said(`Something went wrong: ${e}`); });
