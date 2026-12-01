// Usage: node run.mjs WASM SHIM_DIST CHROME NATIVE MODEL TOKENIZER MANIFEST SYNTHETIC_MESSAGE_DIR NEW_DIR
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import { createServer } from "node:http";
import { mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { cpus } from "node:os";

const [wasm, shim, chrome, native, model, tokenizer, manifest, messages, out] = process.argv.slice(2);
assert.equal(process.argv.length, 11, "expected nine arguments");
await mkdir(out, {mode:0o700});
const digest = bytes => createHash("sha256").update(bytes).digest("hex");
const assets = new Map([["chat.wasm", wasm], ["model", model], ["tokenizer", tokenizer], ["manifest", manifest],
    ["msg0", join(messages,"0.messages.json")], ["msg1", join(messages,"1.messages.json")],
    ["probe.mjs", new URL("./probe.mjs", import.meta.url)]]);
for (const name of await readdir(shim)) {
    if (name.endsWith(".js")) assets.set("shim/" + name, join(shim, name));
}
const manifestHash = digest(await readFile(manifest));
const nonce = "/" + randomUUID() + "/";
const result = Promise.withResolvers();
const server = createServer(async (req, res) => {
    try {
        const name = req.url.startsWith(nonce) ? req.url.slice(nonce.length) : null;
        if (req.method === "POST" && name === "result") {
            let body = "";
            for await (const part of req) {
                body += part;
                if (body.length > 262144) throw new Error("oversized finite result");
            }
            result.resolve(JSON.parse(body));
            res.end();
        } else if (req.method === "GET" && name === "") {
            res.setHeader("Content-Type", "text/html");
            res.end('<!doctype html><meta charset="utf-8"><script type="module" src="probe.mjs"></script>');
        } else if (req.method === "GET" && assets.has(name)) {
            res.setHeader("Content-Type", /\.m?js$/.test(name) ? "text/javascript" : "application/octet-stream");
            res.end(await readFile(assets.get(name)));
        } else {
            res.writeHead(404).end();
        }
    } catch (e) {
        res.writeHead(500).end();
        result.reject(e);
    }
});
await new Promise((resolve, reject) => server.once("error",reject).listen(0,"127.0.0.1",resolve));
const url = "http://127.0.0.1:" + server.address().port + nonce;
const browser = spawn(chrome, ["--headless", "--disable-gpu", "--disable-background-networking",
    "--no-first-run", "--disable-sync", "--user-data-dir=" + join(out,"chrome-profile"), url], {stdio:"ignore"});
browser.on("error", result.reject);
browser.on("exit", code => result.reject(new Error("browser exited " + code)));
const timeout = setTimeout(() => result.reject(new Error("browser test timed out")), 120000);
try {
    const raw = await result.promise;
    await writeFile(join(out, "browser.json"), JSON.stringify(raw) + "\n", {flag:"wx"});
    if (raw.error) throw new Error(raw.stack || raw.error);
    const expected = [["msg0",1,true],["msg1",1,true],["msg0",6,true],["msg1",6,true],["msg0",1,false]];
    assert.deepEqual(raw.cases.map(c => [c.message,c.cap,c.valid]),expected);
    const rows = [];
    for (const c of raw.cases) {
        const traceName = join(out, c.message + "-" + c.cap + "-" + c.valid + ".native.json");
        const ref = spawnSync(native, ["--butterfly-v4",manifest,c.valid ? manifestHash : "0".repeat(64),
            model,tokenizer,assets.get(c.message),String(c.cap),"--trace",traceName]);
        if (ref.error) throw ref.error;
        assert.equal(c.code,ref.status);
        if (c.valid) {
            assert.equal(c.code,0);
            const trace = JSON.parse(await readFile(traceName));
            assert.deepEqual(c.trace,trace);
            assert.equal(c.stdoutHex,ref.stdout.toString("hex"));
            const eos = trace.stop === "eos";
            if (eos) assert.equal(trace.emitted.at(-1),trace.eos_id);
            assert.equal(trace.state_boundaries.length, trace.emitted.length + (eos ? 0 : 1));
            rows.push({message:c.message, cap:c.cap, prefix_sha256:trace.prefix_u16le_sha256,
                emitted:trace.emitted, stop:trace.stop, matched_state_boundaries:trace.state_boundaries.length});
        } else {
            assert.equal(c.code,1);
            assert.equal(c.trace,null);
            assert.match(c.stderr,/manifest SHA-256 mismatches its trusted pin/);
            assert.match(ref.stderr.toString(),/manifest SHA-256 mismatches its trusted pin/);
            await assert.rejects(readFile(traceName), {code:"ENOENT"});
        }
    }
    assert.notEqual(rows[0].prefix_sha256,rows[1].prefix_sha256);
    for (const [short, longer] of [[rows[0],rows[2]], [rows[1],rows[3]]]) {
        assert.deepEqual(longer.emitted.slice(0,short.emitted.length),short.emitted);
        if (short.stop === "eos") assert.deepEqual(longer.emitted,short.emitted);
        if (longer.stop === "cap") assert.equal(longer.emitted.length,longer.cap);
        assert(["cap","eos"].includes(longer.stop));
    }
    const files = {};
    for (const [key, path] of [["wasm",wasm], ["native",native], ["model",model], ["manifest",manifest],
        ["tokenizer",tokenizer],["msg0",assets.get("msg0")],["msg1",assets.get("msg1")]]) {
        files[key] = digest(await readFile(path));
    }
    const receipt = {schema:"uor-r4.4411-finite-browser/1",browser:basename(chrome),
        browser_version:spawnSync(chrome,["--version"],{encoding:"utf8"}).stdout.trim(),
        user_agent:raw.userAgent, wasm_bytes:(await readFile(wasm)).length, files, rows,
        exact_native_trace_and_stdout:true, wrong_manifest_rejected_before_trace:true};
    const calls = raw.cases.map(({message,cap,valid,initialBytes,finalBytes,elapsedMs}) => {
        assert(initialBytes > 0 && initialBytes % 65536 === 0);
        assert(finalBytes >= initialBytes && finalBytes % 65536 === 0);
        assert(Number.isFinite(elapsedMs) && elapsedMs >= 0);
        return {message,cap,valid,initial_linear_bytes:initialBytes,final_linear_bytes:finalBytes,
            wasi_start_wall_ms:elapsedMs};
    });
    const footprint = {schema:"uor-r4.4411-finite-browser-footprint/1", files, browser:receipt.browser_version,
        cpu:cpus()[0].model, wasm_bytes:receipt.wasm_bytes, model_bytes:(await readFile(model)).length, calls};
    await writeFile(join(out,"footprint.json"),JSON.stringify(footprint,null,2) + "\n",{flag:"wx"});
    await writeFile(join(out,"receipt.json"),JSON.stringify(receipt,null,2) + "\n",{flag:"wx"});
    console.log(JSON.stringify(receipt));
} finally {
    clearTimeout(timeout);
    browser.kill();
    server.closeAllConnections();
    server.close();
}
