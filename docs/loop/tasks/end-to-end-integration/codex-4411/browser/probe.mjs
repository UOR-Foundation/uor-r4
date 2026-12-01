// A finite browser replay of the ordinary Rust CLI, using in-memory WASI files.
import { WASI, File, OpenFile, PreopenDirectory } from "./shim/index.js";

async function load(name) {
    const response = await fetch(name);
    if (!response.ok) throw new Error("asset " + name + " returned " + response.status);
    return new Uint8Array(await response.arrayBuffer());
}

async function replay() {
    const module = await WebAssembly.compile(await load("chat.wasm"));
    const files = new Map();
    for (const name of ["model", "tokenizer", "manifest", "msg0", "msg1"]) {
        files.set(name, await load(name));
    }
    const sha = await crypto.subtle.digest("SHA-256", files.get("manifest"));
    const manifestHash = Array.from(new Uint8Array(sha), b => b.toString(16).padStart(2, "0")).join("");
    const cases = [];
    for (const [message, cap, valid] of [["msg0",1,true], ["msg1",1,true], ["msg0",6,true], ["msg1",6,true], ["msg0",1,false]]) {
        const dir = new PreopenDirectory(".", Array.from(files, ([name, data]) => [name, new File(data, {readonly: true})]));
        const stdout = new File([]), stderr = new File([]);
        const fds = [new OpenFile(new File([])), new OpenFile(stdout), new OpenFile(stderr), dir];
        const args = ["uor-chat", "--butterfly-v4", "manifest", valid ? manifestHash : "0".repeat(64),
            "model", "tokenizer", message, String(cap), "--trace", "trace"];
        const wasi = new WASI(args, [], fds);
        const instance = await WebAssembly.instantiate(module, {wasi_snapshot_preview1: wasi.wasiImport});
        const initialBytes = instance.exports.memory.buffer.byteLength;
        const started = performance.now();
        const code = wasi.start(instance);
        const elapsedMs = performance.now() - started;
        const finalBytes = instance.exports.memory.buffer.byteLength;
        const traceFile = dir.dir.contents.get("trace");
        const trace = traceFile ? JSON.parse(new TextDecoder().decode(traceFile.data)) : null;
        const stdoutHex = Array.from(stdout.data, b => b.toString(16).padStart(2, "0")).join("");
        cases.push({message, cap, valid, code, stdoutHex, stderr: new TextDecoder().decode(stderr.data), trace,
            initialBytes, finalBytes, elapsedMs});
    }
    return {userAgent: navigator.userAgent, cases};
}

try {
    const result = await replay();
    await fetch("result", {method: "POST", body: JSON.stringify(result)});
} catch (error) {
    await fetch("result", {method: "POST", body: JSON.stringify({error: String(error), stack: error.stack})});
}
