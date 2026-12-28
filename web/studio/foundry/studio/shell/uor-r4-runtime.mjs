// Real in-browser UOR-R4 runtime bridge:
// - Built-in models: `uor-r4:qwen3-0.6b` (default) & `uor-r4:qwen3-1.7b` (`UORR4V13` pure-integer via `./uor-v13-worker.mjs`)
// - Native model: `uor-r4:m2-question-reader`, the M2 question reader carried in the M1 seed-1
//   artifact, answered by the uor-r4-integer engine through `./uor/js/uor_model_worker.js`. Its
//   two files are read from their public address or from a local mirror (see `readerSource`).
// - Zero M1 dummy/seed models and zero weight-file upload controls.

const OPFS_V13_DIR = 'uor-r4-v13-packs';
const IDB_STORE = 'blobs';
const IDB_V13_NAME = 'uor-r4-v13-cache';
const DEFAULT_MODEL_SHORT = 'qwen3-0.6b';

const BASE = new URL('./', import.meta.url);

const FALLBACK_V13_MODEL = Object.freeze({
  id: 'qwen3-0.6b',
  kind: 'stitch-packs',
  primary: true,
  label: 'UOR-R4 Qwen3-0.6B',
  format: 'UORR4V13',
  manifest_url:
    'https://raw.githubusercontent.com/Casey-allard/lexlean-r4/081cb4f9cdf0e4e9dd1a160fa014615cb81db10e/manifest.json',
  stitch_manifest_url:
    'https://raw.githubusercontent.com/Casey-allard/lexlean-r4/081cb4f9cdf0e4e9dd1a160fa014615cb81db10e/manifest.stitch.json',
  manifest_sha256: '6bc863c2eb5a5a1e79f280eedcb3a90caa806c5fba0c708861f176b18b4a2d8e',
  stitch_manifest_sha256: 'fd29db5b1fbc3aa13c8a7803599ec2f143218a09140d4e771086d03bd608bc4d',
  container_sha256: '617ea77fd9c3d15285e351bd4f094cc0845cf5bc038e042a3fb5aadf0e406bda',
  size_bytes: 429484190,
  pack_count: 9,
  piece_count: 410,
  last_pack: 'pack_08.pack',
  context_window: 2048,
  note: 'Pure-integer UORR4V13 Qwen3-0.6B (410 pieces, 9 Stitch 2-of-3 parity packs). Cached locally in OPFS/IndexedDB.',
});

const FALLBACK_V13_17B_MODEL = Object.freeze({
  id: 'qwen3-1.7b',
  kind: 'stitch-packs',
  primary: false,
  label: 'UOR-R4 Qwen3-1.7B',
  format: 'UORR4V13',
  manifest_url:
    'https://raw.githubusercontent.com/Casey-allard/lexlean-r4/b35a6dcce1c527d91402a07dfa9ebd0928ee28f7/manifest.json',
  stitch_manifest_url:
    'https://raw.githubusercontent.com/Casey-allard/lexlean-r4/b35a6dcce1c527d91402a07dfa9ebd0928ee28f7/manifest.stitch.json',
  manifest_sha256: 'ac10aca3d9259786d483028d73acbfda5363ecadb45471a7e4604bb62970b195',
  stitch_manifest_sha256: 'dca8eacb0d8115e83405a70e2e5361d63ec37c3e200a4c761835ee89fc5b2d3b',
  container_sha256: '2c362d73046851ff69dfa7e1de197d4f0fee14031e9e53e29bf278c41b6bc8bf',
  size_bytes: 1140250782,
  pack_count: 23,
  piece_count: 1088,
  last_pack: 'pack_22.pack',
  context_window: 2048,
  note: 'Pure-integer UORR4V13 Qwen3-1.7B (1,088 pieces, 23 Stitch 2-of-3 parity packs). Streamed from OPFS/IndexedDB.',
});

const BUNDLED_FALLBACK_CATALOG = Object.freeze({
  schema: 'uor-r4.studio-models/1',
  models: [FALLBACK_V13_MODEL, FALLBACK_V13_17B_MODEL],
});

// The native question reader. Its artifact is the M1 seed-1 model with the M2 reader file in
// front of it; the engine checks both SHA-256 bindings in the header when it loads. The reader
// was trained on conversations of two told turns and one asked turn, and was scored on those
// (`m2-reply512`): outside that shape its replies are not measured.
//
// The two files are public in the Hugging Face repository `caseyallard/uor-r4-m2-question-reader`,
// released on the owner's word on 30 November 2026 (unit `claude-452`). Both addresses name one
// commit of that repository, never a branch, so a later commit there cannot change the bytes
// fetched; the load checks each file's SHA-256 as well. A same-origin or loopback mirror, where
// one is set, is read in place of them (`readerSource`).
const READER_PUBLIC_BASE =
  'https://huggingface.co/caseyallard/uor-r4-m2-question-reader/resolve/ebe9540694a3297fb8a21de410d5b31925b21f05/';
const NATIVE_READER_MODEL = Object.freeze({
  id: 'm2-question-reader',
  kind: 'question-reader',
  primary: false,
  label: 'UOR-R4 M2 question reader (native)',
  format: 'UORLUT01',
  artifact_schema: 'uor-r4.lut-discrete-question-reader/1',
  artifact_url: `${READER_PUBLIC_BASE}m2-question-reader.d11`,
  tokenizer_url: `${READER_PUBLIC_BASE}tokenizer-seed-1.json`,
  artifact_file: 'm2-question-reader.d11',
  tokenizer_file: 'tokenizer-seed-1.json',
  artifact_sha256: '604fcd03da9aa400a28756037e11fc5dce7bc95400ccac5c68a733c8d1a7e4dd',
  reader_sha256: '44574adb84fd0c4cd30e8c182cf0f835b5d0348618b6b248b23c2c5742972c3c',
  parent_sha256: '04652a3de8e966a23539b04fbd77c7d9872d9f13a541fcb224d48e766e2c147d',
  tokenizer_sha256: 'a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377',
  size_bytes: 122111038,
  reply_limit: 48,
  note:
    'Native UOR-R4 integer model, no transformer: answers one question about facts told in earlier turns (tell it two facts, then ask about one). After a statement it may say nothing or answer a question nobody asked.',
});
const READER_NO_QUESTION_NOTE = '(No question recognised in this turn. It stays in the chat as context for a later question.)';

// The trained Butterfly V4 model `c0` of unit `claude-454` (arm without the look-back table),
// served by the same Rust reply as `uor-chat --butterfly-v4` through `./uor/js/butterfly_v4_worker.js`
// (unit `claude-460`). Its two files are on no public host: the entry is listed only where a
// same-origin or loopback mirror holds them (`butterflyV4Source`).
const NATIVE_BUTTERFLY_V4_MODEL = Object.freeze({
  id: 'butterfly-v4-c0',
  kind: 'butterfly-v4',
  primary: false,
  label: 'UOR-R4 Butterfly V4 c0 (native, trained 30 Nov)',
  format: 'UORBFY04',
  artifact_schema: 'uor-r4.butterfly-v4-chat/1',
  artifact_file: 'v4k_d1024_l6_h8sk16_lookback0.uorbfy04',
  tokenizer_file: 'tokenizer.json',
  artifact_sha256: '2167738513deb29b499f84ea00197b7c5153a1d6efa09e69c2594f48540a6b5a',
  tokenizer_sha256: 'a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377',
  size_bytes: 21734468,
  reply_limit: 48,
  note:
    'Native UOR-R4 integer model, no transformer (Butterfly V4, D=1024, 6 layers, trained 30 Nov in unit claude-454). Gives short stock replies that usually end by themselves; it answered 0 of 256 questions about facts told earlier in the chat. It reads the whole conversation, its own earlier replies included.',
});

// Catalog-listed Butterfly V4 models (unit `claude-472`). A `models.json` entry with
// `format: 'UORBFY04'` is served by the same worker and engine as `c0` when it names the pins the
// engine binds (`artifact_sha256`, `tokenizer_sha256`), the byte size, and the two file names
// (`artifact_file`, `tokenizer_file`). Its files are read from the Butterfly mirror
// (`butterflyV4Source`) or, where the entry gives both, from `artifact_url` and `tokenizer_url`
// behind the off-origin consent. Its id starts with `butterfly-v4-`, so the chat route knows the
// engine from the name alone. An entry that lacks any of these is refused with the field it lacks.
const BUTTERFLY_V4_FORMAT = 'UORBFY04';
const BUTTERFLY_V4_ID = /^butterfly-v4-[a-z0-9][a-z0-9._-]{0,47}$/;
// The engine's own limits (`crates/uor-r4-integer/src/butterfly_v4_chat.rs`).
const BUTTERFLY_V4_MAX_ARTIFACT_BYTES = 128 * 1024 * 1024;
const BUTTERFLY_V4_MAX_REPLY = 1024;
const SHA256_HEX = /^[0-9a-f]{64}$/;
const PLAIN_FILE_NAME = /^[A-Za-z0-9][A-Za-z0-9_-]*(\.[A-Za-z0-9_-]+)*$/;

function isHttpUrl(raw) {
  if (typeof raw !== 'string' || !raw) return false;
  try {
    return ['http:', 'https:'].includes(new URL(raw, globalThis.location?.href || 'http://127.0.0.1/').protocol);
  } catch {
    return false;
  }
}

// `{ entry }` for a servable catalog entry, `{ error }` naming what it lacks otherwise.
function butterflyV4CatalogEntry(raw) {
  const id = raw?.id;
  const lacks = [];
  if (typeof id !== 'string' || !BUTTERFLY_V4_ID.test(id) || id === NATIVE_BUTTERFLY_V4_MODEL.id) lacks.push('id');
  for (const f of ['artifact_sha256', 'tokenizer_sha256']) {
    if (typeof raw?.[f] !== 'string' || !SHA256_HEX.test(raw[f])) lacks.push(f);
  }
  if (!Number.isSafeInteger(raw?.size_bytes) || raw.size_bytes <= 0 || raw.size_bytes > BUTTERFLY_V4_MAX_ARTIFACT_BYTES) {
    lacks.push('size_bytes');
  }
  for (const f of ['artifact_file', 'tokenizer_file']) {
    if (typeof raw?.[f] !== 'string' || raw[f].length > 128 || !PLAIN_FILE_NAME.test(raw[f])) lacks.push(f);
  }
  const urlsGiven = raw?.artifact_url != null || raw?.tokenizer_url != null;
  if (urlsGiven && !(isHttpUrl(raw.artifact_url) && isHttpUrl(raw.tokenizer_url))) lacks.push('artifact_url and tokenizer_url');
  const limit = raw?.reply_limit ?? 48;
  if (!Number.isInteger(limit) || limit < 1 || limit > BUTTERFLY_V4_MAX_REPLY) lacks.push('reply_limit');
  if (lacks.length) {
    return {
      error: `UOR-R4 catalog entry ${JSON.stringify(id ?? null)} (${BUTTERFLY_V4_FORMAT}) cannot be served: missing or invalid ${lacks.join(', ')}`,
    };
  }
  return {
    entry: Object.freeze({
      id,
      kind: 'butterfly-v4',
      primary: false,
      label: typeof raw.label === 'string' && raw.label.trim() ? raw.label : `UOR-R4 ${id}`,
      format: BUTTERFLY_V4_FORMAT,
      artifact_schema: 'uor-r4.butterfly-v4-chat/1',
      artifact_file: raw.artifact_file,
      tokenizer_file: raw.tokenizer_file,
      ...(urlsGiven ? { artifact_url: raw.artifact_url, tokenizer_url: raw.tokenizer_url } : {}),
      artifact_sha256: raw.artifact_sha256,
      tokenizer_sha256: raw.tokenizer_sha256,
      size_bytes: raw.size_bytes,
      reply_limit: limit,
      note: typeof raw.note === 'string' ? raw.note : '',
    }),
  };
}

let v13Worker = null;
let readerWorker = null;
let butterflyV4Worker = null;
// The Butterfly V4 entry the worker holds (built-in or catalog), while it holds one.
let loadedButterflyV4Entry = null;
let catalogCache = null;
let loadedModelId = null;
let loadedCapabilities = null;
let loadedHydrationProvenance = null;
let defaultSpeculative = true;
let opfsStatus = 'untested';
let cachedWasmCapabilities = null;
let pendingOp = Promise.resolve();

// Minimal 64-byte valid pure-integer WASM SIMD128 module (`v128.const 0` x2 + `i32x4.dot_i16x8_s`).
const WASM_INT_SIMD128_PROBE = new Uint8Array([
  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
  0x01, 0x04, 0x01, 0x60, 0x00, 0x00,
  0x03, 0x02, 0x01, 0x00,
  0x0a, 0x2c, 0x01, 0x2a, 0x00,
  0xfd, 0x0c, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0xfd, 0x0c, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0xfd, 0xba, 0x01,
  0x1a, 0x0b,
]);

/** Probe browser support for pure-integer WASM SIMD128 and shared typed primitives. */
export function detectWasmCapabilities(opts) {
  const useDefaultCache = opts === undefined;
  if (useDefaultCache && cachedWasmCapabilities) {
    return cachedWasmCapabilities;
  }
  const optObj = opts && typeof opts === 'object' ? opts : null;
  const scope = optObj && optObj.globalScope !== undefined ? optObj.globalScope : globalThis;
  const wasmApi = optObj && 'webAssembly' in optObj ? optObj.webAssembly : scope?.WebAssembly;
  const wasmSupported = Boolean(
    wasmApi && typeof wasmApi.validate === 'function' && typeof wasmApi.instantiate === 'function',
  );
  let simd128IntegerSupported = false;
  if (wasmSupported) {
    try {
      simd128IntegerSupported = wasmApi.validate(WASM_INT_SIMD128_PROBE.slice()) === true;
    } catch {
      simd128IntegerSupported = false;
    }
  }
  const caps = Object.freeze({
    wasmSupported,
    simd128IntegerSupported,
    bigInt64ArraySupported: typeof scope?.BigInt64Array === 'function',
    sharedArrayBufferSupported: typeof scope?.SharedArrayBuffer === 'function',
    atomicsSupported: Boolean(scope?.Atomics && typeof scope.Atomics.wait === 'function'),
    crossOriginIsolated: Boolean(scope?.crossOriginIsolated),
    // The locked V13 engine, which has no SIMD build.
    activeIntegerKernel: 'wasm-scalar-integer',
    // The `uor-r4-integer` engine (reader, stack, Butterfly V4): the build `uor_engine_kernel.js` picks.
    integerEngineKernel: simd128IntegerSupported ? 'wasm-simd128-integer' : 'wasm-scalar-integer',
    plannedSimdKernel: 'wasm-simd128-integer-b4',
    vtensorQuarantined: true,
  });
  if (useDefaultCache) {
    cachedWasmCapabilities = caps;
  }
  return caps;
}
let nextMsgId = 1;
const pendingV13Replies = new Map();
const progressListeners = new Set();

const OFF_ORIGIN_CONSENT_KEY = 'uor.v13.offOriginConsent';

function isSameOriginOrLoopbackUrl(rawUrl) {
  const s = String(rawUrl || '').trim();
  if (!s) return true;
  try {
    const base = globalThis.location?.href || 'http://127.0.0.1/';
    const parsed = new URL(s, base);
    if (globalThis.location?.origin && parsed.origin === globalThis.location.origin) {
      return true;
    }
    return parsed.hostname === '127.0.0.1' || parsed.hostname === 'localhost' || parsed.hostname === '[::1]';
  } catch {
    return false;
  }
}

export function getOffOriginConsent() {
  try {
    const raw = globalThis.localStorage?.getItem?.(OFF_ORIGIN_CONSENT_KEY);
    if (!raw) return {};
    const parsed = JSON.parse(raw);
    return parsed && typeof parsed === 'object' && !Array.isArray(parsed) ? parsed : {};
  } catch {
    return {};
  }
}

function consentKeyFor(origin, modelId = null) {
  const m = modelId ? String(modelId).trim() : '';
  return m ? `${origin}::${m}` : origin;
}

export function setOffOriginConsent(originOrUrl, allowed = true, meta = {}) {
  const s = String(originOrUrl || '').trim();
  if (!s) return getOffOriginConsent();
  const origin = new URL(s, globalThis.location?.href || 'http://127.0.0.1/').origin;
  const scopedModel = meta?.modelId ? toFullModelId(normalizeModelId(meta.modelId)) : null;
  const key = consentKeyFor(origin, scopedModel);
  const current = getOffOriginConsent();
  if (allowed) {
    current[key] = {
      allowed: true,
      origin,
      grantedAt: new Date().toISOString(),
      modelId: scopedModel,
      containerSha256: meta.containerSha256 || null,
      sizeBytes: Number.isFinite(meta.sizeBytes) ? meta.sizeBytes : null,
    };
  } else {
    delete current[key];
    if (!scopedModel) {
      for (const k of Object.keys(current)) {
        if (k.startsWith(`${origin}::`)) delete current[k];
      }
    }
  }
  try {
    globalThis.localStorage?.setItem?.(OFF_ORIGIN_CONSENT_KEY, JSON.stringify(current));
  } catch {}
  return current;
}

function hasOffOriginConsent(rawUrl, modelId = null) {
  try {
    const origin = new URL(String(rawUrl || ''), globalThis.location?.href || 'http://127.0.0.1/').origin;
    const store = getOffOriginConsent();
    if (modelId) {
      const fullModelId = toFullModelId(normalizeModelId(modelId));
      if (store[consentKeyFor(origin, fullModelId)]?.allowed === true) return true;
      const wildcard = store[origin];
      return Boolean(wildcard?.allowed === true && (wildcard.modelId == null || wildcard.modelId === fullModelId));
    }
    const wildcard = store[origin];
    return Boolean(wildcard?.allowed === true && wildcard.modelId == null);
  } catch {
    return false;
  }
}

let hydrationState = {
  modelId: `uor-r4:${DEFAULT_MODEL_SHORT}`,
  phase: 'idle',
  percent: 0,
  packsDone: 0,
  packsTotal: 9,
  piecesDone: 0,
  piecesTotal: 410,
  prefillDone: 0,
  prefillTotal: 0,
  ttftMs: null,
  tokensPerSec: null,
  bytesLoaded: 0,
  bytesTotal: 429484190,
  cached: false,
  cacheBackend: null,
  recoveredPieces: [],
  error: null,
};

function notifyProgress(patch) {
  hydrationState = { ...hydrationState, ...patch };
  for (const fn of progressListeners) {
    try {
      fn(hydrationState);
    } catch {}
  }
}

export function onProgress(fn) {
  progressListeners.add(fn);
  try {
    fn(hydrationState);
  } catch {}
  return () => progressListeners.delete(fn);
}

export function getHydrationState() {
  return { ...hydrationState };
}

function sanitizeMirrorBase(raw) {
  const s = String(raw || '').trim();
  if (!s) return '';
  try {
    const parsed = new URL(s, globalThis.location?.href || 'http://127.0.0.1/');
    if (!['http:', 'https:'].includes(parsed.protocol)) return '';
    const sameOrigin = Boolean(globalThis.location?.origin && parsed.origin === globalThis.location.origin);
    const isLoopback =
      parsed.hostname === '127.0.0.1' ||
      parsed.hostname === 'localhost' ||
      parsed.hostname === '[::1]';
    if (!sameOrigin && !isLoopback) return '';
    return parsed.href;
  } catch {
    return '';
  }
}

function getV13MirrorBase(shortId = DEFAULT_MODEL_SHORT) {
  try {
    const map = globalThis.__UOR_V13_MIRRORS__;
    if (map && typeof map === 'object' && typeof map[shortId] === 'string' && map[shortId].trim()) {
      return sanitizeMirrorBase(map[shortId]);
    }
    const storedMapRaw = globalThis.localStorage?.getItem('uor.v13.mirrors');
    if (storedMapRaw) {
      try {
        const storedMap = JSON.parse(storedMapRaw);
        if (storedMap && typeof storedMap[shortId] === 'string' && storedMap[shortId].trim()) {
          return sanitizeMirrorBase(storedMap[shortId]);
        }
      } catch {}
    }
    if (shortId === DEFAULT_MODEL_SHORT) {
      if (typeof globalThis.__UOR_V13_MIRROR__ === 'string' && globalThis.__UOR_V13_MIRROR__.trim()) {
        return sanitizeMirrorBase(globalThis.__UOR_V13_MIRROR__);
      }
      const q = new URLSearchParams(globalThis.location?.search || '').get('v13Mirror');
      if (q && q.trim()) return sanitizeMirrorBase(q);
      const s = globalThis.localStorage?.getItem('uor.v13.mirror');
      if (s && s.trim()) return sanitizeMirrorBase(s);
    }
  } catch {}
  return '';
}

function normalizeModelId(modelId) {
  const raw = String(modelId || `uor-r4:${DEFAULT_MODEL_SHORT}`).trim();
  const short = raw.startsWith('uor-r4:') ? raw.slice('uor-r4:'.length) : raw;
  if (short === 'qwen3-0.6b-foundry') return 'qwen3-0.6b';
  return short;
}

function lastPackForEntry(entry) {
  if (entry?.last_pack) return entry.last_pack;
  return entry?.id === 'qwen3-1.7b' ? 'pack_22.pack' : 'pack_08.pack';
}

function toFullModelId(shortId) {
  return shortId.startsWith('uor-r4:') ? shortId : `uor-r4:${shortId}`;
}

async function openFallbackIdb(name = IDB_V13_NAME) {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open(name, 1);
    req.onupgradeneeded = () => {
      const db = req.result;
      if (!db.objectStoreNames.contains(IDB_STORE)) {
        db.createObjectStore(IDB_STORE);
      }
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

async function hasCachedFiles(containerSha, files) {
  if (!containerSha || !Array.isArray(files) || !files.length) return false;
  try {
    if (navigator.storage?.getDirectory) {
      const root = await navigator.storage.getDirectory();
      const base = await root.getDirectoryHandle(OPFS_V13_DIR, { create: false });
      const scoped = await base.getDirectoryHandle(containerSha, { create: false });
      for (const file of files) {
        await scoped.getFileHandle(file, { create: false });
      }
      return true;
    }
  } catch {}
  try {
    const db = await openFallbackIdb(IDB_V13_NAME);
    const existing = await new Promise((resolve) => {
      const tx = db.transaction(IDB_STORE, 'readonly');
      const store = tx.objectStore(IDB_STORE);
      let idx = 0;
      const checkNext = () => {
        if (idx >= files.length) {
          resolve(true);
          return;
        }
        const req = store.getKey(`${containerSha}/${files[idx]}`);
        idx += 1;
        req.onsuccess = () => {
          if (req.result === undefined) {
            resolve(false);
          } else {
            checkNext();
          }
        };
        req.onerror = () => resolve(false);
      };
      checkNext();
    });
    return existing;
  } catch {
    return false;
  }
}

async function isV13Cached(containerSha, lastPack = 'pack_08.pack') {
  return hasCachedFiles(containerSha, [lastPack]);
}

async function hasOfflineV13Cache(containerSha, lastPack = 'pack_08.pack') {
  return hasCachedFiles(containerSha, ['manifest.json', 'manifest.stitch.json', 'pack_seal.json', lastPack]);
}

function ensureV13Worker() {
  if (v13Worker) return v13Worker;
  v13Worker = new Worker(new URL('./uor-v13-worker.mjs', BASE), { type: 'module' });
  v13Worker.addEventListener('message', ({ data }) => {
    if (!data || typeof data !== 'object') return;
    if (data.action === 'v13_progress') {
      if (data.cacheBackend && data.cacheBackend !== 'network') {
        opfsStatus = data.cacheBackend;
      }
      notifyProgress({
        ...(data.modelId ? { modelId: data.modelId } : {}),
        phase: data.phase,
        percent: data.percent,
        ...(data.packsDone !== undefined ? { packsDone: data.packsDone } : {}),
        ...(data.packsTotal !== undefined ? { packsTotal: data.packsTotal } : {}),
        ...(data.piecesDone !== undefined ? { piecesDone: data.piecesDone } : {}),
        ...(data.piecesTotal !== undefined ? { piecesTotal: data.piecesTotal } : {}),
        ...(data.prefillDone !== undefined ? { prefillDone: data.prefillDone } : {}),
        ...(data.prefillTotal !== undefined ? { prefillTotal: data.prefillTotal } : {}),
        ...(data.ttftMs !== undefined ? { ttftMs: data.ttftMs } : {}),
        ...(data.tokensPerSec !== undefined ? { tokensPerSec: data.tokensPerSec } : {}),
        ...(data.bytesLoaded !== undefined ? { bytesLoaded: data.bytesLoaded } : {}),
        ...(data.bytesTotal !== undefined ? { bytesTotal: data.bytesTotal } : {}),
        ...(data.cached !== undefined ? { cached: Boolean(data.cached) } : {}),
        ...(data.cacheBackend !== undefined ? { cacheBackend: data.cacheBackend || null } : {}),
        ...(Array.isArray(data.recoveredPieces) ? { recoveredPieces: data.recoveredPieces } : {}),
        error: null,
      });
      return;
    }
    const entry = pendingV13Replies.get(data.id);
    if (!entry) return;
    if (data.action === 'v13_token') {
      entry.onToken?.(data);
      return;
    }
    if (data.action === 'v13_error') {
      pendingV13Replies.delete(data.id);
      const err = new Error(data.error || 'UOR-R4 V13 operation failed');
      if (data.cancelled) err.name = 'AbortError';
      entry.reject(err);
      return;
    }
    if (entry.expectAction && data.action !== entry.expectAction) {
      return;
    }
    pendingV13Replies.delete(data.id);
    entry.resolve(data);
  });
  v13Worker.addEventListener('error', (err) => {
    for (const [id, entry] of pendingV13Replies.entries()) {
      pendingV13Replies.delete(id);
      entry.reject(new Error(err?.message || 'UOR-R4 V13 worker error'));
    }
  });
  return v13Worker;
}

function callV13Worker(action, payload, expectAction, { onToken, signal } = {}) {
  const w = ensureV13Worker();
  const id = `v13-${nextMsgId++}`;
  return new Promise((resolve, reject) => {
    let settled = false;
    let cancelTimer = null;
    const onAbort = () => {
      try {
        w.postMessage({ action: 'cancel_v13', id });
      } catch {}
      cancelTimer = setTimeout(() => {
        if (!settled && pendingV13Replies.has(id)) {
          pendingV13Replies.delete(id);
          settled = true;
          reject(Object.assign(new Error('V13 operation cancelled'), { name: 'AbortError' }));
        }
      }, 15000);
    };
    if (signal) {
      if (signal.aborted) {
        reject(Object.assign(new Error('V13 operation cancelled'), { name: 'AbortError' }));
        return;
      }
      signal.addEventListener('abort', onAbort, { once: true });
    }
    pendingV13Replies.set(id, {
      expectAction,
      onToken,
      resolve: (value) => {
        if (cancelTimer) clearTimeout(cancelTimer);
        if (settled) return;
        settled = true;
        signal?.removeEventListener('abort', onAbort);
        resolve(value);
      },
      reject: (err) => {
        if (cancelTimer) clearTimeout(cancelTimer);
        if (settled) return;
        settled = true;
        signal?.removeEventListener('abort', onAbort);
        reject(err);
      },
    });
    w.postMessage({ action, id, payload });
  });
}

function serializeOp(fn) {
  const next = pendingOp.then(fn, fn);
  pendingOp = next.catch(() => {});
  return next;
}

// Where the reader's artifact and tokenizer are read from: a mirror folder on this origin or on
// loopback (`globalThis.__UOR_READER_MIRROR__`, `?readerMirror=`, or localStorage
// `uor.reader.mirror`) that holds the two files under their `*_file` names, else the entry's
// public addresses. `null` where neither exists; the entry is then not listed.
function readerSource(entry = NATIVE_READER_MODEL) {
  let mirror = '';
  try {
    const raw =
      (typeof globalThis.__UOR_READER_MIRROR__ === 'string' && globalThis.__UOR_READER_MIRROR__) ||
      new URLSearchParams(globalThis.location?.search || '').get('readerMirror') ||
      globalThis.localStorage?.getItem?.('uor.reader.mirror') ||
      '';
    mirror = sanitizeMirrorBase(raw);
  } catch {}
  if (mirror) {
    const base = mirror.endsWith('/') ? mirror : `${mirror}/`;
    return {
      mirrorBaseUrl: base,
      artifactUrl: new URL(entry.artifact_file, base).href,
      tokenizerUrl: new URL(entry.tokenizer_file, base).href,
    };
  }
  if (entry.artifact_url && entry.tokenizer_url) {
    return { mirrorBaseUrl: '', artifactUrl: entry.artifact_url, tokenizerUrl: entry.tokenizer_url };
  }
  return null;
}

// The files of one model load. Those from another origin are kept in this browser's Cache Storage
// once the engine has accepted them, under their SHA-256, and read from there the next time. Files
// on this origin or on loopback are not kept. Without Cache Storage every file is fetched.
const MODEL_FILE_CACHE = 'uor-r4-model-files';

function openModelFiles(entry, { remote, reuseKept }) {
  const prefix = `https://model-files.invalid/${entry.id}/`;
  const usable = remote && Boolean(globalThis.caches);
  const toKeep = new Map();
  let reused = 0;
  return {
    reusedAny: () => reused > 0,
    reusedAll: () => reused > 0 && toKeep.size === 0,
    async open(url, sha256, signal) {
      if (usable && reuseKept) {
        try {
          const kept = await (await globalThis.caches.open(MODEL_FILE_CACHE)).match(prefix + sha256);
          if (kept) {
            reused += 1;
            return kept;
          }
        } catch {}
      }
      if (usable) toKeep.set(sha256, null);
      return fetch(url, { signal });
    },
    // Copies a fetched file, because loading hands its buffer to the worker.
    copy(sha256, bytes) {
      if (toKeep.has(sha256)) toKeep.set(sha256, new Blob([bytes]));
    },
    // Called once the engine has accepted the files. Drops what an earlier version of the model left.
    async keep() {
      try {
        if (!toKeep.size) return;
        const cache = await globalThis.caches.open(MODEL_FILE_CACHE);
        for (const { url } of await cache.keys()) {
          const sha256 = url.startsWith(prefix) ? url.slice(prefix.length) : null;
          if (sha256 && sha256 !== entry.artifact_sha256 && sha256 !== entry.tokenizer_sha256) await cache.delete(url);
        }
        for (const [sha256, blob] of toKeep) await cache.put(prefix + sha256, new Response(blob));
      } catch {
        // No room, or storage is refused: the next load fetches the files again.
      }
    },
  };
}

function ensureReaderWorker() {
  if (readerWorker) return readerWorker;
  const w = new Worker(new URL('./uor/js/uor_model_worker.js', BASE), { type: 'module' });
  w.pending = new Map();
  // Both listeners hold this worker, never the module's current one: an event that arrives after
  // this worker was stopped finds its own emptied map and is dropped.
  w.addEventListener('message', ({ data }) => {
    const entry = data && typeof data === 'object' ? w.pending.get(data.id) : null;
    if (!entry || data.action === 'stream_token') return;
    if (String(data.action).endsWith('_error')) {
      w.pending.delete(data.id);
      entry.reject(new Error(data.error || 'UOR-R4 question reader operation failed'));
      return;
    }
    if (data.action !== entry.expectAction) return;
    w.pending.delete(data.id);
    entry.resolve(data);
  });
  // A worker that raised an error answers nothing more. It is stopped, so the next call starts a
  // fresh worker and loads the artifact again.
  w.addEventListener('error', (err) => {
    stopReaderWorker(w, err?.message || 'UOR-R4 question reader worker error');
  });
  readerWorker = w;
  return w;
}

// Stops one reader worker: every request it still owed is rejected with `reason` and its memory
// is freed. Where it was the current worker, no reader is loaded afterwards.
function stopReaderWorker(w, reason) {
  const owed = [...w.pending.values()];
  w.pending.clear();
  for (const entry of owed) entry.reject(new Error(reason));
  w.terminate();
  if (readerWorker !== w) return;
  readerWorker = null;
  if (loadedModelId === NATIVE_READER_MODEL.id) {
    loadedModelId = null;
    loadedCapabilities = null;
    loadedHydrationProvenance = null;
  }
}

// Frees the reader's memory when a V13 model takes its place or a reader load did not finish.
function releaseReaderWorker() {
  if (readerWorker) stopReaderWorker(readerWorker, 'UOR-R4 question reader was released');
}

function callReaderWorker(action, payload, expectAction, transfer = []) {
  const w = ensureReaderWorker();
  const id = `reader-${nextMsgId++}`;
  return new Promise((resolve, reject) => {
    w.pending.set(id, { expectAction, resolve, reject });
    w.postMessage({ action, id, payload }, transfer);
  });
}

// Reads one file. With `size` given, the body fills one buffer of that size as it arrives, so a
// 122 MB artifact is held once, and a body of any other length is refused.
async function fetchReaderBytes(files, url, sha256, { signal, size, onBytes } = {}) {
  const resp = await files.open(url, sha256, signal);
  if (!resp.ok) throw new Error(`UOR-R4 question reader: HTTP ${resp.status} for ${url}`);
  if (!size || !resp.body?.getReader) return new Uint8Array(await resp.arrayBuffer());
  const bytes = new Uint8Array(size);
  const body = resp.body.getReader();
  let at = 0;
  for (;;) {
    const { done, value } = await body.read();
    if (done) break;
    if (at + value.byteLength > size) {
      await body.cancel().catch(() => {});
      throw new Error(`UOR-R4 question reader: ${url} is longer than the listed ${size} bytes`);
    }
    bytes.set(value, at);
    at += value.byteLength;
    onBytes?.(at);
  }
  if (at !== size) throw new Error(`UOR-R4 question reader: read ${at} bytes of the listed ${size}`);
  return bytes;
}

async function sha256HexOf(bytes) {
  const digest = new Uint8Array(await globalThis.crypto.subtle.digest('SHA-256', bytes));
  return Array.from(digest, (b) => b.toString(16).padStart(2, '0')).join('');
}

async function loadReaderEntry(entry, { signal, allowOffOriginHydration = false, reuseKept = true } = {}) {
  const fullModelId = toFullModelId(entry.id);
  const source = readerSource(entry);
  if (!source) {
    throw new Error(`${fullModelId} has no source: the entry names no public address and no local mirror is set`);
  }
  const { isLocalSource, offOriginUrls } = await assertOffOriginHydrationAllowed({
    urls: [source.artifactUrl, source.tokenizerUrl],
    modelId: fullModelId,
    containerSha256: entry.artifact_sha256,
    sizeBytes: entry.size_bytes,
    mirrorBaseUrl: source.mirrorBaseUrl,
    allowOffOriginHydration,
  });
  const files = openModelFiles(entry, { remote: !isLocalSource, reuseKept });
  loadedModelId = null;
  loadedCapabilities = null;
  loadedHydrationProvenance = null;
  const progress = { modelId: fullModelId, packsTotal: 1, piecesTotal: 1, bytesTotal: entry.size_bytes, cacheBackend: 'network', recoveredPieces: [], error: null };
  notifyProgress({ ...progress, phase: 'hydrating', percent: 0, packsDone: 0, piecesDone: 0, bytesLoaded: 0, cached: false });
  try {
    // The small tokenizer is checked before the 122 MB artifact is asked for.
    const tokenizerBytes = await fetchReaderBytes(files, source.tokenizerUrl, entry.tokenizer_sha256, { signal });
    // A different tokenizer would turn the same words into different prompt ids without any error.
    if ((await sha256HexOf(tokenizerBytes)) !== entry.tokenizer_sha256) {
      throw new Error('UOR-R4 question reader: the tokenizer file is not the listed one');
    }
    const tokenizerArtifact = JSON.parse(new TextDecoder().decode(tokenizerBytes));
    const bytes = await fetchReaderBytes(files, source.artifactUrl, entry.artifact_sha256, {
      signal,
      size: entry.size_bytes,
      onBytes: (loaded) =>
        notifyProgress({ ...progress, phase: 'hydrating', bytesLoaded: loaded, percent: Math.min(99, Math.floor((100 * loaded) / entry.size_bytes)) }),
    });
    if (bytes.byteLength !== entry.size_bytes) {
      throw new Error(`UOR-R4 question reader: read ${bytes.byteLength} bytes, the artifact has ${entry.size_bytes}`);
    }
    files.copy(entry.tokenizer_sha256, tokenizerBytes);
    files.copy(entry.artifact_sha256, bytes);
    // The worker hashes the bytes and refuses any artifact but this one; the engine then checks
    // the reader and parent bindings in the header.
    const resp = await callReaderWorker(
      'load_model',
      { bytes, tokenizerArtifact, expectedSha256: entry.artifact_sha256, source: 'url' },
      'model_loaded',
      [bytes.buffer],
    );
    // The worker cannot be interrupted while it loads; a load cancelled meanwhile is not kept.
    if (signal?.aborted) {
      throw Object.assign(new Error('UOR-R4 question reader load cancelled'), { name: 'AbortError' });
    }
    const caps = resp.capabilities || {};
    if (
      caps.can_reply !== true ||
      caps.sha256_verified !== true ||
      caps.question_reader?.sha256 !== entry.reader_sha256 ||
      caps.parent_sha256 !== entry.parent_sha256 ||
      !String(caps.tokenizer_label || '').startsWith('stack-bound byte-bpe')
    ) {
      throw new Error('UOR-R4 question reader: the loaded artifact is not the listed reader, parent and tokenizer');
    }
    loadedModelId = entry.id;
    loadedCapabilities = {
      engine: 'uor-r4-integer/wasm',
      format: entry.format,
      schema: caps.schema,
      can_predict: true,
      can_generate: true,
      artifact_sha256: entry.artifact_sha256,
      expected_sha256: entry.artifact_sha256,
      sha256_verified: true,
      question_reader_sha256: entry.reader_sha256,
      parent_sha256: entry.parent_sha256,
      tokenizer_label: caps.tokenizer_label,
      vocab: caps.shape?.vocab ?? null,
      reply_limit: entry.reply_limit,
    };
    if (!isLocalSource && allowOffOriginHydration) {
      for (const u of offOriginUrls) {
        if (!hasOffOriginConsent(u, fullModelId)) {
          setOffOriginConsent(u, true, { modelId: fullModelId, containerSha256: entry.artifact_sha256, sizeBytes: entry.size_bytes });
        }
      }
    }
    const cached = files.reusedAll();
    const cacheBackend = cached ? 'browser' : 'network';
    files.keep();
    loadedHydrationProvenance = {
      modelId: fullModelId,
      manifestUrl: source.artifactUrl,
      stitchManifestUrl: null,
      mirrorBaseUrl: source.mirrorBaseUrl || null,
      sourceOrigin: new URL(source.artifactUrl, globalThis.location?.href || 'http://127.0.0.1/').origin,
      sameOriginOrLoopback: isLocalSource,
      offOriginConsentGranted: isLocalSource ? null : offOriginUrls.every((u) => hasOffOriginConsent(u, fullModelId)),
      cacheBackend,
      reusedMount: false,
      containerSha256: entry.artifact_sha256,
      sha256Verified: true,
      recoveredPieces: [],
      loadedAt: new Date().toISOString(),
    };
    notifyProgress({ ...progress, phase: 'ready', percent: 100, packsDone: 1, piecesDone: 1, bytesLoaded: entry.size_bytes, cacheBackend, cached });
    return {
      modelId: fullModelId,
      capabilities: loadedCapabilities,
      sha256: entry.artifact_sha256,
      bytes: entry.size_bytes,
      cacheBackend,
      recoveredPieces: [],
      cached,
      hydrationProvenance: loadedHydrationProvenance,
    };
  } catch (err) {
    // A load that was refused, failed or cancelled leaves no reader behind: the worker may
    // already hold the artifact's 122 MB.
    releaseReaderWorker();
    loadedModelId = null;
    loadedCapabilities = null;
    loadedHydrationProvenance = null;
    if (files.reusedAny() && err?.name !== 'AbortError') {
      // A kept file may be damaged: fetch them all once.
      return loadReaderEntry(entry, { signal, allowOffOriginHydration, reuseKept: false });
    }
    notifyProgress({ modelId: fullModelId, phase: 'error', error: String(err?.message || err) });
    throw err;
  }
}

// One reply from the reader. The worker writes the chat lines the reader was trained on from the
// user turns (earlier replies are left empty, as in its training conversations) and answers
// with the engine's ids for exactly those lines.
async function generateWithReader({ prompt, messages, maxNewTokens }) {
  const turns = (Array.isArray(messages) ? messages : [])
    .filter((m) => m && (m.role === 'user' || m.role === 'assistant'))
    .map((m) => ({ role: m.role, content: String(m.content ?? '') }));
  turns.push({ role: 'user', content: String(prompt ?? '') });
  const limit = Math.max(1, Math.min(Number.isInteger(maxNewTokens) ? maxNewTokens : NATIVE_READER_MODEL.reply_limit, NATIVE_READER_MODEL.reply_limit));
  const result = await callReaderWorker('generate', { messages: turns, options: { max_new_tokens: limit } }, 'generate_complete');
  const unasked = result.stoppedBy === 'no-question';
  return {
    fullText: unasked ? READER_NO_QUESTION_NOTE : result.fullText,
    tokenCount: result.tokenCount,
    replyIds: result.tokenIds,
    stopReason: result.stoppedBy,
    formHeld: result.formHeld,
    fallbackText: result.fallbackText ?? null,
    promptTokens: result.promptTokenIds.length,
    tokensPerSec: result.tps ?? null,
    totalMs: result.durationSec * 1000,
    capabilities: loadedCapabilities,
    // Each reply names the artifact and reader the engine answered from.
    weightsMatched:
      result.artifactSha256 === NATIVE_READER_MODEL.artifact_sha256 &&
      result.questionReaderSha256 === NATIVE_READER_MODEL.reader_sha256,
  };
}

// Where the Butterfly V4 files are read from: a mirror folder on this origin or on loopback
// (`globalThis.__UOR_BUTTERFLY_MIRROR__`, `?butterflyMirror=`, or localStorage
// `uor.butterfly.mirror`) holding the two files under their `*_file` names, else the entry's
// `artifact_url` and `tokenizer_url` where it gives both (catalog entries only; `c0`'s files are on
// no public host). `null` where neither exists; the entry is then not listed.
function butterflyV4Source(entry = NATIVE_BUTTERFLY_V4_MODEL) {
  let mirror = '';
  try {
    const raw =
      (typeof globalThis.__UOR_BUTTERFLY_MIRROR__ === 'string' && globalThis.__UOR_BUTTERFLY_MIRROR__) ||
      new URLSearchParams(globalThis.location?.search || '').get('butterflyMirror') ||
      globalThis.localStorage?.getItem?.('uor.butterfly.mirror') ||
      '';
    mirror = sanitizeMirrorBase(raw);
  } catch {}
  if (!mirror) {
    if (entry.artifact_url && entry.tokenizer_url) {
      return { mirrorBaseUrl: '', artifactUrl: entry.artifact_url, tokenizerUrl: entry.tokenizer_url };
    }
    return null;
  }
  const base = mirror.endsWith('/') ? mirror : `${mirror}/`;
  return {
    mirrorBaseUrl: base,
    artifactUrl: new URL(entry.artifact_file, base).href,
    tokenizerUrl: new URL(entry.tokenizer_file, base).href,
  };
}

function ensureButterflyV4Worker() {
  if (butterflyV4Worker) return butterflyV4Worker;
  const w = new Worker(new URL('./uor/js/butterfly_v4_worker.js', BASE), { type: 'module' });
  w.pending = new Map();
  w.addEventListener('message', ({ data }) => {
    const entry = data && typeof data === 'object' ? w.pending.get(data.id) : null;
    if (!entry) return;
    if (data.action === 'stream_token') {
      entry.onToken?.(data);
      return;
    }
    w.pending.delete(data.id);
    if (String(data.action).endsWith('_error')) {
      entry.reject(new Error(data.error || 'UOR-R4 Butterfly V4 operation failed'));
    } else if (data.action !== entry.expectAction) {
      entry.reject(new Error(`UOR-R4 Butterfly V4: expected ${entry.expectAction}, got ${data.action}`));
    } else {
      entry.resolve(data);
    }
  });
  w.addEventListener('error', (err) => {
    stopButterflyV4Worker(w, err?.message || 'UOR-R4 Butterfly V4 worker error');
  });
  butterflyV4Worker = w;
  return w;
}

// Stops one worker, rejecting what it still owed and freeing its memory.
function stopButterflyV4Worker(w, reason) {
  const owed = [...w.pending.values()];
  w.pending.clear();
  for (const entry of owed) entry.reject(new Error(reason));
  w.terminate();
  if (butterflyV4Worker !== w) return;
  butterflyV4Worker = null;
  if (loadedButterflyV4Entry && loadedModelId === loadedButterflyV4Entry.id) {
    loadedModelId = null;
    loadedCapabilities = null;
    loadedHydrationProvenance = null;
  }
  loadedButterflyV4Entry = null;
}

function releaseButterflyV4Worker() {
  if (butterflyV4Worker) stopButterflyV4Worker(butterflyV4Worker, 'UOR-R4 Butterfly V4 was released');
}

function callButterflyV4Worker(action, payload, expectAction, transfer = [], { onToken, signal } = {}) {
  const w = ensureButterflyV4Worker();
  const id = `bfy4-${nextMsgId++}`;
  // The worker answers a stop by completing the reply; its `stopped` message has no one waiting.
  const onAbort = () => w.postMessage({ action: 'stop', id: `${id}-stop`, payload: { targetId: id } });
  return new Promise((resolve, reject) => {
    w.pending.set(id, { expectAction, resolve, reject, onToken });
    signal?.addEventListener('abort', onAbort, { once: true });
    w.postMessage({ action, id, payload }, transfer);
  }).finally(() => signal?.removeEventListener('abort', onAbort));
}

async function fetchButterflyV4Bytes(files, url, sha256, { signal, size } = {}) {
  const resp = await files.open(url, sha256, signal);
  if (!resp.ok) throw new Error(`UOR-R4 Butterfly V4: HTTP ${resp.status} for ${url}`);
  const bytes = new Uint8Array(await resp.arrayBuffer());
  if (size && bytes.byteLength !== size) {
    throw new Error(`UOR-R4 Butterfly V4: read ${bytes.byteLength} bytes of ${url}, the listing has ${size}`);
  }
  return bytes;
}

async function loadButterflyV4Entry(entry, { signal, allowOffOriginHydration = false, reuseKept = true } = {}) {
  // Whatever Butterfly model was loaded goes first, so a refusal below leaves no stale worker or entry.
  releaseButterflyV4Worker();
  const fullModelId = toFullModelId(entry.id);
  const source = butterflyV4Source(entry);
  if (!source) {
    throw new Error(`${fullModelId} has no source: its entry names no public address and no local mirror is set (?butterflyMirror=)`);
  }
  // A catalog entry's public addresses are read only with the user's consent, as the reader's are.
  const { isLocalSource, offOriginUrls } = await assertOffOriginHydrationAllowed({
    urls: [source.artifactUrl, source.tokenizerUrl],
    modelId: fullModelId,
    containerSha256: entry.artifact_sha256,
    sizeBytes: entry.size_bytes,
    mirrorBaseUrl: source.mirrorBaseUrl,
    allowOffOriginHydration,
  });
  const files = openModelFiles(entry, { remote: !isLocalSource, reuseKept });
  loadedModelId = null;
  loadedCapabilities = null;
  loadedHydrationProvenance = null;
  loadedButterflyV4Entry = null;
  const progress = { modelId: fullModelId, packsTotal: 1, piecesTotal: 1, bytesTotal: entry.size_bytes, cacheBackend: 'network', recoveredPieces: [], error: null };
  notifyProgress({ ...progress, phase: 'hydrating', percent: 0, packsDone: 0, piecesDone: 0, bytesLoaded: 0, cached: false });
  try {
    const fetches = new AbortController();
    const fetchSignal = signal ? AbortSignal.any([signal, fetches.signal]) : fetches.signal;
    const [tokenizer, checkpoint] = await Promise.all([
      fetchButterflyV4Bytes(files, source.tokenizerUrl, entry.tokenizer_sha256, { signal: fetchSignal }),
      fetchButterflyV4Bytes(files, source.artifactUrl, entry.artifact_sha256, { signal: fetchSignal, size: entry.size_bytes }),
    ]).catch((err) => {
      // One file failed: do not go on downloading the other.
      fetches.abort();
      throw err;
    });
    files.copy(entry.tokenizer_sha256, tokenizer);
    files.copy(entry.artifact_sha256, checkpoint);
    // The engine binds both files to these pins and refuses either one on a mismatch.
    const resp = await callButterflyV4Worker(
      'load_model',
      { checkpoint, checkpointSha256: entry.artifact_sha256, tokenizer, tokenizerSha256: entry.tokenizer_sha256 },
      'model_loaded',
      [checkpoint.buffer, tokenizer.buffer],
    );
    if (signal?.aborted) {
      throw Object.assign(new Error('UOR-R4 Butterfly V4 load cancelled'), { name: 'AbortError' });
    }
    const caps = resp.capabilities || {};
    if (caps.can_reply !== true || caps.checkpoint_sha256 !== entry.artifact_sha256 || caps.tokenizer_sha256 !== entry.tokenizer_sha256) {
      throw new Error('UOR-R4 Butterfly V4: the loaded files are not the listed checkpoint and tokenizer');
    }
    loadedModelId = entry.id;
    loadedCapabilities = {
      engine: caps.engine,
      format: entry.format,
      schema: caps.schema,
      can_predict: false,
      can_generate: true,
      artifact_sha256: entry.artifact_sha256,
      expected_sha256: entry.artifact_sha256,
      sha256_verified: true,
      tokenizer_sha256: entry.tokenizer_sha256,
      reply_limit: entry.reply_limit,
    };
    loadedButterflyV4Entry = entry;
    if (!isLocalSource && allowOffOriginHydration) {
      for (const u of offOriginUrls) {
        if (!hasOffOriginConsent(u, fullModelId)) {
          setOffOriginConsent(u, true, { modelId: fullModelId, containerSha256: entry.artifact_sha256, sizeBytes: entry.size_bytes });
        }
      }
    }
    const cached = files.reusedAll();
    const cacheBackend = cached ? 'browser' : 'network';
    files.keep();
    loadedHydrationProvenance = {
      modelId: fullModelId,
      manifestUrl: source.artifactUrl,
      stitchManifestUrl: null,
      mirrorBaseUrl: source.mirrorBaseUrl || null,
      sourceOrigin: new URL(source.artifactUrl, globalThis.location?.href || 'http://127.0.0.1/').origin,
      sameOriginOrLoopback: isLocalSource,
      offOriginConsentGranted: isLocalSource ? null : offOriginUrls.every((u) => hasOffOriginConsent(u, fullModelId)),
      cacheBackend,
      reusedMount: false,
      containerSha256: entry.artifact_sha256,
      sha256Verified: true,
      recoveredPieces: [],
      loadedAt: new Date().toISOString(),
    };
    notifyProgress({ ...progress, phase: 'ready', percent: 100, packsDone: 1, piecesDone: 1, bytesLoaded: entry.size_bytes, cacheBackend, cached });
    return {
      modelId: fullModelId,
      capabilities: loadedCapabilities,
      sha256: entry.artifact_sha256,
      bytes: entry.size_bytes,
      cacheBackend,
      recoveredPieces: [],
      cached,
      hydrationProvenance: loadedHydrationProvenance,
    };
  } catch (err) {
    releaseButterflyV4Worker();
    loadedModelId = null;
    loadedCapabilities = null;
    loadedHydrationProvenance = null;
    loadedButterflyV4Entry = null;
    if (files.reusedAny() && err?.name !== 'AbortError') {
      // A kept file may be damaged: fetch them all once.
      return loadButterflyV4Entry(entry, { signal, allowOffOriginHydration, reuseKept: false });
    }
    notifyProgress({ modelId: fullModelId, phase: 'error', error: String(err?.message || err) });
    throw err;
  }
}

// One reply from the loaded Butterfly V4 entry. The whole conversation goes in, the model's own
// earlier replies included, as the command line reads a messages file.
async function generateWithButterflyV4({ prompt, messages, maxNewTokens, onToken, signal }) {
  const cancelled = () => Object.assign(new Error('Generation cancelled'), { name: 'AbortError' });
  if (signal?.aborted) throw cancelled();
  const turns = (Array.isArray(messages) ? messages : [])
    .filter((m) => m && (m.role === 'user' || m.role === 'assistant'))
    .map((m) => ({ role: m.role, content: String(m.content ?? '') }));
  turns.push({ role: 'user', content: String(prompt ?? '') });
  const entry = loadedButterflyV4Entry;
  if (!entry) throw new Error('no UOR-R4 Butterfly V4 model is loaded');
  const cap = Math.max(1, Math.min(Number.isInteger(maxNewTokens) ? maxNewTokens : entry.reply_limit, entry.reply_limit));
  // A reply that is not streamed runs in one engine call and cannot be stopped.
  const genPayload = typeof onToken === 'function' || signal ? { messages: turns, cap, stream: true } : { messages: turns, cap };
  const result = await callButterflyV4Worker(
    'generate',
    genPayload,
    'generate_complete',
    [],
    { onToken, signal },
  );
  if (signal?.aborted) throw cancelled();
  return {
    fullText: result.fullText,
    tokenCount: result.tokenCount,
    stopReason: result.stop,
    promptTokens: result.promptIds.length,
    promptIds: result.promptIds,
    replyIds: result.ids,
    replyBytes: result.bytes,
    tokensPerSec: result.tps ?? null,
    totalMs: result.durationSec * 1000,
    capabilities: loadedCapabilities,
    weightsMatched: result.checkpointSha256 === entry.artifact_sha256 && result.tokenizerSha256 === entry.tokenizer_sha256,
  };
}

async function loadCatalog({ refresh = false } = {}) {
  if (!catalogCache || refresh) {
    try {
      const resp = await fetch(new URL('./models.json', BASE), { cache: 'no-store' });
      if (resp.ok) {
        catalogCache = await resp.json();
      } else {
        catalogCache = BUNDLED_FALLBACK_CATALOG;
      }
    } catch {
      catalogCache = BUNDLED_FALLBACK_CATALOG;
    }
  }
  return catalogCache;
}

// The Butterfly V4 entry a short id names: `null` where no Butterfly entry has that id, else
// `{ entry }` or `{ error }`. The built-in `c0` comes first; a catalog id that appears more than
// once, in any format, is refused rather than guessed.
async function resolveButterflyV4(shortId) {
  if (shortId === NATIVE_BUTTERFLY_V4_MODEL.id) return { entry: NATIVE_BUTTERFLY_V4_MODEL };
  const catalog = await loadCatalog();
  const same = (Array.isArray(catalog?.models) ? catalog.models : []).filter((m) => m && m.id === shortId);
  if (!same.some((m) => m.format === BUTTERFLY_V4_FORMAT)) {
    if (!BUTTERFLY_V4_ID.test(shortId)) return null;
    // A Butterfly-named id is served only as UORBFY04; it never reaches the V13 path.
    if (same.length === 0) return { error: `Unknown UOR-R4 model id: ${shortId}` };
    return { error: `UOR-R4 catalog entry ${JSON.stringify(shortId)} has a Butterfly V4 id but is not UORBFY04` };
  }
  if (same.length > 1) {
    return { error: `UOR-R4 catalog lists the id ${JSON.stringify(shortId)} ${same.length} times` };
  }
  return butterflyV4CatalogEntry(same[0]);
}

export async function getCatalog({ refresh = false } = {}) {
  await loadCatalog({ refresh });
  const models = [];
  for (const entry of catalogCache.models || []) {
    if (entry.id === 'synthetic-seed-5' || entry.id === 'm1-discrete-trunk-seed-1') continue;
    if (entry.format !== 'UORR4V13' && entry.kind !== 'stitch-packs') continue;
    if (BUTTERFLY_V4_ID.test(entry.id)) continue;
    const cached = await isV13Cached(entry.container_sha256, lastPackForEntry(entry));
    models.push({
      ...entry,
      apiName: toFullModelId(entry.id),
      cached,
      loaded: loadedModelId === entry.id,
    });
  }
  // The native reader is offered only where its artifact can be read from.
  if (readerSource()) {
    models.push({
      ...NATIVE_READER_MODEL,
      apiName: toFullModelId(NATIVE_READER_MODEL.id),
      cached: false,
      loaded: loadedModelId === NATIVE_READER_MODEL.id,
    });
  }
  // The trained Butterfly V4 model is offered only where a local mirror holds its files.
  if (butterflyV4Source()) {
    models.push({
      ...NATIVE_BUTTERFLY_V4_MODEL,
      apiName: toFullModelId(NATIVE_BUTTERFLY_V4_MODEL.id),
      cached: false,
      loaded: loadedModelId === NATIVE_BUTTERFLY_V4_MODEL.id,
    });
  }
  // Catalog Butterfly V4 entries are offered when they carry every pin and their files have a
  // source; one that cannot be served is left out here and refused by name when asked for.
  const seen = new Set(models.map((m) => m.id));
  for (const raw of catalogCache.models || []) {
    if (raw?.format !== BUTTERFLY_V4_FORMAT || seen.has(raw.id)) continue;
    const resolved = await resolveButterflyV4(raw.id);
    if (!resolved?.entry || !butterflyV4Source(resolved.entry)) continue;
    seen.add(raw.id);
    models.push({
      ...resolved.entry,
      apiName: toFullModelId(resolved.entry.id),
      cached: false,
      loaded: loadedModelId === resolved.entry.id,
    });
  }
  return {
    schema: catalogCache.schema || 'uor-r4.studio-models/1',
    status: getStatus(),
    hydration: getHydrationState(),
    models,
  };
}

export function getStatus() {
  return {
    projectStatus: 'Pre-alpha · M1 complete (1 of 8 milestones) · D90 Studio-only V13 Foundry',
    engine: loadedCapabilities?.engine || 'uor-foundry-v13/wasm',
    loadedModelId: loadedModelId ? toFullModelId(loadedModelId) : null,
    capabilities: loadedCapabilities,
    wasmCapabilities: detectWasmCapabilities(),
    opfsStatus,
    hydration: getHydrationState(),
    hydrationProvenance: loadedHydrationProvenance,
    weightsMatched: Boolean(
      loadedCapabilities &&
        (loadedCapabilities.expected_sha256 == null || loadedCapabilities.sha256_verified === true),
    ),
  };
}

async function assertOffOriginHydrationAllowed({
  urls,
  modelId,
  containerSha256,
  sizeBytes,
  mirrorBaseUrl,
  lastPack,
  allowOffOriginHydration,
}) {
  const remoteUrls = (urls || []).filter(Boolean);
  const offOriginUrls = mirrorBaseUrl ? [] : remoteUrls.filter((u) => !isSameOriginOrLoopbackUrl(u));
  if (offOriginUrls.length === 0) {
    return { isLocalSource: true, offOriginUrls: [] };
  }
  const cachedBefore = await hasOfflineV13Cache(containerSha256, lastPack);
  const allConsented = offOriginUrls.every((u) => hasOffOriginConsent(u, modelId));
  if (!cachedBefore && !allConsented && !allowOffOriginHydration) {
    loadedModelId = null;
    loadedCapabilities = null;
    loadedHydrationProvenance = null;
    const primaryUrl = offOriginUrls[0];
    const err = new Error(
      `Off-origin model weight download requires user consent: ${primaryUrl} (${sizeBytes || 0} bytes)`,
    );
    err.code = 'ConsentRequiredForWeightDownload';
    err.origin = (() => {
      try {
        return new URL(primaryUrl, globalThis.location?.href || 'http://127.0.0.1/').origin;
      } catch {
        return null;
      }
    })();
    err.manifestUrl = primaryUrl;
    err.sizeBytes = sizeBytes || 0;
    notifyProgress({
      modelId,
      phase: 'error',
      percent: 0,
      packsDone: 0,
      piecesDone: 0,
      bytesLoaded: 0,
      cached: false,
      cacheBackend: null,
      recoveredPieces: [],
      error: err.message,
    });
    throw err;
  }
  return { isLocalSource: false, offOriginUrls };
}

async function loadV13Entry(entry, { signal, allowOffOriginHydration = false } = {}) {
  const mirrorBaseUrl = getV13MirrorBase(entry.id);
  const fullModelId = toFullModelId(entry.id);
  const { isLocalSource, offOriginUrls } = await assertOffOriginHydrationAllowed({
    urls: [entry.manifest_url, entry.stitch_manifest_url],
    modelId: fullModelId,
    containerSha256: entry.container_sha256,
    sizeBytes: entry.size_bytes,
    mirrorBaseUrl,
    lastPack: lastPackForEntry(entry),
    allowOffOriginHydration,
  });
  loadedModelId = null;
  loadedCapabilities = null;
  loadedHydrationProvenance = null;
  notifyProgress({
    modelId: fullModelId,
    phase: 'hydrating',
    percent: 0,
    packsDone: 0,
    packsTotal: entry.pack_count || (entry.id === 'qwen3-1.7b' ? 23 : 9),
    piecesDone: 0,
    piecesTotal: entry.piece_count || (entry.id === 'qwen3-1.7b' ? 1088 : 410),
    bytesLoaded: 0,
    bytesTotal: entry.size_bytes || 0,
    cached: false,
    cacheBackend: null,
    recoveredPieces: [],
    error: null,
  });
  try {
    const resp = await callV13Worker(
      'load_v13',
      {
        modelId: fullModelId,
        manifestUrl: entry.manifest_url,
        stitchManifestUrl: entry.stitch_manifest_url,
        manifestSha256: entry.manifest_sha256,
        stitchManifestSha256: entry.stitch_manifest_sha256,
        containerSha256: entry.container_sha256,
        sizeBytes: entry.size_bytes,
        mirrorBaseUrl,
        lastBackend: opfsStatus !== 'untested' ? opfsStatus : undefined,
      },
      'v13_loaded',
      { signal },
    );
    loadedModelId = entry.id;
    if (resp.cacheBackend && resp.cacheBackend !== 'network') {
      opfsStatus = resp.cacheBackend;
    }
    loadedCapabilities = {
      engine: 'uor-foundry-v13/wasm',
      format: 'UORR4V13',
      can_predict: false,
      can_generate: true,
      artifact_sha256: resp.status.container_sha256,
      expected_sha256: entry.container_sha256 || resp.status.container_sha256,
      sha256_verified: resp.status.container_sha256 === (entry.container_sha256 || resp.status.container_sha256),
      float_ops: 0,
      dense_matmul_ops: 0,
      n_layers: resp.status.n_layers,
      d_model: resp.status.d_model,
      vocab: resp.status.vocab,
      max_seq: resp.status.max_seq,
      cacheBackend: resp.cacheBackend,
      recoveredPieces: resp.recoveredPieces || [],
    };
    if (!isLocalSource && offOriginUrls.length > 0 && allowOffOriginHydration) {
      for (const u of offOriginUrls) {
        if (!hasOffOriginConsent(u, fullModelId)) {
          setOffOriginConsent(u, true, {
            modelId: fullModelId,
            containerSha256: entry.container_sha256 || null,
            sizeBytes: entry.size_bytes || null,
          });
        }
      }
    }
    const isCached = Boolean(resp.reusedMount || resp.cacheBackend === 'opfs' || resp.cacheBackend === 'indexeddb');
    const sourceOrigin = (() => {
      try {
        return new URL(mirrorBaseUrl || entry.manifest_url, globalThis.location?.href || 'http://127.0.0.1/').origin;
      } catch {
        return null;
      }
    })();
    loadedHydrationProvenance = {
      modelId: fullModelId,
      manifestUrl: entry.manifest_url,
      stitchManifestUrl: entry.stitch_manifest_url || null,
      mirrorBaseUrl: mirrorBaseUrl || null,
      sourceOrigin,
      sameOriginOrLoopback: isLocalSource,
      offOriginConsentGranted: isLocalSource
        ? null
        : offOriginUrls.every((u) => hasOffOriginConsent(u, fullModelId)),
      cacheBackend: resp.cacheBackend,
      reusedMount: Boolean(resp.reusedMount),
      containerSha256: resp.status.container_sha256,
      sha256Verified: resp.status.container_sha256 === (entry.container_sha256 || resp.status.container_sha256),
      recoveredPieces: resp.recoveredPieces || [],
      loadedAt: new Date().toISOString(),
    };
    notifyProgress({
      modelId: fullModelId,
      phase: 'ready',
      percent: 100,
      cached: isCached,
      cacheBackend: resp.cacheBackend,
      recoveredPieces: resp.recoveredPieces || [],
      error: null,
    });
    return {
      modelId: fullModelId,
      capabilities: loadedCapabilities,
      sha256: loadedCapabilities.artifact_sha256,
      bytes: entry.size_bytes,
      cacheBackend: resp.cacheBackend,
      recoveredPieces: resp.recoveredPieces || [],
      cached: isCached,
      hydrationProvenance: loadedHydrationProvenance,
    };
  } catch (err) {
    loadedModelId = null;
    loadedCapabilities = null;
    loadedHydrationProvenance = null;
    notifyProgress({
      modelId: fullModelId,
      phase: 'error',
      error: String(err?.message || err),
    });
    throw err;
  }
}

async function ensureModelLoadedQueued(shortId, { signal, allowOffOriginHydration } = {}) {
  if (loadedModelId === shortId && loadedCapabilities) {
    return {
      modelId: toFullModelId(shortId),
      capabilities: loadedCapabilities,
      sha256: loadedCapabilities.artifact_sha256,
      cached: true,
      hydrationProvenance: loadedHydrationProvenance,
    };
  }
  // Asked for by name, the reader loads or refuses with its own reason; another model is never
  // put in its place.
  if (shortId === NATIVE_READER_MODEL.id) {
    releaseButterflyV4Worker();
    return loadReaderEntry(NATIVE_READER_MODEL, { signal, allowOffOriginHydration: allowOffOriginHydration ?? true });
  }
  // A Butterfly V4 id (built-in or catalog) loads through the Butterfly worker or is refused with
  // the reason; it never falls through to the V13 path.
  const butterfly = await resolveButterflyV4(shortId);
  if (butterfly) {
    if (butterfly.error) throw new Error(butterfly.error);
    // A catalog entry's public addresses are read only when the caller says the user consented;
    // unlike V13 and the reader, an omitted flag means no.
    releaseReaderWorker();
    return loadButterflyV4Entry(butterfly.entry, { signal, allowOffOriginHydration: allowOffOriginHydration === true });
  }
  const cat = await getCatalog();
  const entry = cat.models.find((m) => m.id === shortId);
  if (!entry) {
    throw new Error(`Unknown UOR-R4 model id: ${shortId}`);
  }
  releaseReaderWorker();
  releaseButterflyV4Worker();
  return loadV13Entry(entry, { signal, allowOffOriginHydration: allowOffOriginHydration ?? true });
}

export async function ensureModelLoaded(modelId, { signal, allowOffOriginHydration } = {}) {
  const shortId = normalizeModelId(modelId);
  return serializeOp(() => ensureModelLoadedQueued(shortId, { signal, allowOffOriginHydration }));
}

export async function generate({
  modelId = `uor-r4:${DEFAULT_MODEL_SHORT}`,
  prompt,
  systemPrompt = '',
  messages,
  maxNewTokens = 768,
  stopSequences = ['</tool_call>'],
  sliceTokens = 4,
  prefillSliceTokens = 64,
  speculative,
  allowOffOriginHydration,
  signal,
  onToken,
} = {}) {
  const shortId = normalizeModelId(modelId);
  return serializeOp(async () => {
    await ensureModelLoadedQueued(shortId, { signal, allowOffOriginHydration });
    if (shortId === NATIVE_READER_MODEL.id) {
      const reply = await generateWithReader({ prompt, messages, maxNewTokens });
      onToken?.({ fullText: reply.fullText, tokensEmitted: reply.tokenCount, ids: reply.replyIds, chunk: reply.fullText });
      return reply;
    }
    if (loadedButterflyV4Entry && shortId === loadedButterflyV4Entry.id) {
      const reply = await generateWithButterflyV4({ prompt, messages, maxNewTokens, onToken, signal });
      onToken?.({ fullText: reply.fullText, tokensEmitted: reply.tokenCount });
      return reply;
    }
    const effectiveSpec = typeof speculative === 'boolean' ? speculative : defaultSpeculative;
    const result = await callV13Worker(
      'generate_v13',
      {
        systemPrompt,
        messages,
        prompt,
        maxNewTokens,
        stopSequences,
        sliceTokens,
        prefillSliceTokens,
        speculative: effectiveSpec,
      },
      'v13_complete',
      { onToken, signal },
    );
    return {
      fullText: result.fullText,
      tokenCount: result.tokensEmitted,
      stopReason: result.stopReason,
      float_ops: result.float_ops ?? 0,
      dense_matmul_ops: result.dense_matmul_ops ?? 0,
      prefixReusedTokens: Number.isSafeInteger(result.prefixReusedTokens) && result.prefixReusedTokens >= 0
        ? result.prefixReusedTokens : null,
      draftProposed: result.draftProposed ?? 0,
      draftAccepted: result.draftAccepted ?? 0,
      mlpMode: result.mlpMode || 'DenseExact',
      ttftMs: result.ttftMs ?? null,
      tokensPerSec: result.tokensPerSec ?? null,
      totalMs: result.totalMs ?? null,
      capabilities: loadedCapabilities,
      weightsMatched:
        loadedCapabilities?.expected_sha256 == null || loadedCapabilities?.sha256_verified === true,
    };
  });
}

export async function prewarmIfCached({
  modelId = `uor-r4:${DEFAULT_MODEL_SHORT}`,
  systemPrompt = '',
  allowModelSwitch = false,
  signal,
} = {}) {
  const shortId = normalizeModelId(modelId);
  // The reader keeps no prompt prefix between replies, so there is nothing to warm.
  if (shortId === NATIVE_READER_MODEL.id) {
    return { ok: false, skipped: 'not_applicable', cached: false };
  }
  if (await resolveButterflyV4(shortId)) {
    return { ok: false, skipped: 'not_applicable', cached: false };
  }
  if (loadedModelId && loadedModelId !== shortId && !allowModelSwitch) {
    return {
      ok: false,
      skipped: 'other_model_mounted',
      loadedModelId: toFullModelId(loadedModelId),
      cached: true,
    };
  }
  if (loadedModelId !== shortId) {
    const cat = await getCatalog();
    const entry = cat.models.find((m) => m.id === shortId);
    if (!entry) {
      return { ok: false, skipped: 'unknown_model', cached: false };
    }
    const cached = await hasOfflineV13Cache(entry.container_sha256, lastPackForEntry(entry));
    if (!cached) {
      return { ok: false, skipped: 'not_cached', cached: false };
    }
  }
  return serializeOp(async () => {
    if (loadedModelId && loadedModelId !== shortId && !allowModelSwitch) {
      return {
        ok: false,
        skipped: 'other_model_mounted',
        loadedModelId: toFullModelId(loadedModelId),
        cached: true,
      };
    }
    if (loadedModelId !== shortId) {
      const cat = await getCatalog();
      const entry = cat.models.find((m) => m.id === shortId);
      if (!entry || !(await hasOfflineV13Cache(entry.container_sha256, lastPackForEntry(entry)))) {
        return { ok: false, skipped: 'not_cached', cached: false };
      }
      await loadV13Entry(entry, { signal, allowOffOriginHydration: false });
    }
    return callV13Worker(
      'prewarm_v13',
      { systemPrompt: String(systemPrompt || '') },
      'v13_prewarmed',
      { signal },
    );
  });
}

export async function configure({
  speculative,
  shortlistK,
  mlpShortlistK,
  mlpMode,
  flockWindow,
  signal,
} = {}) {
  const cfg = {};
  if (typeof speculative === 'boolean') cfg.speculative = speculative;
  if (Number.isInteger(shortlistK)) cfg.shortlist_k = shortlistK;
  if (Number.isInteger(mlpShortlistK)) cfg.mlp_shortlist_k = mlpShortlistK;
  if (typeof mlpMode === 'string' && mlpMode) cfg.mlp_policy = mlpMode;
  if (Number.isInteger(flockWindow)) cfg.flock_window = flockWindow;
  const res = await serializeOp(() => callV13Worker('configure_v13', cfg, 'v13_configured', { signal }));
  if (typeof speculative === 'boolean') {
    defaultSpeculative = speculative;
  }
  return res;
}

export async function testStitchRecover({
  mirrorBaseUrl = '',
  groupIndex = 0,
  allowOffOriginHydration = true,
  signal,
} = {}) {
  const resolvedMirror = mirrorBaseUrl ? sanitizeMirrorBase(mirrorBaseUrl) : getV13MirrorBase();
  await assertOffOriginHydrationAllowed({
    urls: [FALLBACK_V13_MODEL.manifest_url, FALLBACK_V13_MODEL.stitch_manifest_url],
    modelId: toFullModelId(FALLBACK_V13_MODEL.id),
    containerSha256: FALLBACK_V13_MODEL.container_sha256,
    sizeBytes: FALLBACK_V13_MODEL.size_bytes,
    mirrorBaseUrl: resolvedMirror,
    lastPack: lastPackForEntry(FALLBACK_V13_MODEL),
    allowOffOriginHydration,
  });
  return callV13Worker(
    'test_stitch_recover',
    {
      manifestUrl: FALLBACK_V13_MODEL.manifest_url,
      stitchManifestUrl: FALLBACK_V13_MODEL.stitch_manifest_url,
      manifestSha256: FALLBACK_V13_MODEL.manifest_sha256,
      stitchManifestSha256: FALLBACK_V13_MODEL.stitch_manifest_sha256,
      mirrorBaseUrl: resolvedMirror,
      groupIndex,
    },
    'stitch_recover_result',
    { signal },
  );
}
