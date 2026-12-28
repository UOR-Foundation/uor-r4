// The native question reader as a Studio model: its route name, where the runtime reads it from,
// what the runtime refuses, and how one reply is passed between the chat loop and the reader's
// worker.
//
// The worker here is a stand-in that speaks the real worker's messages; the engine itself is
// checked by `web/studio/verify_reader_parity.mjs` and `web/studio/reader_parity.html`. The
// listed tokenizer file is not in the repository, so the loads that must get past the tokenizer
// check use a SHA-256 stand-in that gives the listed hash for this file's own tokenizer bytes;
// the refusal of a wrong tokenizer runs on the real WebCrypto digest.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  ALLOWED_UOR_R4_MODELS,
  UOR_R4_READER_MODEL,
  chatModelRoute,
  isUorR4ReaderModel,
  normalizeUorR4ModelName,
} from '../shell/chat-model-route.mjs';
import { newTokenTrace, runUorR4AgentTurn } from '../shell/r4-agent-loop.mjs';
import { activityView, exportTokenTrace, tokenTotal } from '../vendor/prism/hologram.token-trace.mjs';
import * as uorR4 from '../shell/uor-r4-runtime.mjs';

const READER = 'uor-r4:m2-question-reader';
const ARTIFACT_SHA = '604fcd03da9aa400a28756037e11fc5dce7bc95400ccac5c68a733c8d1a7e4dd';
const READER_SHA = '44574adb84fd0c4cd30e8c182cf0f835b5d0348618b6b248b23c2c5742972c3c';
const PARENT_SHA = '04652a3de8e966a23539b04fbd77c7d9872d9f13a541fcb224d48e766e2c147d';
const TOKENIZER_SHA = 'a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377';
const ARTIFACT_BYTES = 122111038;
const MIRROR = 'http://127.0.0.1:9/reader/';
// The reader's public address: one Hugging Face repository, named by a full commit hash.
const PUBLIC_ORIGIN = 'https://huggingface.co';
const PUBLIC_FILE = /^https:\/\/huggingface\.co\/caseyallard\/uor-r4-m2-question-reader\/resolve\/([0-9a-f]{40})\/([a-z0-9.-]+)$/;
const TOKENIZER_TEXT = JSON.stringify({ schema: 'uor-r4.studio-tokenizer/1', mode: 'byte-bpe' });

const hexBytes = (hex) => Uint8Array.from(hex.match(/../g), (pair) => Number.parseInt(pair, 16));

// The messages of `web/studio/assets/js/uor_model_worker.js` that the runtime uses.
class StandInWorker {
  static made = [];
  static posted = [];
  static capabilities = null;
  // A test sets this to step in on the next message; where it returns true the stand-in answers
  // nothing.
  static onPost = null;
  constructor(url, options) {
    this.url = String(url);
    this.options = options;
    this.listeners = { message: [], error: [] };
    this.terminated = false;
    StandInWorker.made.push(this);
  }
  addEventListener(type, fn) {
    this.listeners[type].push(fn);
  }
  terminate() {
    this.terminated = true;
  }
  postMessage(message) {
    StandInWorker.posted.push(message);
    if (StandInWorker.onPost?.(this, message)) return;
    queueMicrotask(() => this.answer(message));
  }
  // What a real worker's `message` and `error` events hand the page.
  deliver(data) {
    for (const fn of this.listeners.message) fn({ data });
  }
  raiseError(message) {
    for (const fn of this.listeners.error) fn({ message });
  }
  answer({ action, id, payload }) {
    const send = (data) => this.deliver({ id, ...data });
    if (action === 'load_model') {
      if (payload.expectedSha256 !== ARTIFACT_SHA) {
        send({ action: 'operation_error', error: 'refusing to load' });
        return;
      }
      send({ action: 'model_loaded', capabilities: StandInWorker.capabilities });
      return;
    }
    if (action === 'generate') {
      const last = payload.messages.at(-1).content;
      const asked = last.endsWith('?');
      // Two partial texts, as a reply streams; the runtime reports the finished reply once.
      send({ action: 'stream_token', fullText: asked ? ' Your job' : '' });
      send({ action: 'stream_token', fullText: asked ? ' Your job is azure orchard.' : '' });
      send({
        action: 'generate_complete',
        fullText: asked ? ' Your job is azure orchard.' : '',
        tokenIds: asked ? [11, 12, 13, 2] : [],
        promptTokenIds: [1, 5, 6, 7],
        tokenCount: asked ? 4 : 0,
        durationSec: 0.002,
        tps: 2000,
        stoppedBy: asked ? 'eos' : 'no-question',
        formHeld: asked,
        fallbackText: asked ? null : ' You live in hurt dangerous agreed.',
        questionReaderSha256: READER_SHA,
        artifactSha256: ARTIFACT_SHA,
      });
      return;
    }
    send({ action: 'operation_error', error: `Unknown worker action: ${action}` });
  }
}

const goodCapabilities = () => ({
  schema: 'uor-r4.lut-discrete-question-reader/1',
  can_reply: true,
  sha256_verified: true,
  question_reader: { sha256: READER_SHA },
  parent_sha256: PARENT_SHA,
  tokenizer_label: 'stack-bound byte-bpe tokenizer (vocab 4096, stack sha256 04652a3de8e9…)',
  shape: { vocab: 4096 },
});

// A body of `size` zero bytes, sent as 1 MiB pieces.
function zeroBody(size) {
  const piece = new Uint8Array(1 << 20);
  let left = size;
  return new Response(
    new ReadableStream({
      pull(controller) {
        if (left <= 0) {
          controller.close();
          return;
        }
        const take = Math.min(left, piece.byteLength);
        controller.enqueue(piece.subarray(0, take));
        left -= take;
      },
    }),
  );
}

// Installs the browser globals the runtime reads, and puts back what was there. `location` is the
// page's own address where a test needs one; Node has none, so every mirror is then judged by
// loopback alone.
async function withBrowser({ mirror = MIRROR, tokenizerText = TOKENIZER_TEXT, artifactBytes = ARTIFACT_BYTES, listedTokenizer = true, location = null }, run) {
  const saved = {
    fetch: globalThis.fetch,
    Worker: globalThis.Worker,
    mirror: globalThis.__UOR_READER_MIRROR__,
    crypto: Object.getOwnPropertyDescriptor(globalThis, 'crypto'),
    location: Object.getOwnPropertyDescriptor(globalThis, 'location'),
  };
  const fetched = [];
  const realSubtle = globalThis.crypto.subtle;
  const tokenizerBytes = new TextEncoder().encode(tokenizerText);
  globalThis.fetch = async (input) => {
    const url = String(input);
    fetched.push(url);
    if (url.endsWith('/tokenizer-seed-1.json')) return new Response(tokenizerBytes);
    if (url.endsWith('/m2-question-reader.d11')) return zeroBody(artifactBytes);
    return new Response('', { status: 404 });
  };
  globalThis.Worker = StandInWorker;
  if (mirror === null) delete globalThis.__UOR_READER_MIRROR__;
  else globalThis.__UOR_READER_MIRROR__ = mirror;
  if (listedTokenizer) {
    Object.defineProperty(globalThis, 'crypto', {
      configurable: true,
      value: {
        subtle: {
          digest: async (name, bytes) =>
            bytes.byteLength === tokenizerBytes.byteLength
              ? hexBytes(TOKENIZER_SHA).buffer
              : realSubtle.digest(name, bytes),
        },
      },
    });
  }
  if (location) Object.defineProperty(globalThis, 'location', { configurable: true, writable: true, value: location });
  StandInWorker.capabilities = goodCapabilities();
  StandInWorker.onPost = null;
  // Every test starts with no reader loaded, whatever ran before it: a Qwen3 load, refused here
  // for want of consent, lets the reader go.
  await uorR4.ensureModelLoaded('uor-r4:qwen3-0.6b', { allowOffOriginHydration: false }).catch(() => {});
  fetched.length = 0;
  StandInWorker.posted.length = 0;
  try {
    return await run({ fetched });
  } finally {
    StandInWorker.onPost = null;
    if (saved.location) Object.defineProperty(globalThis, 'location', saved.location);
    else delete globalThis.location;
    globalThis.fetch = saved.fetch;
    if (saved.Worker === undefined) delete globalThis.Worker;
    else globalThis.Worker = saved.Worker;
    if (saved.mirror === undefined) delete globalThis.__UOR_READER_MIRROR__;
    else globalThis.__UOR_READER_MIRROR__ = saved.mirror;
    Object.defineProperty(globalThis, 'crypto', saved.crypto);
  }
}

test('the route accepts the reader by both names and still refuses the removed M1 seed model', () => {
  assert.equal(UOR_R4_READER_MODEL, READER);
  assert.equal(normalizeUorR4ModelName('m2-question-reader'), READER);
  assert.equal(normalizeUorR4ModelName(READER), READER);
  assert.ok(ALLOWED_UOR_R4_MODELS.has(READER));
  assert.ok(isUorR4ReaderModel(READER));
  assert.ok(isUorR4ReaderModel('m2-question-reader'));
  assert.ok(!isUorR4ReaderModel('uor-r4:qwen3-0.6b'));
  assert.ok(!isUorR4ReaderModel(''));
  assert.deepEqual(chatModelRoute({ provider: 'uor-r4', name: READER }, null), { provider: 'uor-r4', model: READER, paid: false });
  assert.equal(normalizeUorR4ModelName('uor-r4:qwen3-0.6b'), 'uor-r4:qwen3-0.6b');
  assert.throws(() => chatModelRoute({ provider: 'uor-r4', name: 'm1-discrete-trunk-seed-1' }, null), { code: 'invalidChatModelSelection' });
});

test('the catalog lists the reader with both public addresses pinned to one repository revision', async () => {
  await withBrowser({ mirror: null }, async ({ fetched }) => {
    const catalog = await uorR4.getCatalog({ refresh: true });
    const entry = catalog.models.find((m) => m.apiName === READER);
    assert.ok(entry, 'not listed although its artifact has a public address');
    assert.equal(entry.kind, 'question-reader');
    // Not the default: nothing of the reader is fetched until it is asked for.
    assert.equal(entry.primary, false);
    assert.equal(entry.artifact_sha256, ARTIFACT_SHA);
    assert.equal(entry.reader_sha256, READER_SHA);
    assert.equal(entry.parent_sha256, PARENT_SHA);
    assert.equal(entry.tokenizer_sha256, TOKENIZER_SHA);
    assert.equal(entry.size_bytes, ARTIFACT_BYTES);
    // A branch name in place of the revision would let a later commit change the bytes fetched.
    const artifact = PUBLIC_FILE.exec(entry.artifact_url);
    const tokenizer = PUBLIC_FILE.exec(entry.tokenizer_url);
    assert.equal(artifact?.[2], 'm2-question-reader.d11', String(entry.artifact_url));
    assert.equal(tokenizer?.[2], 'tokenizer-seed-1.json', String(entry.tokenizer_url));
    assert.equal(artifact[1], tokenizer[1], 'the two addresses name different revisions');
    assert.equal(entry.loaded, false);
    assert.ok(!fetched.some((url) => url.startsWith(PUBLIC_ORIGIN)), 'listing the reader fetched from its public address');
    // The two Qwen3 entries are still there and still first.
    assert.deepEqual(catalog.models.slice(0, 2).map((m) => m.apiName), ['uor-r4:qwen3-0.6b', 'uor-r4:qwen3-1.7b']);
  });
});

test('a mirror on this origin or on loopback is read in place of the public address, and a mirror elsewhere is never read', async () => {
  const loadedFrom = async () => {
    await uorR4.ensureModelLoaded(READER);
    return uorR4.getStatus().hydrationProvenance;
  };
  await withBrowser({ mirror: MIRROR }, async ({ fetched }) => {
    const from = await loadedFrom();
    assert.equal(from.mirrorBaseUrl, MIRROR);
    assert.equal(from.sameOriginOrLoopback, true);
    assert.ok(!fetched.some((url) => url.startsWith(PUBLIC_ORIGIN)), 'the public address was read although a loopback mirror is set');
  });
  await withBrowser({ mirror: 'https://models.example.com/reader/' }, async ({ fetched }) => {
    const from = await loadedFrom();
    assert.equal(from.mirrorBaseUrl, null);
    assert.equal(from.sourceOrigin, PUBLIC_ORIGIN);
    assert.ok(!fetched.some((url) => url.includes('models.example.com')), 'a mirror on another origin was read');
  });
  // A page on a public origin: a mirror on the page's own origin is read, by name or by a path
  // relative to the page, and a mirror on any other public origin is not.
  const page = { origin: 'https://studio.example', href: 'https://studio.example/studio/index.html', search: '' };
  await withBrowser({ mirror: 'https://studio.example/reader/', location: page }, async () => {
    assert.equal((await loadedFrom()).mirrorBaseUrl, 'https://studio.example/reader/');
  });
  await withBrowser({ mirror: 'reader-files/', location: page }, async () => {
    assert.equal((await loadedFrom()).mirrorBaseUrl, 'https://studio.example/studio/reader-files/');
  });
  await withBrowser({ mirror: 'https://other.example/reader/', location: page }, async ({ fetched }) => {
    const from = await loadedFrom();
    assert.equal(from.mirrorBaseUrl, null);
    assert.equal(from.sourceOrigin, PUBLIC_ORIGIN);
    assert.ok(!fetched.some((url) => url.includes('other.example')), 'a mirror on a public origin that is not the page\'s was read');
  });
});

test('asked for without consent, the public download is refused by name before a byte is fetched', async () => {
  await withBrowser({ mirror: null }, async ({ fetched }) => {
    // Where this run has a consent store, an earlier load must not have left consent in it.
    uorR4.setOffOriginConsent(PUBLIC_ORIGIN, false);
    await assert.rejects(
      () => uorR4.ensureModelLoaded(READER, { allowOffOriginHydration: false }),
      (err) => {
        assert.equal(err.code, 'ConsentRequiredForWeightDownload');
        assert.equal(err.origin, PUBLIC_ORIGIN);
        assert.equal(err.sizeBytes, ARTIFACT_BYTES);
        assert.equal(PUBLIC_FILE.exec(err.manifestUrl)?.[2], 'm2-question-reader.d11');
        return true;
      },
    );
    assert.equal(uorR4.getStatus().loadedModelId, null);
    assert.equal(uorR4.getHydrationState().phase, 'error');
    assert.equal(StandInWorker.posted.length, 0);
    assert.ok(!fetched.some((url) => url.startsWith(PUBLIC_ORIGIN)), 'a file was fetched before consent');
    assert.ok(!fetched.some((url) => url.includes('qwen')), 'a Qwen3 file was fetched in its place');
  });
});

test('with no mirror the reader loads from its public address: the tokenizer, then the artifact, and nothing else from there', async () => {
  await withBrowser({ mirror: null }, async ({ fetched }) => {
    const loaded = await uorR4.ensureModelLoaded(READER);
    assert.equal(loaded.modelId, READER);
    assert.equal(loaded.sha256, ARTIFACT_SHA);
    const entry = (await uorR4.getCatalog()).models.find((m) => m.apiName === READER);
    assert.deepEqual(fetched.filter((url) => url.startsWith(PUBLIC_ORIGIN)), [entry.tokenizer_url, entry.artifact_url]);
    const from = uorR4.getStatus().hydrationProvenance;
    assert.equal(from.manifestUrl, entry.artifact_url);
    assert.equal(from.mirrorBaseUrl, null);
    assert.equal(from.sourceOrigin, PUBLIC_ORIGIN);
    assert.equal(from.sameOriginOrLoopback, false);
    assert.equal(from.containerSha256, ARTIFACT_SHA);
    assert.equal(from.sha256Verified, true);
    assert.equal(entry.loaded, true);
  });
});

test('a tokenizer file that is not the listed one is refused before the artifact is fetched', async () => {
  await withBrowser({ listedTokenizer: false }, async ({ fetched }) => {
    await assert.rejects(() => uorR4.ensureModelLoaded(READER), /tokenizer file is not the listed one/);
    assert.deepEqual(fetched.filter((url) => url.startsWith(MIRROR)), [`${MIRROR}tokenizer-seed-1.json`]);
    assert.equal(uorR4.getStatus().loadedModelId, null);
    assert.equal(uorR4.getHydrationState().phase, 'error');
  });
});

test('an artifact of the wrong length is refused before it reaches the engine', async () => {
  await withBrowser({ artifactBytes: 4096 }, async () => {
    await assert.rejects(() => uorR4.ensureModelLoaded(READER), /read 4096 bytes of the listed 122111038/);
    assert.equal(StandInWorker.posted.length, 0);
  });
  await withBrowser({ artifactBytes: ARTIFACT_BYTES + 1 }, async () => {
    await assert.rejects(() => uorR4.ensureModelLoaded(READER), /is longer than the listed 122111038 bytes/);
    assert.equal(StandInWorker.posted.length, 0);
  });
});

test('an engine that reports another reader, parent or tokenizer, or an unverified artifact, is refused and its worker stopped', async () => {
  for (const change of [
    (caps) => { caps.question_reader.sha256 = PARENT_SHA; },
    (caps) => { caps.parent_sha256 = READER_SHA; },
    (caps) => { caps.can_reply = false; },
    // The worker's own verdict on the artifact hash is the only one the page has.
    (caps) => { caps.sha256_verified = false; },
    (caps) => { caps.tokenizer_label = 'byte-mod stand-in, bound to stack sha256 04652a3de8e9… (vocab 4096)'; },
    // The right words in another order are not the bound tokenizer's label.
    (caps) => { caps.tokenizer_label = 'byte-bpe stack-bound tokenizer (vocab 4096, stack sha256 04652a3de8e9…)'; },
  ]) {
    await withBrowser({}, async () => {
      change(StandInWorker.capabilities);
      await assert.rejects(() => uorR4.ensureModelLoaded(READER), /not the listed reader, parent and tokenizer/);
      assert.equal(uorR4.getStatus().loadedModelId, null);
      // The refused worker holds the artifact's 122 MB; it is not left running.
      assert.equal(StandInWorker.made.at(-1).terminated, true, 'the refused worker was left running');
    });
  }
});

test('a reader worker that raises an error is stopped and the next request starts a fresh one', async () => {
  await withBrowser({}, async ({ fetched }) => {
    await uorR4.ensureModelLoaded(READER);
    const first = StandInWorker.made.at(-1);
    // The worker dies on the next message instead of answering it.
    StandInWorker.onPost = (worker) => {
      StandInWorker.onPost = null;
      queueMicrotask(() => worker.raiseError('out of memory'));
      return true;
    };
    await assert.rejects(() => uorR4.generate({ modelId: READER, prompt: 'What is my current job?', messages: [] }), /out of memory/);
    assert.equal(first.terminated, true, 'the dead worker was kept');
    assert.equal(uorR4.getStatus().loadedModelId, null, 'the reader is still reported as loaded');

    // The next request is not handed to the dead worker: a fresh one reads the artifact again.
    fetched.length = 0;
    const reply = await uorR4.generate({ modelId: READER, prompt: 'What is my current job?', messages: [] });
    assert.equal(reply.fullText, ' Your job is azure orchard.');
    const second = StandInWorker.made.at(-1);
    assert.notEqual(second, first);
    assert.equal(second.terminated, false);
    assert.deepEqual(fetched.filter((url) => url.startsWith(MIRROR)), [`${MIRROR}tokenizer-seed-1.json`, `${MIRROR}m2-question-reader.d11`]);
  });
});

test('a late message from a stopped reader worker settles nothing', async () => {
  await withBrowser({}, async () => {
    await uorR4.ensureModelLoaded(READER);
    const first = StandInWorker.made.at(-1);
    await uorR4.ensureModelLoaded('uor-r4:qwen3-0.6b', { allowOffOriginHydration: false }).catch(() => {});
    assert.equal(first.terminated, true);
    // The stopped worker is owed nothing: its message is dropped without an error.
    assert.doesNotThrow(() => first.deliver({ id: 'reader-0', action: 'generate_complete' }));

    await uorR4.ensureModelLoaded(READER);
    const second = StandInWorker.made.at(-1);
    assert.notEqual(second, first);
    // The fresh worker owes one reply; the stopped worker's message under the same id is not it.
    let held = null;
    StandInWorker.onPost = (worker, message) => {
      if (message.action !== 'generate') return false;
      StandInWorker.onPost = null;
      held = { worker, message };
      return true;
    };
    const reply = uorR4.generate({ modelId: READER, prompt: 'What is my current job?', messages: [] });
    for (let turn = 0; turn < 100 && !held; turn += 1) await new Promise((next) => setImmediate(next));
    assert.ok(held, 'the request never reached the worker');
    assert.equal(held.worker, second);
    first.deliver({ id: held.message.id, action: 'generate_complete', fullText: ' stale', tokenIds: [9], promptTokenIds: [1], tokenCount: 1, durationSec: 0.001, tps: 1000, stoppedBy: 'length', formHeld: true, fallbackText: null, questionReaderSha256: READER_SHA, artifactSha256: ARTIFACT_SHA });
    second.answer(held.message);
    assert.equal((await reply).fullText, ' Your job is azure orchard.');
  });
});

test('a reader load cancelled while the worker was loading is not kept', async () => {
  await withBrowser({}, async () => {
    const cancel = new AbortController();
    // The worker cannot be interrupted: it still answers the load it was sent.
    StandInWorker.onPost = (worker, message) => {
      if (message.action !== 'load_model') return false;
      StandInWorker.onPost = null;
      cancel.abort();
      return false;
    };
    await assert.rejects(() => uorR4.ensureModelLoaded(READER, { signal: cancel.signal }), { name: 'AbortError' });
    assert.equal(uorR4.getStatus().loadedModelId, null);
    assert.equal(StandInWorker.made.at(-1).terminated, true, 'the cancelled load left its worker running');
  });
});

test('the reader loads from the mirror and answers through its own worker', async () => {
  await withBrowser({}, async ({ fetched }) => {
    const loaded = await uorR4.ensureModelLoaded(READER);
    assert.equal(loaded.modelId, READER);
    assert.equal(loaded.sha256, ARTIFACT_SHA);
    assert.equal(loaded.bytes, ARTIFACT_BYTES);
    assert.deepEqual(fetched.filter((url) => url.startsWith(MIRROR)), [`${MIRROR}tokenizer-seed-1.json`, `${MIRROR}m2-question-reader.d11`]);

    const worker = StandInWorker.made.at(-1);
    assert.ok(worker.url.endsWith('/shell/uor/js/uor_model_worker.js'), worker.url);
    assert.deepEqual(worker.options, { type: 'module' });
    const load = StandInWorker.posted.find((m) => m.action === 'load_model');
    assert.equal(load.payload.expectedSha256, ARTIFACT_SHA);
    assert.equal(load.payload.bytes.byteLength, ARTIFACT_BYTES);
    assert.equal(load.payload.tokenizerArtifact.schema, 'uor-r4.studio-tokenizer/1');

    const status = uorR4.getStatus();
    assert.equal(status.loadedModelId, READER);
    assert.equal(status.engine, 'uor-r4-integer/wasm');
    assert.equal(status.weightsMatched, true);
    assert.equal(status.capabilities.question_reader_sha256, READER_SHA);
    assert.equal(status.hydrationProvenance.sameOriginOrLoopback, true);
    assert.equal(status.hydrationProvenance.containerSha256, ARTIFACT_SHA);
    assert.equal(uorR4.getHydrationState().phase, 'ready');
    assert.equal((await uorR4.getCatalog()).models.find((m) => m.apiName === READER).loaded, true);

    // A second request for the loaded reader fetches nothing more.
    const before = fetched.length;
    await uorR4.ensureModelLoaded(READER);
    assert.equal(fetched.length, before);

    const history = [
      { role: 'user', content: 'My current job is azure orchard.' },
      { role: 'assistant', content: '(No question recognised in this turn.)' },
      { role: 'system', content: 'not a chat turn' },
    ];
    const seen = [];
    const asked = await uorR4.generate({
      modelId: READER,
      prompt: 'What is my current job?',
      messages: history,
      maxNewTokens: 768,
      onToken: (token) => seen.push(token),
    });
    assert.equal(asked.fullText, ' Your job is azure orchard.');
    assert.equal(asked.tokenCount, 4);
    assert.equal(asked.stopReason, 'eos');
    assert.equal(asked.formHeld, true);
    assert.equal(asked.fallbackText, null);
    assert.equal(asked.weightsMatched, true);
    assert.equal(asked.tokensPerSec, 2000);
    assert.deepEqual(seen, [{ fullText: ' Your job is azure orchard.', tokensEmitted: 4, ids: [11, 12, 13, 2], chunk: ' Your job is azure orchard.' }]);
    // No float-operation or matmul count is claimed for the reader.
    assert.ok(!('float_ops' in asked) && !('dense_matmul_ops' in asked));

    const sent = StandInWorker.posted.filter((m) => m.action === 'generate').at(-1).payload;
    assert.deepEqual(sent.messages, [
      { role: 'user', content: 'My current job is azure orchard.' },
      { role: 'assistant', content: '(No question recognised in this turn.)' },
      { role: 'user', content: 'What is my current job?' },
    ]);
    assert.deepEqual(sent.options, { max_new_tokens: 48 });
    assert.equal(sent.tokenIds, undefined);

    // A turn the reader reads no question in: the page shows a notice, not the engine's
    // unasked continuation, and the continuation is still handed back.
    const told = await uorR4.generate({ modelId: READER, prompt: 'I currently live in violet hillside.', messages: [] });
    assert.match(told.fullText, /^\(No question recognised in this turn\./);
    assert.equal(told.stopReason, 'no-question');
    assert.equal(told.tokenCount, 0);
    assert.equal(told.formHeld, false);
    assert.equal(told.fallbackText, ' You live in hurt dangerous agreed.');

    assert.deepEqual(await uorR4.prewarmIfCached({ modelId: READER }), { ok: false, skipped: 'not_applicable', cached: false });
    assert.equal(StandInWorker.posted.filter((m) => m.action === 'generate').length, 2);
  });
});

test('a reply from another artifact is reported as a weights mismatch', async () => {
  await withBrowser({}, async () => {
    await uorR4.ensureModelLoaded(READER);
    const worker = StandInWorker.made.at(-1);
    const answer = worker.answer.bind(worker);
    worker.answer = (message) => {
      if (message.action !== 'generate') return answer(message);
      for (const fn of worker.listeners.message) {
        fn({ data: { id: message.id, action: 'generate_complete', fullText: ' x', tokenIds: [3], promptTokenIds: [1], tokenCount: 1, durationSec: 0.001, tps: 1000, stoppedBy: 'length', formHeld: true, fallbackText: null, questionReaderSha256: READER_SHA, artifactSha256: PARENT_SHA } });
      }
    };
    const reply = await uorR4.generate({ modelId: READER, prompt: 'What is my current job?', messages: [] });
    assert.equal(reply.weightsMatched, false);
  });
});

test('loading a Qwen3 model after the reader stops the reader worker', async () => {
  await withBrowser({}, async () => {
    await uorR4.ensureModelLoaded(READER);
    const worker = StandInWorker.made.at(-1);
    assert.equal(worker.terminated, false);
    // With no consent and no cache the Qwen3 load itself is refused; the reader is already let go.
    await assert.rejects(
      () => uorR4.ensureModelLoaded('uor-r4:qwen3-0.6b', { allowOffOriginHydration: false }),
      (err) => err?.code === 'ConsentRequiredForWeightDownload',
    );
    assert.equal(worker.terminated, true);
    assert.equal(uorR4.getStatus().loadedModelId, null);
  });
});

test('the chat loop gives the reader the user sentence alone, with no grounding, system prompt or tool round', async () => {
  const requests = [];
  const shown = [];
  const runtime = {
    generate: async (request) => {
      requests.push(request);
      return { fullText: ' <tool_call>{"name":"workspace_list","arguments":{}}</tool_call>', weightsMatched: true };
    },
  };
  const result = await runUorR4AgentTurn({
    chatId: 'c1',
    modelId: READER,
    messages: [{ role: 'user', content: 'My current job is azure orchard.' }],
    userPrompt: '  What is my current job?  ',
    groundingContext: 'STANDARDS: a long grounding block',
    chatMode: 'chat',
    maxNewTokens: 1024,
    uorR4Runtime: runtime,
    mvmHost: {},
    tools: {},
    onText: async (text) => {
      shown.push(text);
    },
  });
  assert.equal(requests.length, 1, 'the reader was asked for a tool round');
  assert.equal(requests[0].prompt, 'What is my current job?');
  assert.equal(requests[0].systemPrompt, '');
  assert.equal(requests[0].maxNewTokens, 48);
  assert.equal(requests[0].stopSequences, undefined);
  assert.deepEqual(requests[0].messages, [{ role: 'user', content: 'My current job is azure orchard.' }]);
  assert.equal(result.toolExecutions, 0);
  assert.equal(shown.at(-1), '<tool_call>{"name":"workspace_list","arguments":{}}</tool_call>');

  // A Qwen3 turn keeps its grounding text.
  const qwen = [];
  await runUorR4AgentTurn({
    chatId: 'c2',
    modelId: 'uor-r4:qwen3-0.6b',
    messages: [],
    userPrompt: 'hello',
    groundingContext: 'STANDARDS: a long grounding block',
    chatMode: 'chat',
    uorR4Runtime: { generate: async (request) => (qwen.push(request), { fullText: 'hi', weightsMatched: true }) },
    mvmHost: {},
    tools: {},
    onText: async () => {},
  });
  assert.equal(qwen[0].prompt, 'hello\n\nSTANDARDS: a long grounding block');
});

test('the token trace records what the worker reported, and exports no content unless asked', async () => {
  const trace = newTokenTrace({ modelId: 'uor-r4:butterfly-v4-c0', artifactSha256: ARTIFACT_SHA });
  const calls = [
    [{ fullText: '', tokensEmitted: 1, ids: [7], chunk: '' }, { fullText: 'sec ret', tokensEmitted: 3, ids: [8, 9], chunk: 'sec ret' }],
    // V13 sends text and a running count, and no ids.
    [{ fullText: 'x', tokensEmitted: 2, chunk: 'x' }],
  ];
  const tool = '<tool_call>{"name":"workspace_list","arguments":{}}</tool_call>';
  await runUorR4AgentTurn({
    chatId: 'c3',
    modelId: 'uor-r4:qwen3-0.6b',
    messages: [],
    userPrompt: 'list my files',
    chatMode: 'build',
    uorR4Runtime: {
      generate: async ({ onToken }) => {
        const events = calls.shift();
        events.forEach((event) => onToken(event));
        onToken({ fullText: events.at(-1).fullText, tokensEmitted: events.at(-1).tokensEmitted });
        return { fullText: calls.length ? tool : 'done', stopReason: calls.length ? 'tool' : 'eos', prefixReusedTokens: 20, weightsMatched: true };
      },
    },
    mvmHost: {},
    tools: { workspace_list: async () => ({ ok: true }) },
    trace,
    onText: async () => {},
  });
  assert.deepEqual(trace.events.map(({ round, count, ids, text }) => [round, count, ids, text]), [
    [0, 1, [7], ''],
    [0, 2, [8, 9], 'sec ret'],
    [1, 2, null, 'x'],
  ]);
  assert.equal(trace.stopReason, 'eos');
  assert.equal(tokenTotal(trace), 5);
  assert.equal(trace.prefixReusedTokens, 40);

  const plain = exportTokenTrace(trace);
  assert.deepEqual([plain.includesContent, plain.tokenCount, plain.artifactSha256, plain.prefixReusedTokens], [false, 5, ARTIFACT_SHA, 40]);
  for (const event of plain.events) assert.deepEqual(Object.keys(event), ['round', 'count', 'atMs']);
  assert.doesNotMatch(JSON.stringify(plain), /sec ret/);
  assert.deepEqual(exportTokenTrace(trace, { includeContent: true }).events[1].ids, [8, 9]);
  assert.notEqual(newTokenTrace({ modelId: 'a' }).id, newTokenTrace({ modelId: 'a' }).id);

  // The repair turn of a Build reply goes into the same trace, after the rounds and times of the first.
  // Its engine reports no cache, so the count stays what the first turn reported.
  const before = trace.events.at(-1).atMs;
  await runUorR4AgentTurn({
    chatId: 'c3-repair',
    modelId: 'uor-r4:butterfly-v4-c0',
    messages: [],
    userPrompt: 'fix it',
    chatMode: 'build',
    uorR4Runtime: {
      generate: async ({ onToken }) => {
        onToken({ fullText: 'y', tokensEmitted: 1, ids: [5], chunk: 'y' });
        return { fullText: 'y', stopReason: 'cap', weightsMatched: true };
      },
    },
    mvmHost: {},
    tools: {},
    trace,
    onText: async () => {},
  });
  assert.deepEqual([trace.events.at(-1).round, trace.prefixReusedTokens, trace.stopReason], [2, 40, 'cap']);
  assert.ok(trace.events.at(-1).atMs >= before);
});

test('the activity view places each event on its three recorded values', () => {
  const events = [{ atMs: 100, count: 1 }, { atMs: 200, count: 3 }];
  const flat = activityView({ events }, 0);
  assert.deepEqual(flat.max, { atMs: 200, tokens: 4, count: 3 });
  assert.deepEqual(flat.points.map((p) => p.at), [[0.5, 0.25], [1, 1]]);
  // At full depth an event lies back along the third axis by its share of the largest event.
  const deep = activityView({ events }, 1);
  assert.deepEqual(deep.points[1].at, [1, 1]);
  const share = (p) => (p.at[0] - p.base[0]) / deep.axes.count[0];
  assert.ok(Math.abs(share(deep.points[0]) - 1 / 3) < 1e-9 && Math.abs(share(deep.points[1]) - 1) < 1e-9);
  assert.deepEqual(activityView({ events: [{ atMs: 0, count: 1 }] }, 0).points[0].at, [0, 1]);
});

// Cache Storage, as far as the runtime uses it.
function fakeCaches() {
  const kept = new Map();
  const cache = {
    match: async (key) => (kept.has(key) ? new Response(kept.get(key)) : undefined),
    put: async (key, response) => { kept.set(key, await response.blob()); },
    delete: async (key) => kept.delete(key),
    keys: async () => [...kept.keys()].map((url) => ({ url })),
  };
  return { kept, open: async () => cache };
}

async function withCaches(caches, run) {
  const saved = Object.getOwnPropertyDescriptor(globalThis, 'caches');
  Object.defineProperty(globalThis, 'caches', { configurable: true, value: caches });
  try {
    return await run();
  } finally {
    if (saved) Object.defineProperty(globalThis, 'caches', saved);
    else delete globalThis.caches;
  }
}

// Another model takes the reader's place, so the next request loads it again.
const unloadReader = () => uorR4.ensureModelLoaded('uor-r4:qwen3-0.6b', { allowOffOriginHydration: false }).catch(() => {});
const publicFiles = (fetched) => fetched.filter((url) => url.startsWith(PUBLIC_ORIGIN)).map((url) => PUBLIC_FILE.exec(url)[2]);
const BOTH = ['tokenizer-seed-1.json', 'm2-question-reader.d11'];
const KEPT = [TOKENIZER_SHA, ARTIFACT_SHA].map((sha) => `https://model-files.invalid/m2-question-reader/${sha}`);

// The files are kept after the load returns.
async function keptFiles(caches, count) {
  for (let turn = 0; turn < 500 && caches.kept.size !== count; turn += 1) await new Promise((next) => setTimeout(next, 5));
  return [...caches.kept.keys()];
}

test('a downloaded reader is kept, and the next load fetches nothing', async () => {
  const caches = fakeCaches();
  const stale = 'https://model-files.invalid/m2-question-reader/earlier';
  const other = 'https://model-files.invalid/butterfly-v4-x/mine';
  caches.kept.set(stale, new Blob([]));
  caches.kept.set(other, new Blob([]));
  await withCaches(caches, () => withBrowser({ mirror: null }, async ({ fetched }) => {
    const first = await uorR4.ensureModelLoaded(READER);
    assert.deepEqual([first.cached, first.cacheBackend], [false, 'network']);
    assert.deepEqual(publicFiles(fetched), BOTH);
    assert.deepEqual((await keptFiles(caches, 3)).sort(), [other, ...KEPT].sort(), 'an earlier version goes, another model stays');
    await unloadReader();
    fetched.length = 0;
    StandInWorker.posted.length = 0;
    const second = await uorR4.ensureModelLoaded(READER);
    assert.deepEqual([second.cached, second.cacheBackend], [true, 'browser']);
    assert.deepEqual(publicFiles(fetched), []);
    // The worker still gets the pin to hold the kept bytes to.
    const load = StandInWorker.posted.find((m) => m.action === 'load_model');
    assert.deepEqual([load.payload.expectedSha256, load.payload.bytes.byteLength], [ARTIFACT_SHA, ARTIFACT_BYTES]);
  }));
});

test('kept files the engine refuses are fetched again once and replaced', async () => {
  const caches = fakeCaches();
  for (const [key, bytes] of [[KEPT[0], new TextEncoder().encode(TOKENIZER_TEXT)], [KEPT[1], new Uint8Array(ARTIFACT_BYTES)]]) {
    caches.kept.set(key, new Blob([bytes]));
  }
  const damaged = caches.kept.get(KEPT[1]);
  await withCaches(caches, () => withBrowser({ mirror: null }, async ({ fetched }) => {
    StandInWorker.onPost = (worker, { action, id }) => {
      if (action !== 'load_model') return false;
      StandInWorker.onPost = null;
      queueMicrotask(() => worker.deliver({ id, action: 'operation_error', error: 'sha256 does not match' }));
      return true;
    };
    const loaded = await uorR4.ensureModelLoaded(READER);
    assert.equal(loaded.cached, false);
    assert.deepEqual(publicFiles(fetched), BOTH);
    for (let turn = 0; turn < 500 && caches.kept.get(KEPT[1]) === damaged; turn += 1) await new Promise((next) => setTimeout(next, 5));
    assert.notEqual(caches.kept.get(KEPT[1]), damaged);

    // Refused again after the fetch, the load fails; it does not go round.
    await unloadReader();
    fetched.length = 0;
    StandInWorker.capabilities.sha256_verified = false;
    await assert.rejects(() => uorR4.ensureModelLoaded(READER), /not the listed reader, parent and tokenizer/);
    assert.deepEqual(publicFiles(fetched), BOTH);
  }));
});

test('a refused download and a mirror\'s files are not kept, and a browser that refuses storage still loads', async () => {
  const caches = fakeCaches();
  const settle = () => new Promise((next) => setTimeout(next, 50));
  await withCaches(caches, async () => {
    await withBrowser({ mirror: null }, async () => {
      StandInWorker.capabilities.sha256_verified = false;
      await assert.rejects(() => uorR4.ensureModelLoaded(READER));
      await settle();
    });
    await withBrowser({}, async () => {
      await uorR4.ensureModelLoaded(READER);
      await settle();
    });
  });
  assert.equal(caches.kept.size, 0);
  const refuse = { open: async () => { throw new Error('storage is refused'); } };
  await withCaches(refuse, () => withBrowser({ mirror: null }, async ({ fetched }) => {
    assert.equal((await uorR4.ensureModelLoaded(READER)).cached, false);
    assert.deepEqual(publicFiles(fetched), BOTH);
  }));
});
