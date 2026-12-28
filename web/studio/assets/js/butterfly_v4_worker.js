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
//               With `stream: true`, `stream_token` messages come first; a stopped or replaced reply
//               completes with `stop: 'cancelled'` and what it had.
//   stop        payload { targetId? } -> { action: 'stopped', id }
//   release     -> { action: 'released', id }
// A failure answers `<action>_error` with `error`.

import { loadIntegerEngine } from './uor_engine_kernel.js';

let wasmModule = null;
let wasmInitPromise = null;
let handle = null;
let bound = null;
let activeJob = null;

async function ensureWasmLoaded() {
    if (!wasmInitPromise) {
        wasmInitPromise = (async () => {
            const mod = await loadIntegerEngine();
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

// Ends the streamed reply in progress, if any. The engine holds one stream per model, so the stream
// is cleared here, before anything else can use the engine, and never later by the ended job: by
// then the stream may be another reply's, or the model gone.
function endActiveJob() {
    if (!activeJob) return;
    activeJob.cancelled = true;
    activeJob = null;
    wasmModule.cancelButterflyV4?.(handle);
}

// Lets a waiting `stop` in between two batches. Browsers hold a nested `setTimeout(0)` for at least
// 4 ms, about as long as a batch takes to compute; a message is not held.
const yieldToMessages = () => new Promise((done) => {
    const { port1, port2 } = new MessageChannel();
    port1.onmessage = () => {
        port1.close();
        done();
    };
    port2.postMessage(null);
});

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
            endActiveJob();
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
        if (action === 'stop') {
            if (activeJob && (!payload?.targetId || activeJob.id === payload.targetId)) {
                endActiveJob();
            }
            self.postMessage({ action: 'stopped', id });
            return;
        }
        if (action === 'generate') {
            if (handle === null) throw new Error('no Butterfly V4 model is loaded');
            endActiveJob();
            const messages = Array.isArray(payload.messages) ? payload.messages : [];
            const json = new TextEncoder().encode(
                JSON.stringify(messages.map((m) => ({ role: String(m.role), content: String(m.content) }))),
            );
            const cap = Number.isInteger(payload.cap) ? payload.cap : 48;
            const batchSteps = Number.isInteger(payload.batchSteps) && payload.batchSteps > 0 ? payload.batchSteps : 4;
            const canStream = payload.stream === true
                && typeof wasmModule.startButterflyV4 === 'function'
                && typeof wasmModule.stepButterflyV4Batch === 'function';
            const t0 = now();
            if (!canStream) {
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

            const job = { id, cancelled: false };
            activeJob = job;
            try {
                const started = JSON.parse(wasmModule.startButterflyV4(handle, json, cap));
                const ids = [];
                const byteChunks = [];
                let totalBytes = 0;
                const streamDecoder = new TextDecoder('utf-8');
                let fullText = '';
                let stop = 'cap';
                let ttftMs = null;

                while (!job.cancelled) {
                    const batch = JSON.parse(wasmModule.stepButterflyV4Batch(handle, batchSteps));
                    if (batch.ids && batch.ids.length > 0) {
                        for (let i = 0; i < batch.ids.length; i += 1) ids.push(batch.ids[i]);
                    }
                    // Ids whose bytes are empty are reported too, so the events add up to the reply.
                    if (batch.ids && batch.ids.length > 0) {
                        const chunkBytes = Uint8Array.from(batch.bytes || []);
                        byteChunks.push(chunkBytes);
                        totalBytes += chunkBytes.byteLength;
                        const textChunk = streamDecoder.decode(chunkBytes, { stream: true });
                        fullText += textChunk;
                        if (ttftMs === null) ttftMs = Math.max(0, Math.round(now() - t0));
                        const elapsed = (now() - t0) / 1000;
                        self.postMessage({
                            action: 'stream_token',
                            id,
                            chunk: textChunk,
                            fullText,
                            ids: batch.ids,
                            tokensEmitted: ids.length,
                            promptTokens: started.prompt_ids.length,
                            ttftMs,
                            tps: elapsed > 0 ? (started.prompt_ids.length + ids.length) / elapsed : null,
                        });
                    }
                    if (batch.done) {
                        stop = batch.stop || 'cap';
                        break;
                    }
                    await yieldToMessages();
                }

                fullText += streamDecoder.decode();
                const bytes = new Uint8Array(totalBytes);
                let offset = 0;
                for (let i = 0; i < byteChunks.length; i += 1) {
                    bytes.set(byteChunks[i], offset);
                    offset += byteChunks[i].byteLength;
                }
                const durationSec = (now() - t0) / 1000;
                const stepped = started.prompt_ids.length + ids.length;
                self.postMessage({
                    action: 'generate_complete',
                    id,
                    promptIds: started.prompt_ids,
                    ids,
                    stop: job.cancelled ? 'cancelled' : stop,
                    bytes,
                    fullText,
                    tokenCount: ids.length,
                    durationSec,
                    tps: durationSec > 0 ? stepped / durationSec : null,
                    checkpointSha256: started.checkpoint_sha256,
                    tokenizerSha256: started.tokenizer_sha256,
                });
            } finally {
                // Still this job's engine stream: finished, or failed partway. Clearing it is safe.
                if (activeJob === job) endActiveJob();
            }
            return;
        }
        if (action === 'release') {
            endActiveJob();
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
