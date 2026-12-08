// Butterfly V4 models listed in `models.json` (claude-472): the route name, which entries the
// runtime lists, what it refuses and why, and one load and reply through the Butterfly worker.
//
// The worker is a stand-in that speaks the messages of `web/studio/assets/js/butterfly_v4_worker.js`;
// the engine itself is checked by `web/studio/verify_butterfly_v4_parity.mjs`.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chatModelRoute, isUorR4ButterflyV4Model, normalizeUorR4ModelName } from '../shell/chat-model-route.mjs';
import * as uorR4 from '../shell/uor-r4-runtime.mjs';

const CKPT_SHA = '5df4db0582f3cffd7e547365e4a3ba19faddfe5e36512336b85ce8df91edec4b';
const TOK_SHA = 'a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377';
const SIZE = 16;
const MIRROR = 'http://127.0.0.1:9/bfy/';
const PINNED = {
  id: 'butterfly-v4-t1',
  kind: 'butterfly-v4',
  format: 'UORBFY04',
  label: 'Test Butterfly',
  artifact_file: 't1.uorbfy04',
  tokenizer_file: 'tokenizer.json',
  artifact_sha256: CKPT_SHA,
  tokenizer_sha256: TOK_SHA,
  size_bytes: SIZE,
};
// codex-4411's admission entry: an id, a kind and the format, no pins.
const PINLESS = { id: 'butterfly-v4-4411', kind: 'native-checkpoint', format: 'UORBFY04' };
const PUBLIC = { ...PINNED, id: 'butterfly-v4-pub', artifact_url: 'https://example.invalid/t1.uorbfy04', tokenizer_url: 'https://example.invalid/tokenizer.json' };
const TWICE = { ...PINNED, id: 'butterfly-v4-twice' };

let catalog = { schema: 'uor-r4.studio-models/1', models: [] };
const fetched = [];
globalThis.fetch = async (input) => {
  const url = String(input);
  fetched.push(url);
  if (url.endsWith('/models.json')) return new Response(JSON.stringify(catalog), { status: 200 });
  if (url === `${MIRROR}t1.uorbfy04`) return new Response(new Uint8Array(SIZE), { status: 200 });
  if (url === `${MIRROR}tokenizer.json`) return new Response('{}', { status: 200 });
  return new Response('', { status: 404 });
};

class StandInWorker {
  static posted = [];
  constructor(url) {
    this.url = String(url);
    this.listeners = { message: [], error: [] };
  }
  addEventListener(type, fn) {
    this.listeners[type].push(fn);
  }
  terminate() {}
  postMessage(message) {
    StandInWorker.posted.push({ url: this.url, message });
    queueMicrotask(() => this.answer(message));
  }
  emit(data) {
    for (const fn of this.listeners.message) fn({ data });
  }
  answer({ action, id, payload }) {
    if (action === 'load_model') {
      this.pins = { c: payload.checkpointSha256, t: payload.tokenizerSha256 };
      this.emit({ action: 'model_loaded', id, capabilities: { engine: 'uor-r4-integer/wasm', schema: 'uor-r4.butterfly-v4-chat/1', can_reply: true, checkpoint_sha256: this.pins.c, tokenizer_sha256: this.pins.t } });
    } else if (action === 'generate' && payload.messages.at(-1).content === 'until stopped') {
      this.emit({ action: 'stream_token', id, fullText: ' o', tokensEmitted: 1 });
      this.running = id;
    } else if (action === 'stop') {
      this.emit({ action: 'stopped', id });
      assert.equal(payload.targetId, this.running);
      this.emit({ action: 'generate_complete', id: this.running, promptIds: [0], ids: [7], stop: 'cancelled', bytes: new Uint8Array(0), fullText: ' o', tokenCount: 1, durationSec: 0.001, tps: 1, checkpointSha256: this.pins.c, tokenizerSha256: this.pins.t });
    } else if (action === 'generate') {
      const bytes = new TextEncoder().encode(' ok');
      this.emit({ action: 'generate_complete', id, promptIds: [0, 5, 6], ids: [7], stop: 'eos', bytes, fullText: ' ok', tokenCount: 1, durationSec: 0.001, tps: 4000, checkpointSha256: this.pins.c, tokenizerSha256: this.pins.t });
    } else {
      this.emit({ action: `${action}_error`, id, error: 'unexpected' });
    }
  }
}
globalThis.Worker = StandInWorker;

async function withCatalog(models, mirror, fn) {
  catalog = { schema: 'uor-r4.studio-models/1', models };
  globalThis.__UOR_BUTTERFLY_MIRROR__ = mirror ?? undefined;
  await uorR4.getCatalog({ refresh: true });
  return fn();
}

test('the route accepts any butterfly-v4-<name> id and still refuses a malformed one', () => {
  assert.equal(normalizeUorR4ModelName('butterfly-v4-4411'), 'uor-r4:butterfly-v4-4411');
  assert.equal(normalizeUorR4ModelName('uor-r4:butterfly-v4-c0'), 'uor-r4:butterfly-v4-c0');
  assert.ok(isUorR4ButterflyV4Model('uor-r4:butterfly-v4-t1'));
  assert.ok(!isUorR4ButterflyV4Model('uor-r4:qwen3-0.6b'));
  assert.equal(normalizeUorR4ModelName('butterfly-v4-'), null);
  assert.equal(normalizeUorR4ModelName('butterfly-v4-Bad'), null);
  assert.equal(chatModelRoute({ provider: 'uor-r4', name: 'butterfly-v4-t1' }).model, 'uor-r4:butterfly-v4-t1');
});

test('a pinless UORBFY04 entry is not listed and is refused by the fields it lacks, not as an unknown id', async () => {
  await withCatalog([PINLESS], MIRROR, async () => {
    const listed = (await uorR4.getCatalog()).models.map((m) => m.id);
    assert.ok(!listed.includes(PINLESS.id));
    await assert.rejects(
      uorR4.ensureModelLoaded(`uor-r4:${PINLESS.id}`),
      /^Error: UOR-R4 catalog entry "butterfly-v4-4411" \(UORBFY04\) cannot be served: missing or invalid artifact_sha256, tokenizer_sha256, size_bytes, artifact_file, tokenizer_file$/,
    );
  });
});

test('an id listed twice is refused rather than guessed', async () => {
  await withCatalog([TWICE, TWICE], MIRROR, async () => {
    await assert.rejects(uorR4.ensureModelLoaded(`uor-r4:${TWICE.id}`), /lists the id "butterfly-v4-twice" 2 times/);
  });
});

test('a pinned entry is listed only with a source, loads its files from the mirror under its pins, and replies through the Butterfly worker', async () => {
  await withCatalog([PINNED], undefined, async () => {
    assert.ok(!(await uorR4.getCatalog()).models.some((m) => m.id === PINNED.id), 'listed with no mirror and no public address');
  });
  await withCatalog([PINNED], MIRROR, async () => {
    const listed = (await uorR4.getCatalog()).models.find((m) => m.id === PINNED.id);
    assert.equal(listed?.format, 'UORBFY04');
    assert.equal(listed?.apiName, 'uor-r4:butterfly-v4-t1');
    fetched.length = 0;
    StandInWorker.posted.length = 0;
    const loaded = await uorR4.ensureModelLoaded(`uor-r4:${PINNED.id}`);
    assert.equal(loaded.sha256, CKPT_SHA);
    assert.deepEqual(fetched, [`${MIRROR}tokenizer.json`, `${MIRROR}t1.uorbfy04`]);
    const load = StandInWorker.posted.find((p) => p.message.action === 'load_model');
    assert.match(load.url, /\/uor\/js\/butterfly_v4_worker\.js$/);
    assert.equal(load.message.payload.checkpointSha256, CKPT_SHA);
    assert.equal(load.message.payload.tokenizerSha256, TOK_SHA);
    const reply = await uorR4.generate({ modelId: `uor-r4:${PINNED.id}`, prompt: 'hi', messages: [] });
    assert.equal(reply.fullText, ' ok');
    assert.equal(reply.stopReason, 'eos');
    assert.equal(reply.weightsMatched, true);
    assert.deepEqual(StandInWorker.posted.at(-1).message.payload, { messages: [{ role: 'user', content: 'hi' }], cap: 48 });
  });
});

test('aborting a Butterfly reply stops the worker, rejects as AbortError, and leaves the model usable', async () => {
  await withCatalog([PINNED], MIRROR, async () => {
    const modelId = `uor-r4:${PINNED.id}`;
    await uorR4.ensureModelLoaded(modelId);
    StandInWorker.posted.length = 0;
    const abort = new AbortController();
    const seen = [];
    await assert.rejects(
      uorR4.generate({ modelId, prompt: 'until stopped', messages: [], signal: abort.signal, onToken: (t) => { seen.push(t.fullText); abort.abort(); } }),
      { name: 'AbortError' },
    );
    assert.deepEqual(seen, [' o']);
    const [generate, stop] = StandInWorker.posted.map((p) => p.message);
    assert.equal(generate.payload.stream, true);
    assert.deepEqual([stop.action, stop.payload.targetId], ['stop', generate.id]);
    // Already aborted: nothing is asked of the worker.
    StandInWorker.posted.length = 0;
    await assert.rejects(uorR4.generate({ modelId, prompt: 'hi', messages: [], signal: abort.signal }), { name: 'AbortError' });
    assert.equal(StandInWorker.posted.length, 0);
    // A finished reply leaves no listener that would stop a later one.
    const later = new AbortController();
    assert.equal((await uorR4.generate({ modelId, prompt: 'hi', messages: [], signal: later.signal })).fullText, ' ok');
    later.abort();
    assert.deepEqual(StandInWorker.posted.map((p) => p.message.action), ['generate']);
  });
});

test('when one file fails to arrive the other download is given up', async () => {
  const realFetch = globalThis.fetch;
  let given = false;
  globalThis.fetch = async (input, init) => {
    if (String(input) === `${MIRROR}tokenizer.json`) return new Response('', { status: 404 });
    if (String(input) === `${MIRROR}t1.uorbfy04`) {
      return new Promise((_, reject) => init.signal.addEventListener('abort', () => { given = true; reject(init.signal.reason); }));
    }
    return realFetch(input, init);
  };
  try {
    await withCatalog([{ ...PINNED, id: 'butterfly-v4-t2' }], MIRROR, () =>
      assert.rejects(uorR4.ensureModelLoaded('uor-r4:butterfly-v4-t2'), /HTTP 404/));
    assert.equal(given, true);
  } finally {
    globalThis.fetch = realFetch;
  }
});

test('a public address is not read without consent', async () => {
  await withCatalog([PUBLIC], undefined, async () => {
    assert.ok((await uorR4.getCatalog()).models.some((m) => m.id === PUBLIC.id));
    fetched.length = 0;
    await assert.rejects(
      uorR4.ensureModelLoaded(`uor-r4:${PUBLIC.id}`, { allowOffOriginHydration: false }),
      (err) => err.code === 'ConsentRequiredForWeightDownload',
    );
    // Unlike V13 and the reader, an omitted flag is not consent.
    await assert.rejects(uorR4.ensureModelLoaded(`uor-r4:${PUBLIC.id}`), (err) => err.code === 'ConsentRequiredForWeightDownload');
    assert.ok(!fetched.some((u) => u.startsWith('https://example.invalid/')));
  });
});

test('a Butterfly-named id in another format is neither listed nor loaded on the V13 path', async () => {
  const MISFILED = { id: 'butterfly-v4-v13', format: 'UORR4V13', container_sha256: CKPT_SHA, packs: [] };
  await withCatalog([MISFILED], MIRROR, async () => {
    assert.ok(!(await uorR4.getCatalog()).models.some((m) => m.id === MISFILED.id));
    StandInWorker.posted.length = 0;
    await assert.rejects(uorR4.ensureModelLoaded(`uor-r4:${MISFILED.id}`), /has a Butterfly V4 id but is not UORBFY04/);
    assert.equal(StandInWorker.posted.length, 0, 'a worker was asked to load it');
  });
});

test('a catalog model read from its public address is kept and read from this browser the next time', async () => {
  const kept = new Map();
  const cache = {
    match: async (key) => (kept.has(key) ? new Response(kept.get(key)) : undefined),
    put: async (key, response) => { kept.set(key, await response.blob()); },
    keys: async () => [],
  };
  const real = globalThis.fetch;
  const saved = Object.getOwnPropertyDescriptor(globalThis, 'caches');
  Object.defineProperty(globalThis, 'caches', { configurable: true, value: { open: async () => cache } });
  globalThis.fetch = async (input) => {
    const url = String(input);
    if (!url.startsWith('https://example.invalid/')) return real(input);
    fetched.push(url);
    return new Response(url.endsWith('.json') ? '{}' : new Uint8Array(SIZE));
  };
  try {
    // `t1` from the mirror takes this model's place between the two loads.
    const load = () => withCatalog([PUBLIC], undefined, () => uorR4.ensureModelLoaded(`uor-r4:${PUBLIC.id}`, { allowOffOriginHydration: true }));
    const replace = () => withCatalog([PINNED], MIRROR, () => uorR4.ensureModelLoaded(`uor-r4:${PINNED.id}`));
    await replace();
    assert.equal((await load()).cached, false);
    for (let turn = 0; turn < 200 && kept.size < 2; turn += 1) await new Promise((next) => setTimeout(next, 5));
    assert.deepEqual([...kept.keys()].sort(), [CKPT_SHA, TOK_SHA].map((sha) => `https://model-files.invalid/butterfly-v4-pub/${sha}`).sort());
    await replace();
    assert.equal(kept.size, 2, 'a mirror file was kept');
    fetched.length = 0;
    assert.equal((await load()).cacheBackend, 'browser');
    assert.ok(!fetched.some((url) => url.startsWith('https://example.invalid/')));
  } finally {
    globalThis.fetch = real;
    if (saved) Object.defineProperty(globalThis, 'caches', saved);
    else delete globalThis.caches;
  }
});
