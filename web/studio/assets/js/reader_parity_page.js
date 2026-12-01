// The browser leg of `verify_reader_parity.mjs`: the Studio worker, in a real browser,
// answers every row of a panel from a question-reader artifact. The report's
// `reply_ids_sha256` is the command line's stream: for each row the reply length as a
// little-endian u64, then each reply id as a little-endian u32.

const statusEl = document.getElementById('status');
const reportEl = document.getElementById('report');
const say = (text) => {
    statusEl.textContent = text;
};

// Files are named relative to this page and must be on this origin.
function sameOriginUrl(raw, name) {
    if (!raw) throw new Error(`the query needs ${name}=PATH`);
    const url = new URL(raw, document.baseURI);
    if (url.origin !== location.origin) throw new Error(`${name} must be on this origin`);
    return url;
}

async function sha256Hex(bytes) {
    const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
    return Array.from(digest, (b) => b.toString(16).padStart(2, '0')).join('');
}

async function fetchBytes(url) {
    const response = await fetch(url, { cache: 'no-store' });
    if (!response.ok) throw new Error(`${url.pathname}: HTTP ${response.status}`);
    return new Uint8Array(await response.arrayBuffer());
}

const worker = new Worker(new URL('./uor_model_worker.js', import.meta.url), { type: 'module' });
let nextId = 1;
const waiting = new Map();
worker.addEventListener('message', ({ data }) => {
    const entry = waiting.get(data?.id);
    if (!entry || data.action === 'stream_token') return;
    waiting.delete(data.id);
    if (data.action === 'operation_error' || data.action === 'generate_error') {
        entry.reject(new Error(data.error));
    } else {
        entry.resolve(data);
    }
});
worker.addEventListener('error', (event) => {
    for (const entry of waiting.values()) entry.reject(new Error(event.message || 'worker error'));
    waiting.clear();
});
// A worker that hangs, or answers under another id, ends the run as a failure, not as a wait.
const ANSWER_SECONDS = 120;
function ask(action, payload) {
    const id = `p${nextId++}`;
    return new Promise((resolve, reject) => {
        const timer = setTimeout(() => {
            waiting.delete(id);
            reject(new Error(`the worker gave no answer to ${action} in ${ANSWER_SECONDS} s`));
        }, ANSWER_SECONDS * 1000);
        waiting.set(id, {
            resolve: (value) => {
                clearTimeout(timer);
                resolve(value);
            },
            reject: (error) => {
                clearTimeout(timer);
                reject(error);
            },
        });
        worker.postMessage({ action, id, payload });
    });
}

// The code this origin serves for the worker: the engine, its glue and the worker script. The
// verifier holds these against the files it ran under Node, so a report made with another
// build is not taken for this one.
async function servedCodeHashes() {
    const hashOf = async (path) => sha256Hex(await fetchBytes(new URL(path, import.meta.url)));
    const [wasm, glue, workerJs] = await Promise.all([
        hashOf('../../pkg/uor_r4_integer_bg.wasm'),
        hashOf('../../pkg/uor_r4_integer.js'),
        hashOf('./uor_model_worker.js'),
    ]);
    return { wasm_sha256: wasm, glue_js_sha256: glue, worker_js_sha256: workerJs };
}

async function run() {
    const query = new URLSearchParams(location.search);
    const limit = Number(query.get('limit') ?? 48);
    say('reading the files');
    const [artifact, panelBytes, tokenizerBytes] = await Promise.all([
        fetchBytes(sameOriginUrl(query.get('artifact'), 'artifact')),
        fetchBytes(sameOriginUrl(query.get('panel'), 'panel')),
        fetchBytes(sameOriginUrl(query.get('tokenizer'), 'tokenizer')),
    ]);
    const decoder = new TextDecoder();
    const panel = JSON.parse(decoder.decode(panelBytes));
    const tokenizerArtifact = JSON.parse(decoder.decode(tokenizerBytes));
    const artifactSha256 = await sha256Hex(artifact);

    say('loading the artifact into the worker');
    const loadStarted = performance.now();
    const loaded = await ask('load_model', {
        bytes: artifact,
        tokenizerArtifact,
        expectedSha256: artifactSha256,
        source: 'url',
    });
    const loadSeconds = (performance.now() - loadStarted) / 1000;
    const caps = loaded.capabilities;
    if (!caps.can_reply) throw new Error('this artifact carries no question reader');

    let total = 0;
    const replies = [];
    let equal = 0;
    let engineMs = 0;
    let firstText = null;
    const started = performance.now();
    for (const [i, row] of panel.entries()) {
        const out = await ask('reply_discrete', { tokenIds: row.prompt, limit });
        if (i === 0) firstText = out.text;
        replies.push(out.reply);
        total += out.reply.length;
        engineMs += out.durationMs;
        const same = out.reply.length === row.reference.length
            && out.reply.every((id, at) => id === row.reference[at]);
        equal += same ? 1 : 0;
        if (i % 64 === 0) say(`answered ${i + 1} of ${panel.length}`);
    }
    const seconds = (performance.now() - started) / 1000;

    const stream = new DataView(new ArrayBuffer(8 * replies.length + 4 * total));
    let at = 0;
    for (const reply of replies) {
        stream.setBigUint64(at, BigInt(reply.length), true);
        at += 8;
        for (const id of reply) {
            stream.setUint32(at, id, true);
            at += 4;
        }
    }

    const report = {
        schema: 'uor-r4.reader-browser-parity/1',
        user_agent: navigator.userAgent,
        ...(await servedCodeHashes()),
        artifact_bytes: artifact.byteLength,
        artifact_sha256: artifactSha256,
        artifact_schema: caps.schema,
        question_reader_sha256: caps.question_reader.sha256,
        parent_sha256: caps.parent_sha256,
        tokenizer_label: caps.tokenizer_label,
        panel_sha256: await sha256Hex(panelBytes),
        prompts: panel.length,
        limit,
        reply_ids: total,
        reply_ids_sha256: await sha256Hex(stream.buffer),
        replies_equal_to_reference: equal,
        load_seconds: Number(loadSeconds.toFixed(3)),
        seconds: Number(seconds.toFixed(3)),
        engine_seconds: Number((engineMs / 1000).toFixed(4)),
        reply_ids_per_second: Math.round(total / seconds),
        engine_reply_ids_per_second: engineMs > 0 ? Math.round(total / (engineMs / 1000)) : null,
        row_0_reply_text: firstText,
    };
    reportEl.textContent = JSON.stringify(report, null, 2);
    const verdict = equal === panel.length ? 'all rows equal the reference' : 'rows differ from the reference';
    say(`${equal} of ${panel.length} replies equal the reference; ${total} reply ids`);
    document.title = `reader-parity: ${equal}/${panel.length} ${verdict}`;
}

run().catch((error) => {
    say(`failed: ${error.message}`);
    document.title = 'reader-parity: failed';
    reportEl.textContent = String(error.stack || error);
});
