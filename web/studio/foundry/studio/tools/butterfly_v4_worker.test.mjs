// `web/studio/assets/js/butterfly_v4_worker.js` itself, over a stand-in engine: streaming, stop, a
// reply replaced by another, release and reload during a reply, and which engine build is started.
//
// The stand-in keeps the rule of `ChatModel` that matters here: one stream per model, and a step
// with no stream is an error. The real engine is checked by `verify_butterfly_v4_parity.mjs`.
import assert from 'node:assert/strict';
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const jsDir = resolve(dirname(fileURLToPath(import.meta.url)), '../../../assets/js');
const roots = [];
after(() => roots.forEach((dir) => rmSync(dir, { recursive: true, force: true })));

const engine = (name) => `
export const build = ${JSON.stringify(name)};
let stream = null, loaded = null, next = 0;
const need = (h) => { if (loaded === null || h !== loaded) throw new Error('no Butterfly V4 model at handle ' + h); };
export default async () => { globalThis.__startedBuild = build; };
export const loadButterflyV4 = () => { stream = null; loaded = next++; return loaded; };
export const releaseButterflyV4 = (h) => { need(h); loaded = null; stream = null; };
export const replyButterflyV4 = (h) => { need(h); return JSON.stringify({ prompt_ids: [1], ids: [98], bytes: [98], stop: 'eos' }); };
export const startButterflyV4 = (h, json, cap) => { need(h); stream = { n: 0, cap }; return JSON.stringify({ prompt_ids: [1] }); };
export const stepButterflyV4Batch = (h, steps) => {
  need(h);
  if (!stream) throw new Error('no active Butterfly V4 streaming reply');
  if (globalThis.__failAt && stream.n >= globalThis.__failAt) throw new Error('step failed');
  if (globalThis.__promptSteps > 0) {
    globalThis.__promptSteps -= steps;
    return JSON.stringify({ ids: [], bytes: [], done: false, stop: null });
  }
  const k = Math.min(steps, stream.cap - stream.n);
  stream.n += k;
  const done = stream.n >= stream.cap;
  if (done) stream = null;
  return JSON.stringify({ ids: Array(k).fill(97), bytes: globalThis.__noBytes ? [] : Array(k).fill(97), done, stop: done ? 'cap' : null });
};
export const cancelButterflyV4 = (h) => { need(h); stream = null; };
export const streaming = () => stream !== null;
`;

async function startWorker() {
  const root = mkdtempSync(join(tmpdir(), 'bfy4-worker-'));
  roots.push(root);
  mkdirSync(join(root, 'assets/js'), { recursive: true });
  mkdirSync(join(root, 'pkg'));
  writeFileSync(join(root, 'package.json'), '{"type":"module"}');
  for (const file of ['butterfly_v4_worker.js', 'uor_engine_kernel.js']) copyFileSync(join(jsDir, file), join(root, 'assets/js', file));
  for (const name of ['uor_r4_integer', 'uor_r4_integer_scalar']) writeFileSync(join(root, `pkg/${name}.js`), engine(name));
  const posted = [];
  let waiting = [];
  let receive;
  globalThis.__failAt = 0;
  globalThis.__promptSteps = 0;
  globalThis.__noBytes = false;
  globalThis.self = {
    addEventListener: (_type, fn) => { receive = fn; },
    postMessage: (message) => {
      posted.push(message);
      waiting = waiting.filter((w) => !w(message));
    },
  };
  const wait = (match) => new Promise((done, fail) => {
    const timer = setTimeout(() => fail(new Error(`no such message; posted ${JSON.stringify(posted)}`)), 3000);
    const check = (m) => match(m) && (clearTimeout(timer), done(m), true);
    if (!posted.some(check)) waiting.push(check);
  });
  await import(pathToFileURL(join(root, 'assets/js/butterfly_v4_worker.js')).href);
  const send = (action, id, payload = {}) => receive({ data: { action, id, payload } });
  const load = (id) => {
    send('load_model', id, { checkpoint: new Uint8Array(1), tokenizer: new Uint8Array(1) });
    return wait((m) => m.id === id);
  };
  return {
    load,
    send,
    stub: (name = 'uor_r4_integer') => import(pathToFileURL(join(root, `pkg/${name}.js`)).href),
    stream: (id, cap = 4000) => send('generate', id, { messages: [], cap, stream: true }),
    posted,
    token: (id) => wait((m) => m.id === id && m.action === 'stream_token'),
    end: (id) => wait((m) => m.id === id && m.action !== 'stream_token'),
  };
}

test('a streamed reply emits its tokens and completes', async () => {
  const w = await startWorker();
  await w.load('L');
  w.stream('A', 10);
  const end = await w.end('A');
  assert.deepEqual([end.action, end.stop, end.tokenCount, end.fullText], ['generate_complete', 'cap', 10, 'a'.repeat(10)]);
});

test('the token events carry every id of the reply, also ids that decode to no bytes', async () => {
  const w = await startWorker();
  await w.load('L');
  for (const noBytes of [false, true]) {
    globalThis.__noBytes = noBytes;
    const id = `A${noBytes}`;
    w.stream(id, 10);
    const end = await w.end(id);
    const events = w.posted.filter((m) => m.id === id && m.action === 'stream_token');
    assert.deepEqual(events.flatMap((m) => m.ids), end.ids);
    assert.equal(events.at(-1).tokensEmitted, 10);
  }
});

// Browsers hold a nested timer for at least 4 ms, so a timer between batches halves the decode rate.
test('a streamed reply sets no timer between batches', async () => {
  const w = await startWorker();
  await w.load('L');
  const end = w.end('A');
  const real = globalThis.setTimeout;
  let timers = 0;
  globalThis.setTimeout = (...args) => { timers += 1; return real(...args); };
  try {
    w.stream('A', 40);
    assert.equal((await end).tokenCount, 40);
  } finally {
    globalThis.setTimeout = real;
  }
  assert.equal(timers, 0);
});

test('stop ends the named reply, keeps what it had, and the next reply runs', async () => {
  const w = await startWorker();
  await w.load('L');
  w.stream('A');
  await w.token('A');
  w.send('stop', 'S0', { targetId: 'another' });
  await w.end('S0');
  assert.equal((await w.stub()).streaming(), true, 'a stop for another reply must not end this one');
  w.send('stop', 'S', { targetId: 'A' });
  const end = await w.end('A');
  assert.deepEqual([end.action, end.stop], ['generate_complete', 'cancelled']);
  assert.ok(end.tokenCount > 0 && end.tokenCount < 4000);
  assert.equal((await w.stub()).streaming(), false);
  w.stream('B', 12);
  assert.equal((await w.end('B')).tokenCount, 12);
});

// The engine feeds the prompt inside the batches, so a stop is read before the first token.
test('stop during a long prompt ends the reply before any token', async () => {
  const w = await startWorker();
  await w.load('L');
  globalThis.__promptSteps = 1e9;
  w.stream('A');
  await new Promise((done) => setTimeout(done, 5));
  w.send('stop', 'S', { targetId: 'A' });
  const end = await w.end('A');
  assert.deepEqual([end.action, end.stop, end.tokenCount, end.fullText], ['generate_complete', 'cancelled', 0, '']);
  globalThis.__promptSteps = 20;
  w.stream('B', 12);
  assert.equal((await w.end('B')).tokenCount, 12);
});

test('a reply that replaces another is not ended by the first one’s cleanup', async () => {
  const w = await startWorker();
  await w.load('L');
  w.stream('A');
  await w.token('A');
  w.stream('B', 60);
  const [a, b] = await Promise.all([w.end('A'), w.end('B')]);
  assert.deepEqual([a.action, a.stop], ['generate_complete', 'cancelled']);
  assert.deepEqual([b.action, b.stop, b.tokenCount], ['generate_complete', 'cap', 60], b.error);
});

test('an unstreamed reply replaces a streamed one', async () => {
  const w = await startWorker();
  await w.load('L');
  w.stream('A');
  await w.token('A');
  w.send('generate', 'B', { messages: [], cap: 4 });
  assert.equal((await w.end('B')).fullText, 'b');
  assert.equal((await w.end('A')).stop, 'cancelled');
});

test('release or reload during a reply ends it as cancelled, not as an error', async () => {
  const w = await startWorker();
  await w.load('L');
  w.stream('A');
  await w.token('A');
  w.send('release', 'R');
  assert.equal((await w.end('R')).action, 'released');
  const a = await w.end('A');
  assert.deepEqual([a.action, a.stop], ['generate_complete', 'cancelled'], a.error);
  await w.load('L2');
  w.stream('B');
  await w.token('B');
  assert.equal((await w.load('L3')).action, 'model_loaded');
  const b = await w.end('B');
  assert.deepEqual([b.action, b.stop], ['generate_complete', 'cancelled'], b.error);
});

test('a step that fails reports the error and leaves no stream behind', async () => {
  const w = await startWorker();
  await w.load('L');
  globalThis.__failAt = 8;
  w.stream('A');
  const a = await w.end('A');
  assert.deepEqual([a.action, a.error], ['generate_error', 'step failed']);
  assert.equal((await w.stub()).streaming(), false);
  globalThis.__failAt = 0;
  w.stream('B', 8);
  assert.equal((await w.end('B')).action, 'generate_complete');
});

test('the SIMD128 build starts where it is supported and the scalar build where it is not', async () => {
  const real = WebAssembly.validate;
  try {
    for (const [validate, build] of [
      [real, 'uor_r4_integer'],
      [() => false, 'uor_r4_integer_scalar'],
      [() => { throw new Error('disabled'); }, 'uor_r4_integer_scalar'],
    ]) {
      WebAssembly.validate = validate;
      const w = await startWorker();
      assert.equal((await w.load('L')).action, 'model_loaded');
      assert.equal(globalThis.__startedBuild, build);
    }
  } finally {
    WebAssembly.validate = real;
  }
});
