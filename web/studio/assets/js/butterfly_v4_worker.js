// Browser Web Worker for the trained Butterfly V4 (`UORBFY04`) chat model (claude-460).
//
// It serves one format only, through three exports of the `crates/uor-r4-integer` engine built
// with `--features butterfly-v4-serving` (`crates/uor-r4-integer/src/wasm_bindgen_exports.rs`):
// `loadButterflyV4`, `replyButterflyV4` and `releaseButterflyV4`. The reply is the one
// `uor-chat --butterfly-v4` gives with no copy or learned source: the engine binds the
// checkpoint and the tokenizer to their SHA-256 pins, encodes the conversation with dialogue
// protocol 2 and decodes greedily. No reply logic runs in JavaScript: the reply bytes are the
// tokenizer's own `decode_bytes`, and the text shown is those bytes read as UTF-8.
//
// This worker is separate from `uor_model_worker.js`, so the question reader's load and reply
// path is not touched. It makes no network calls: the page fetches both files and posts them.
//
// Messages in: { action, id, payload }.
//   load_model  payload { checkpoint, checkpointSha256, tokenizer, tokenizerSha256 }
//               -> { action: 'model_loaded', id, capabilities }
//   generate    payload { messages: [{ role, content }], cap }
//               -> { action: 'generate_complete', id, promptIds, ids, stop, bytes, fullText,
//                    tokenCount, durationSec, tps, checkpointSha256, tokenizerSha256 }
//   release     -> { action: 'released', id }
// A failure answers `<action>_error` with `error`.

let wasmModule = null;
let wasmInitPromise = null;
let handle = null;
let bound = null;

async function ensureWasmLoaded() {
    if (!wasmInitPromise) {
        wasmInitPromise = (async () => {
            const mod = await import('../../pkg/uor_r4_integer.js');
            if (globalThis.__UOR_WASM_BYTES__) {
                await mod.default({ module_or_path: globalThis.__UOR_WASM_BYTES__ });
            } else {
                await mod.default();
            }
            if (typeof mod.loadButterflyV4 !== 'function' || typeof mod.replyButterflyV4 !== 'function') {
                throw new Error('this engine build has no Butterfly V4 exports (build with --features butterfly-v4-serving)');
            }
            wasmModule = mod;
            return mod;
        })().catch((error) => {
            wasmInitPromise = null;
            throw error;
        });
    }
    return wasmInitPromise;
}

function toBytes(value, label) {
    if (value instanceof Uint8Array) return value;
    if (value instanceof ArrayBuffer) return new Uint8Array(value);
    throw new Error(`${label} must be bytes`);
}

function release() {
    if (handle !== null && wasmModule) {
        try {
            wasmModule.releaseButterflyV4(handle);
        } catch {}
    }
    handle = null;
    bound = null;
}

const now = () => (globalThis.performance?.now ? globalThis.performance.now() : Date.now());

async function onMessage(data) {
    const { action, id, payload = {} } = data || {};
    try {
        if (action === 'load_model') {
            const mod = await ensureWasmLoaded();
            const checkpoint = toBytes(payload.checkpoint, 'checkpoint');
            const tokenizer = toBytes(payload.tokenizer, 'tokenizer');
            const checkpointSha256 = String(payload.checkpointSha256 || '');
            const tokenizerSha256 = String(payload.tokenizerSha256 || '');
            release();
            // The engine refuses either file when its SHA-256 is not the pin.
            handle = mod.loadButterflyV4(checkpoint, checkpointSha256, tokenizer, tokenizerSha256);
            bound = { checkpointSha256, tokenizerSha256, checkpointBytes: checkpoint.byteLength };
            self.postMessage({
                action: 'model_loaded',
                id,
                capabilities: {
                    engine: 'uor-r4-integer/wasm',
                    format: 'UORBFY04',
                    schema: 'uor-r4.butterfly-v4-chat/1',
                    can_reply: true,
                    sha256_verified: true,
                    checkpoint_sha256: checkpointSha256,
                    tokenizer_sha256: tokenizerSha256,
                    size_bytes: checkpoint.byteLength,
                    dialogue_protocol: 2,
                },
            });
            return;
        }
        if (action === 'generate') {
            if (handle === null) throw new Error('no Butterfly V4 model is loaded');
            const messages = Array.isArray(payload.messages) ? payload.messages : [];
            const json = new TextEncoder().encode(
                JSON.stringify(messages.map((m) => ({ role: String(m.role), content: String(m.content) }))),
            );
            const cap = Number.isInteger(payload.cap) ? payload.cap : 48;
            const t0 = now();
            const out = JSON.parse(wasmModule.replyButterflyV4(handle, json, cap));
            const durationSec = (now() - t0) / 1000;
            const bytes = Uint8Array.from(out.bytes);
            const stepped = out.prompt_ids.length + out.ids.length;
            self.postMessage({
                action: 'generate_complete',
                id,
                promptIds: out.prompt_ids,
                ids: out.ids,
                stop: out.stop,
                bytes,
                fullText: new TextDecoder().decode(bytes),
                tokenCount: out.ids.length,
                durationSec,
                // Every prompt token and every reply token is one step of the same transition.
                tps: durationSec > 0 ? stepped / durationSec : null,
                // The hashes the engine computed from the bytes it holds, not the pins it was given.
                checkpointSha256: out.checkpoint_sha256,
                tokenizerSha256: out.tokenizer_sha256,
            });
            return;
        }
        if (action === 'release') {
            release();
            self.postMessage({ action: 'released', id });
            return;
        }
        throw new Error(`Unknown Butterfly V4 worker action: ${action}`);
    } catch (error) {
        if (action === 'load_model') release();
        self.postMessage({ action: `${action}_error`, id, error: String(error?.message || error) });
    }
}

self.addEventListener('message', (event) => {
    onMessage(event.data);
});
