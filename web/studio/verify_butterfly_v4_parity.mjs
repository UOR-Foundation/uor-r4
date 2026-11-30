#!/usr/bin/env node
// Reply parity for the trained Butterfly V4 model in the Studio (unit claude-460).
//
// For every conversation file in --prompts (a JSON array of alternating user/assistant turns
// ending in a user turn) this compares, byte for byte, the reply of
//   cli         `uor-chat --butterfly-v4` run now (--cli BIN), with --trace for the ids and stop;
//   record      saved command-line outputs (--cli-record DIR: <name>.reply, <name>.trace.json),
//               checked first against a receipts file when --receipts is given;
//   engine      the Studio's WASM engine (web/studio/pkg) under Node;
//   worker      the Studio's Butterfly V4 worker (assets/js/butterfly_v4_worker.js) under Node;
//   studio      the built Studio (--dist) in headless Chrome: the page lists the model from a
//               same-origin mirror, loads it, and answers each conversation through the page's
//               own runtime (`window.__uorR4.generate`, what Home Chat calls); conversations of
//               one user turn are also sent through Home Chat (`home-chat:send`) and the text it
//               shows is compared with the reply.
// Equal means: the same reply bytes, the same content ids and the same stop. Any difference
// fails the run. Two controls: a checkpoint and a tokenizer with one byte changed are refused.
//
// The page is served by this script on 127.0.0.1; requests the page makes to any other origin
// are counted from the DevTools request log of the page and its dedicated workers and fail the
// run. Requests Chrome makes on its own account are not counted.
//
// Usage:
//   node web/studio/verify_butterfly_v4_parity.mjs --checkpoint C.uorbfy04 --tokenizer T.json \
//        --prompts DIR --cli path/to/uor-chat [--cli-record DIR] [--receipts receipts.sha256] \
//        [--dist web/studio/dist] [--cap 48] [--out report.json]
//   node web/studio/verify_butterfly_v4_parity.mjs --serve 4480 --dist web/studio/dist \
//        --checkpoint C.uorbfy04 --tokenizer T.json        (local preview only; checks nothing)
// CHROME names the browser binary when it is not in a usual place.

import { spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { basename, dirname, extname, join, normalize, resolve, sep } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const MODEL = 'uor-r4:butterfly-v4-c0';
const ENTRY_ARTIFACT_FILE = 'v4k_d1024_l6_h8sk16_lookback0.uorbfy04';
const ENTRY_TOKENIZER_FILE = 'tokenizer.json';
const EOS = 1;
const BOS = 0;
const failures = [];

// The engine's own refusal texts (crates/uor-r4-integer/src/butterfly_v4_chat.rs).
const CHECKPOINT_PIN_REFUSAL = /^checkpoint SHA-256 mismatches its trusted pin$/;
const TOKENIZER_PIN_REFUSAL = /^tokenizer SHA-256 mismatches its trusted pin$/;

// One byte changed in each file: the last checkpoint byte, the tokenizer's second-to-last byte.
function changedCopies(checkpoint, tokenizer) {
    const changed = Uint8Array.from(checkpoint);
    changed[changed.length - 1] ^= 1;
    const changedTok = Uint8Array.from(tokenizer);
    changedTok[changedTok.length - 2] ^= 1;
    return { changed, changedTok };
}

const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
function check(cond, message) {
    if (!cond) failures.push(message);
    return cond;
}

function parseArgs(argv) {
    const args = {};
    for (let i = 0; i < argv.length; i += 2) {
        const key = argv[i];
        if (!key?.startsWith('--') || argv[i + 1] === undefined) throw new Error(`bad argument ${key}`);
        args[key.slice(2)] = argv[i + 1];
    }
    for (const need of ['checkpoint', 'tokenizer', 'prompts', 'cli']) {
        if (!args[need]) throw new Error(`--${need} is required`);
    }
    args.cap = Number(args.cap ?? 48);
    return args;
}

// Content ids from a command-line trace: `emitted` ends with the stop id unless the cap ended it.
function traceReply(trace) {
    const ids = trace.emitted.slice();
    if (trace.stop === 'eos') check(ids.pop() === EOS, 'a trace that stopped on eos does not end in eos');
    if (trace.stop === 'invalid_bos') check(ids.pop() === BOS, 'a trace that stopped on bos does not end in bos');
    return { ids, stop: trace.stop, promptIds: trace.prefix };
}

function cliLeg(args, conversations, checkpointSha, tokenizerSha) {
    const dir = mkdtempSync(join(tmpdir(), 'bfy4-cli-'));
    try {
        const manifest = join(dir, 'manifest.json');
        writeFileSync(
            manifest,
            JSON.stringify({
                schema: 'uor-r4.butterfly-v4-chat/1',
                checkpoint_sha256: checkpointSha,
                tokenizer_sha256: tokenizerSha,
                dialogue_protocol: 2,
                vocab_size: 4096,
                bos_id: 0,
                eos_id: 1,
            }),
        );
        const pin = sha256(readFileSync(manifest));
        const out = {};
        for (const { name, file } of conversations) {
            const trace = join(dir, `${name}.trace.json`);
            const run = spawnSync(args.cli, ['--butterfly-v4', manifest, pin, args.checkpoint, args.tokenizer, file, String(args.cap), '--trace', trace], { maxBuffer: 1 << 24 });
            if (!check(run.status === 0, `cli ${name}: exit ${run.status} ${run.stderr}`)) continue;
            out[name] = { bytes: run.stdout, ...traceReply(JSON.parse(readFileSync(trace, 'utf8'))) };
        }
        return out;
    } finally {
        rmSync(dir, { recursive: true, force: true });
    }
}

function recordLeg(args, conversations) {
    const receipts = new Map();
    if (args.receipts) {
        for (const line of readFileSync(args.receipts, 'utf8').split('\n')) {
            const [hash, path] = line.trim().split(/\s+/);
            if (path?.startsWith('./c0/')) receipts.set(path.slice('./c0/'.length), hash);
        }
    }
    const out = {};
    for (const { name } of conversations) {
        const replyPath = join(args['cli-record'], `${name}.reply`);
        const tracePath = join(args['cli-record'], `${name}.trace.json`);
        const bytes = readFileSync(replyPath);
        const traceBytes = readFileSync(tracePath);
        if (args.receipts) {
            check(receipts.get(`${name}.reply`) === sha256(bytes), `record ${name}.reply does not hash to its receipt`);
            check(receipts.get(`${name}.trace.json`) === sha256(traceBytes), `record ${name}.trace.json does not hash to its receipt`);
        }
        out[name] = { bytes, ...traceReply(JSON.parse(traceBytes.toString('utf8'))) };
    }
    return out;
}

async function loadEngine() {
    const wasm = readFileSync(resolve(here, 'pkg/uor_r4_integer_bg.wasm'));
    const mod = await import(pathToFileURL(resolve(here, 'pkg/uor_r4_integer.js')).href);
    await mod.default({ module_or_path: wasm });
    return { mod, wasmSha256: sha256(wasm) };
}

function engineLeg(mod, checkpoint, checkpointSha, tokenizer, tokenizerSha, conversations, cap) {
    // Controls first: one changed byte in either file is refused, and by its SHA-256 pin, not by
    // some other error.
    const { changed, changedTok } = changedCopies(checkpoint, tokenizer);
    const refusal = (fn) => {
        try {
            fn();
            return null;
        } catch (error) {
            return String(error?.message ?? error);
        }
    };
    const controls = {
        changed_checkpoint_refused: CHECKPOINT_PIN_REFUSAL.test(refusal(() => mod.loadButterflyV4(changed, checkpointSha, tokenizer, tokenizerSha)) ?? ''),
        changed_tokenizer_refused: TOKENIZER_PIN_REFUSAL.test(refusal(() => mod.loadButterflyV4(checkpoint, checkpointSha, changedTok, tokenizerSha)) ?? ''),
    };
    check(controls.changed_checkpoint_refused, 'engine: a changed checkpoint byte was not refused by its pin');
    check(controls.changed_tokenizer_refused, 'engine: a changed tokenizer byte was not refused by its pin');
    const handle = mod.loadButterflyV4(checkpoint, checkpointSha, tokenizer, tokenizerSha);
    const out = {};
    let steps = 0;
    const t0 = performance.now();
    for (const { name, file } of conversations) {
        const reply = JSON.parse(mod.replyButterflyV4(handle, readFileSync(file), cap));
        steps += reply.prompt_ids.length + reply.ids.length;
        out[name] = { bytes: Buffer.from(reply.bytes), ids: reply.ids, stop: reply.stop, promptIds: reply.prompt_ids };
    }
    const seconds = (performance.now() - t0) / 1000;
    mod.releaseButterflyV4(handle);
    return { replies: out, controls, steps, seconds };
}

async function workerLeg(checkpoint, checkpointSha, tokenizer, tokenizerSha, conversations, cap) {
    const pending = new Map();
    const listeners = [];
    globalThis.self = {
        addEventListener: (type, fn) => type === 'message' && listeners.push(fn),
        postMessage: (data) => pending.get(data.id)?.(data),
    };
    globalThis.__UOR_WASM_BYTES__ = readFileSync(resolve(here, 'pkg/uor_r4_integer_bg.wasm'));
    await import(pathToFileURL(resolve(here, 'assets/js/butterfly_v4_worker.js')).href);
    let next = 1;
    const call = (action, payload) =>
        new Promise((done) => {
            const id = `w${next++}`;
            pending.set(id, done);
            for (const fn of listeners) fn({ data: { action, id, payload } });
        });
    // The same two controls through the worker's own load.
    const { changed, changedTok } = changedCopies(checkpoint, tokenizer);
    const badCkpt = await call('load_model', { checkpoint: changed, checkpointSha256: checkpointSha, tokenizer, tokenizerSha256: tokenizerSha });
    const badTok = await call('load_model', { checkpoint, checkpointSha256: checkpointSha, tokenizer: changedTok, tokenizerSha256: tokenizerSha });
    const controls = {
        changed_checkpoint_refused: badCkpt.action === 'load_model_error' && CHECKPOINT_PIN_REFUSAL.test(badCkpt.error),
        changed_tokenizer_refused: badTok.action === 'load_model_error' && TOKENIZER_PIN_REFUSAL.test(badTok.error),
    };
    check(controls.changed_checkpoint_refused, `worker: a changed checkpoint byte was not refused by its pin (${badCkpt.action} ${badCkpt.error ?? ''})`);
    check(controls.changed_tokenizer_refused, `worker: a changed tokenizer byte was not refused by its pin (${badTok.action} ${badTok.error ?? ''})`);
    const loaded = await call('load_model', { checkpoint, checkpointSha256: checkpointSha, tokenizer, tokenizerSha256: tokenizerSha });
    if (!check(loaded.action === 'model_loaded', `worker: load answered ${loaded.action} ${loaded.error ?? ''}`)) return { replies: {}, controls };
    const out = {};
    for (const { name, messages } of conversations) {
        const r = await call('generate', { messages, cap });
        if (!check(r.action === 'generate_complete', `worker ${name}: ${r.action} ${r.error ?? ''}`)) continue;
        check(r.fullText === new TextDecoder().decode(r.bytes), `worker ${name}: the shown text is not the reply bytes read as UTF-8`);
        out[name] = { bytes: Buffer.from(r.bytes), ids: r.ids, stop: r.stop, promptIds: r.promptIds };
    }
    await call('release', {});
    return { replies: out, controls };
}

// ---- headless Chrome --------------------------------------------------------------------------

const MIME = { '.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json', '.wasm': 'application/wasm', '.css': 'text/css', '.svg': 'image/svg+xml', '.webmanifest': 'application/manifest+json' };

function startServer(root, mirror, port = 0) {
    const server = createServer((req, res) => {
        const path = decodeURIComponent(new URL(req.url, 'http://x').pathname);
        let file = null;
        if (path.startsWith('/__bfy4_mirror__/')) {
            const name = path.slice('/__bfy4_mirror__/'.length);
            file = Object.hasOwn(mirror, name) ? mirror[name] : null;
        }
        else {
            const candidate = normalize(join(root, path === '/' ? 'index.html' : path));
            if (candidate.startsWith(root + sep) && existsSync(candidate) && statSync(candidate).isFile()) file = candidate;
        }
        if (!file) {
            res.writeHead(404).end();
            return;
        }
        res.writeHead(200, {
            'content-type': MIME[extname(file)] ?? 'application/octet-stream',
            'cross-origin-opener-policy': 'same-origin',
            'cross-origin-embedder-policy': 'require-corp',
            'cross-origin-resource-policy': 'same-origin',
        });
        res.end(readFileSync(file));
    });
    return new Promise((done) => server.listen(port, '127.0.0.1', () => done(server)));
}

function chromeBinary() {
    const found = [process.env.CHROME, '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', '/Applications/Chromium.app/Contents/MacOS/Chromium', '/usr/bin/google-chrome', '/usr/bin/chromium'].find((p) => p && existsSync(p));
    if (!found) throw new Error('No Chrome or Chromium found (set CHROME)');
    return found;
}

async function cdpSession(wsUrl) {
    const ws = new WebSocket(wsUrl);
    await new Promise((ok, fail) => {
        ws.onopen = ok;
        ws.onerror = fail;
    });
    let nextId = 1;
    const waiting = new Map();
    const events = [];
    const hooks = [];
    ws.onmessage = ({ data }) => {
        const msg = JSON.parse(data);
        if (msg.id && waiting.has(msg.id)) {
            const { ok, fail } = waiting.get(msg.id);
            waiting.delete(msg.id);
            msg.error ? fail(new Error(JSON.stringify(msg.error))) : ok(msg.result);
        } else if (msg.method) {
            events.push(msg);
            for (const hook of hooks) hook(msg);
        }
    };
    const send = (method, params = {}, sessionId) =>
        new Promise((ok, fail) => {
            const id = nextId++;
            waiting.set(id, { ok, fail });
            ws.send(JSON.stringify({ id, method, params, ...(sessionId ? { sessionId } : {}) }));
        });
    return { send, events, onEvent: (hook) => hooks.push(hook), close: () => ws.close() };
}

async function studioLeg(args, conversations, checkpointSha) {
    const root = resolve(args.dist);
    const server = await startServer(root, { [ENTRY_ARTIFACT_FILE]: resolve(args.checkpoint), [ENTRY_TOKENIZER_FILE]: resolve(args.tokenizer) });
    const origin = `http://127.0.0.1:${server.address().port}`;
    const profile = mkdtempSync(join(tmpdir(), 'bfy4-chrome-'));
    const chrome = spawn(chromeBinary(), ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`, '--no-first-run', '--no-default-browser-check', 'about:blank'], { stdio: 'ignore' });
    try {
        const portFile = join(profile, 'DevToolsActivePort');
        for (let i = 0; i < 200 && !existsSync(portFile); i += 1) await new Promise((r) => setTimeout(r, 100));
        const [port, path] = readFileSync(portFile, 'utf8').trim().split('\n');
        const cdp = await cdpSession(`ws://127.0.0.1:${port}${path}`);
        const { targetId } = await cdp.send('Target.createTarget', { url: 'about:blank' });
        const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
        await cdp.send('Network.enable', {}, sessionId);
        // Each dedicated worker gets its own session; its requests are logged only once the
        // network domain is enabled in that session. Workers start paused until then.
        const workerSessions = new Set();
        cdp.onEvent((msg) => {
            if (msg.method !== 'Target.attachedToTarget') return;
            const child = msg.params.sessionId;
            workerSessions.add(child);
            cdp.send('Network.enable', {}, child)
                .then(() => cdp.send('Runtime.runIfWaitingForDebugger', {}, child))
                .catch(() => {});
        });
        await cdp.send('Target.setAutoAttach', { autoAttach: true, waitForDebuggerOnStart: true, flatten: true }, sessionId);
        await cdp.send('Runtime.enable', {}, sessionId);
        const run = async (body) => {
            const r = await cdp.send('Runtime.evaluate', { expression: `(async () => { ${body} })()`, awaitPromise: true, returnByValue: true }, sessionId);
            if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
            return r.result.value;
        };
        const until = async (body, seconds, what) => {
            for (let i = 0; i < seconds * 4; i += 1) {
                try {
                    if (await run(body)) return;
                } catch {}
                await new Promise((r) => setTimeout(r, 250));
            }
            throw new Error(`timed out waiting for ${what}`);
        };
        await cdp.send('Page.navigate', { url: `${origin}/index.html?butterflyMirror=${origin}/__bfy4_mirror__/` }, sessionId);
        await until(`return Boolean(window.electron && window.__uorR4 && document.querySelector('#root')?.children.length > 0);`, 120, 'the Studio to mount');
        const invoke = (channel, payload) => run(`return await window.electron.ipcRenderer.invoke(${JSON.stringify(channel)}, ${JSON.stringify(payload ?? null)} ?? undefined);`);

        const models = await invoke('get-language-models', { providerId: 'uor-r4' });
        const names = models.map((m) => m.apiName);
        check(names.includes(MODEL), `studio: ${MODEL} is not listed: ${JSON.stringify(names)}`);
        const loadT0 = Date.now();
        const loaded = await invoke('uor-r4:select-model', { modelId: MODEL });
        const loadSeconds = (Date.now() - loadT0) / 1000;
        check(loaded?.modelId === MODEL && loaded?.sha256 === checkpointSha, `studio: select-model answered ${JSON.stringify(loaded)?.slice(0, 300)}`);
        const status = (await invoke('uor-r4:status'))?.status ?? {};
        check(status.loadedModelId === MODEL && status.weightsMatched === true, `studio: status after the load ${JSON.stringify({ id: status.loadedModelId, matched: status.weightsMatched })}`);

        const out = {};
        let steps = 0;
        let seconds = 0;
        for (const { name, messages } of conversations) {
            const last = messages.at(-1).content;
            const earlier = messages.slice(0, -1);
            const r = await run(`const r = await window.__uorR4.generate({ modelId: ${JSON.stringify(MODEL)}, prompt: ${JSON.stringify(last)}, messages: ${JSON.stringify(earlier)}, maxNewTokens: ${args.cap} });
                return { bytes: Array.from(r.replyBytes), ids: r.replyIds, stop: r.stopReason, text: r.fullText, promptIds: r.promptIds, totalMs: r.totalMs, matched: r.weightsMatched };`);
            // weightsMatched compares the hashes the engine computed from the bytes it holds.
            check(r.matched === true, `studio ${name}: the engine's hashes are not the listed checkpoint and tokenizer`);
            steps += r.promptIds.length + r.ids.length;
            seconds += r.totalMs / 1000;
            out[name] = { bytes: Buffer.from(r.bytes), ids: r.ids, stop: r.stop, text: r.text, promptIds: r.promptIds };
        }
        // Home Chat, for the conversations a person can type as one turn.
        const homeChat = [];
        for (const { name, messages } of conversations.filter((c) => c.messages.length === 1)) {
            await invoke('home-chat:clear');
            const sent = await invoke('home-chat:send', { prompt: messages[0].content, modelId: MODEL, provider: 'uor-r4' });
            const lastMsg = sent?.messages?.at(-1);
            const shown = String(lastMsg?.content ?? '');
            const expected = out[name]?.text ?? null;
            // Home Chat keeps the reply trimmed of surrounding white space.
            const same = sent?.outcome === 'completed' && lastMsg?.role === 'assistant' && lastMsg?.model === MODEL && shown === String(expected).trim();
            check(same, `studio home chat ${name}: ${sent?.outcome} ${JSON.stringify(shown)} vs ${JSON.stringify(expected)}`);
            homeChat.push({ name, shown, equal: same });
        }
        const requests = cdp.events.filter((e) => e.method === 'Network.requestWillBeSent');
        const offOrigin = requests.map((e) => e.params.request.url).filter((u) => /^(https?|wss?):/.test(u) && new URL(u).origin !== origin);
        check(offOrigin.length === 0, `studio: the page asked for ${offOrigin.length} off-origin addresses: ${offOrigin.slice(0, 5).join(' ')}`);
        // The count covers the workers only if their requests were seen at all: the Butterfly V4
        // worker imports the engine itself.
        const workerRequests = requests.filter((e) => workerSessions.has(e.sessionId)).map((e) => e.params.request.url);
        check(workerRequests.some((u) => u.endsWith('/pkg/uor_r4_integer.js')), `studio: no worker request to the engine was logged (${workerRequests.length} worker requests)`);
        cdp.close();
        return { replies: out, models_listed: names, load_seconds: loadSeconds, steps, seconds, home_chat: homeChat, off_origin_requests: offOrigin, worker_requests: workerRequests.length, engine: status.engine ?? null };
    } finally {
        chrome.kill();
        server.close();
        await new Promise((r) => setTimeout(r, 300));
        rmSync(profile, { recursive: true, force: true });
    }
}

// ---- main -------------------------------------------------------------------------------------

// Preview: `--serve PORT --dist DIR --checkpoint C --tokenizer T` serves the built Studio and the
// mirror on 127.0.0.1:PORT until stopped, and checks nothing.
const serveAt = process.argv.indexOf('--serve');
if (serveAt !== -1) {
    const a = Object.fromEntries(process.argv.slice(2).flatMap((v, i, all) => (v.startsWith('--') ? [[v.slice(2), all[i + 1]]] : [])));
    const server = await startServer(resolve(a.dist), { [ENTRY_ARTIFACT_FILE]: resolve(a.checkpoint), [ENTRY_TOKENIZER_FILE]: resolve(a.tokenizer) }, Number(a.serve));
    const origin = `http://127.0.0.1:${server.address().port}`;
    console.log(`${origin}/index.html?butterflyMirror=${origin}/__bfy4_mirror__/`);
    await new Promise(() => {});
}

const args = parseArgs(process.argv.slice(2));
const checkpoint = new Uint8Array(readFileSync(args.checkpoint));
const tokenizer = new Uint8Array(readFileSync(args.tokenizer));
const checkpointSha = sha256(checkpoint);
const tokenizerSha = sha256(tokenizer);
const conversations = readdirSync(args.prompts)
    .filter((f) => f.endsWith('.json'))
    .sort()
    .map((f) => {
        const file = join(args.prompts, f);
        return { name: basename(f, '.json'), file, messages: JSON.parse(readFileSync(file, 'utf8')) };
    });
check(conversations.length > 0, 'no conversations');

const hosts = { cli: cliLeg(args, conversations, checkpointSha, tokenizerSha) };
if (args['cli-record']) hosts.record = recordLeg(args, conversations);
const { mod, wasmSha256 } = await loadEngine();
const engine = engineLeg(mod, checkpoint, checkpointSha, tokenizer, tokenizerSha, conversations, args.cap);
hosts.engine = engine.replies;
const worker = await workerLeg(checkpoint, checkpointSha, tokenizer, tokenizerSha, conversations, args.cap);
hosts.worker = worker.replies;
let studio = null;
if (args.dist) {
    studio = await studioLeg(args, conversations, checkpointSha);
    hosts.studio = studio.replies;
}

const rows = [];
let equalRows = 0;
for (const { name, messages } of conversations) {
    const ref = hosts.cli[name];
    const row = { name, user: messages.at(-1).content, turns: messages.length, stop: ref?.stop ?? null, reply: ref ? ref.bytes.toString('utf8') : null, reply_sha256: ref ? sha256(ref.bytes) : null, hosts: {} };
    let all = Boolean(ref);
    for (const [host, replies] of Object.entries(hosts)) {
        const got = replies[name];
        const same = Boolean(ref && got && Buffer.compare(got.bytes, ref.bytes) === 0 && JSON.stringify(got.ids) === JSON.stringify(ref.ids) && got.stop === ref.stop && JSON.stringify(got.promptIds) === JSON.stringify(ref.promptIds));
        row.hosts[host] = same;
        if (!same) {
            all = false;
            failures.push(`${name}: ${host} differs from the command line`);
        }
    }
    equalRows += all ? 1 : 0;
    rows.push(row);
}

const report = {
    schema: 'uor-r4.butterfly-v4-studio-parity/1',
    model: MODEL,
    checkpoint_sha256: checkpointSha,
    tokenizer_sha256: tokenizerSha,
    wasm_sha256: wasmSha256,
    cap: args.cap,
    hosts: Object.keys(hosts),
    conversations: conversations.length,
    equal_on_every_host: equalRows,
    controls: { engine: engine.controls, worker: worker.controls },
    node_engine_steps_per_second: Number((engine.steps / engine.seconds).toFixed(1)),
    studio: studio && { models_listed: studio.models_listed, load_seconds: studio.load_seconds, engine: studio.engine, steps_per_second: Number((studio.steps / studio.seconds).toFixed(1)), home_chat: studio.home_chat, off_origin_requests: studio.off_origin_requests.length, worker_requests: studio.worker_requests },
    rows,
    failures,
};
const text = `${JSON.stringify(report, null, 2)}\n`;
if (args.out) writeFileSync(args.out, text);
for (const row of rows) console.log(`${Object.values(row.hosts).every(Boolean) ? 'EQUAL' : 'DIFF '} ${row.name.padEnd(20)} [${row.stop}] ${JSON.stringify(row.reply)}`);
console.log(`${equalRows} of ${conversations.length} equal on ${Object.keys(hosts).join(', ')}; controls engine ${JSON.stringify(engine.controls)} worker ${JSON.stringify(worker.controls)}`);
if (failures.length) {
    console.error(`FAIL\n${failures.join('\n')}`);
    process.exit(1);
}
console.log('PASS');
