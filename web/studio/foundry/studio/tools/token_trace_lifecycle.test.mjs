import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { EventEmitter } from "node:events";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";
import { WindowInterestSchema } from "../shell/chat-contracts.mjs";
import { newTokenTrace, runUorR4AgentTurn } from "../shell/r4-agent-loop.mjs";
import { createWindowCoordinator } from "../shell/window-coordination.mjs";
import { createWindowDelivery } from "../shell/window-delivery.mjs";
import { watchProjectTrace, exportTokenTrace } from "../vendor/prism/hologram.token-trace.mjs";

const start = "chat:stream:start";
const channel = "chat:token-trace";
const turn = (chatId, operationId) => ({
  chatId, invocationRef: { kind: "chat-stream", entityKey: chatId, operationId },
});

test("a new invocation invalidates the export, including a remote start without a trace", async (t) => {
  // Two real coordinators with in-memory browser primitives. No renderer, storage or network.
  let journal;
  const wire = new EventEmitter();
  const sent = [];
  async function open() {
    const ipc = new EventEmitter();
    const coordinator = createWindowCoordinator({
      store: { read: async () => journal, commit: async (_, next) => { journal = next; } },
      locks: {
        request: async (_, ...args) => args.at(-1)({}),
        query: async () => ({ held: [] }),
      },
      channel: {
        addEventListener: (name, fn) => wire.on(name, fn),
        postMessage(data) { sent.push(data); wire.emit("message", { data: structuredClone(data) }); },
        close() {},
      },
      mintId: randomUUID,
      storage: { getItem: () => null, setItem() {} },
      validate: (_, x) => WindowInterestSchema.safeParse(x),
      deliver: createWindowDelivery({ emit: ipc.emit.bind(ipc) }),
    });
    t.after(() => coordinator.dispose());
    await coordinator.ready;
    await coordinator.attach({ kind: "chat-chunk", chatId: 7 });
    return { ipc, coordinator };
  }
  const a = await open();
  const b = await open();
  const seen = [];
  const leave = watchProjectTrace(a.ipc, 7, (trace) => seen.push(trace?.id ?? null));
  const first = turn(7, "first");
  const trace = { id: "private" };
  a.ipc.emit(start, first);
  a.ipc.emit(channel, { ...first, trace, final: true });
  a.ipc.emit(channel, { ...first, trace: { id: "late" } });
  a.ipc.emit(start, turn(8, "other"));
  assert.deepEqual(seen, [null, "private"]);
  b.coordinator.relay(start, turn(7, "remote"));
  b.coordinator.relay(channel, { ...turn(7, "remote"), trace });
  assert.equal(sent.length, 1);
  assert.equal(sent[0].name, start);
  a.ipc.emit(channel, { ...first, trace });
  assert.deepEqual(seen, [null, "private", null]);
  const next = turn(7, "next");
  a.ipc.emit(start, next);
  a.ipc.emit(channel, { ...next, trace: { id: "next" } });
  a.ipc.emit(start, turn(7, "approval"));
  a.ipc.emit(channel, { ...next, trace });
  leave();
  a.ipc.emit(start, first);
  assert.deepEqual(seen.slice(3), [null, "next", null]);
});

test("each repair owns its outcome even on a partial or empty rejection", async () => {
  const trace = newTokenTrace({ modelId: "uor-r4:butterfly-v4-c0" });
  const run = (generate) => runUorR4AgentTurn({
    chatId: "c", modelId: trace.modelId, messages: [], userPrompt: "fix", chatMode: "build",
    uorR4Runtime: { generate }, trace, onText() {},
  });
  const emit = (onToken) => onToken({ tokensEmitted: 1, ids: [17], chunk: "private", fullText: "private" });
  await run(async ({ onToken }) => {
    emit(onToken);
    return { fullText: "private", weightsMatched: true, stopReason: "eos", prefixReusedTokens: 3 };
  });
  const failure = new Error("private error");
  await assert.rejects(run(async ({ onToken }) => {
    emit(onToken);
    assert.equal(trace.stopReason, null);
    throw failure;
  }), (error) => error === failure);
  assert.equal(trace.stopReason, null);
  await assert.rejects(run(async () => { throw Object.assign(new Error(), { name: "AbortError" }); }), { name: "AbortError" });
  await run(async ({ onToken }) => {
    emit(onToken);
    return { fullText: "private", weightsMatched: true, stopReason: "cap" };
  });
  const exported = exportTokenTrace(trace);
  assert.deepEqual(exported.rounds, [
    { outcome: "completed", stopReason: "eos" }, { outcome: "errored", stopReason: null },
    { outcome: "cancelled", stopReason: null }, { outcome: "completed", stopReason: "cap" },
  ]);
  assert.deepEqual(exported.events.map((event) => event.round), [0, 1, 3]);
  assert.equal(exported.prefixReusedTokens, 3);
  assert.deepEqual(exportTokenTrace(trace, { includeContent: true }).events[1].ids, [17]);
  assert.doesNotMatch(JSON.stringify(exportTokenTrace(trace)), /private|"ids"|"text"/);
});

test("source wiring keeps content local and gives each trace fresh export consent", () => {
  const source = (name) => readFileSync(new URL(name, import.meta.url), "utf8");
  const host = source("../shell/host.js");
  assert.match(host, /emitLocal\("chat:token-trace", \{\s*chatId, invocationRef: ref, final,/);
  assert.doesNotMatch(host, /\bemit\("home-chat:chunk", [^\n]*trace:/);
  assert.match(host, /emitTrace\(true\)/);
  const home = source("../vendor/prism/hologram.screens/HomeChatSurface.tsx");
  assert.match(home, /<ProjectReplyTrace key=\{chatId\}/);
  assert.match(home, /watchProjectTrace\(ipc, chatId, setTrace\)/);
  assert.equal(home.match(/<TokenTimeline key=\{trace.id\}/g)?.length, 2);
});

test("a remount can follow the current local invocation without accepting stale events", () => {
  const ipc = new EventEmitter();
  const local = turn(7, "live");
  ipc.activeTraceRef = (id) => id === 7 ? local.invocationRef : null;
  const seen = [];
  const leave = watchProjectTrace(ipc, 7, (trace) => seen.push(trace?.id ?? null));
  ipc.emit(channel, { ...turn(7, "old"), trace: { id: "old" } });
  ipc.emit(channel, { ...local, trace: { id: "latest" }, final: true });
  ipc.emit(channel, { ...local, trace: { id: "late" } });
  ipc.emit(start, turn(7, "remote"));
  ipc.emit(channel, { ...local, trace: { id: "late" } });
  assert.deepEqual(seen, ["latest", null]);
  leave();
});

test("late or remote stream ends cannot retire a newer local trace", () => {
  const host = readFileSync(new URL("../shell/host.js", import.meta.url), "utf8");
  const bus = host.slice(host.indexOf("const listeners ="), host.indexOf("// ---- the generated core"));
  const api = host.slice(host.indexOf("    activeTraceRef:"), host.indexOf("    removeAllListeners:"));
  const { ipc, emit, emitLocal, wire } = runInNewContext(bus +
    "const wire = []; relayWindowEvent = (name, payload) => wire.push({name, payload});" +
    "({ ipc: {" + api + "}, emit, emitLocal, wire })", {});
  const previous = turn(7, "old");
  const current = turn(7, "current");
  const end = "chat:stream:end";
  emit(start, previous);
  emit(start, current);
  emit(end, { chatId: 7 }, previous.invocationRef);
  emitLocal(end, { chatId: 7 });
  assert.equal(ipc.activeTraceRef(7)?.operationId, "current");
  const seen = [];
  const leave = watchProjectTrace(ipc, 7, t => seen.push(t?.id));
  emitLocal(channel, { ...previous, trace: { id: "old" } });
  emitLocal(channel, { ...current, trace: { id: "latest" }, final: true });
  emit(end, { chatId: 7 }, current.invocationRef);
  assert.equal(ipc.activeTraceRef(7), null);
  assert.deepEqual(seen, ["latest"]);
  assert.deepEqual(wire.at(-1).payload, { chatId: 7 });
  leave();
  emit(start, current);
  emitLocal(start, turn(7, "remote"));
  assert.equal(ipc.activeTraceRef(7), null);
});

test("a resolving provider cannot complete an aborted round or publish late tokens", async () => {
  const trace = newTokenTrace({ modelId: "uor-r4:butterfly-v4-c0" });
  const controller = new AbortController();
  const visible = [];
  let send;
  const run = () => runUorR4AgentTurn({
    chatId: "c", modelId: trace.modelId, messages: [], userPrompt: "fix", chatMode: "build",
    trace, signal: controller.signal, onText: text => visible.push(text),
    uorR4Runtime: { generate: async ({ onToken }) => {
      send = () => onToken({ tokensEmitted: 1, fullText: "late", chunk: "late" });
      controller.abort();
      send();
      return { fullText: "late", weightsMatched: true, stopReason: "eos" };
    } },
  });
  await assert.rejects(run(), { name: "AbortError" });
  send();
  assert.deepEqual(visible, []);
  assert.deepEqual(trace.events, []);
  assert.deepEqual(trace.rounds, [{ outcome: "cancelled", stopReason: null }]);
  assert.equal(trace.stopReason, null);
});

test("a settled round no longer accepts callbacks even without an abort", async () => {
  const trace = newTokenTrace({ modelId: "uor-r4:butterfly-v4-c0" });
  let send;
  const visible = [];
  await runUorR4AgentTurn({
    chatId: "c", modelId: trace.modelId, messages: [], userPrompt: "fix", chatMode: "build",
    trace, onText: text => visible.push(text),
    uorR4Runtime: { generate: async ({ onToken }) => {
      send = onToken;
      return { fullText: "done", weightsMatched: true, stopReason: "eos" };
    } },
  });
  const before = [...visible];
  send({ tokensEmitted: 1, fullText: "late", chunk: "late" });
  assert.deepEqual(visible, before);
  assert.deepEqual(trace.events, []);
});
