// Synthetic WASM responses only. Exercise the unchanged worker and runtime
// function bodies with injected transport, then the real turn loop and exporter.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { runInNewContext } from 'node:vm';
import { newTokenTrace, runUorR4AgentTurn } from '../shell/r4-agent-loop.mjs';
import { exportTokenTrace } from '../vendor/prism/hologram.token-trace.mjs';

function entry(path, name, end, env) {
  const source = readFileSync(new URL('../shell/' + path, import.meta.url), 'utf8');
  const start = source.indexOf('async function ' + name + '(');
  const stop = source.indexOf(end, start);
  assert.ok(start >= 0 && stop > start);
  return runInNewContext('(' + source.slice(start, stop).trim() + ')', env);
}

test('cache counts stay optional through the worker, runtime, trace and JSON export', async () => {
  for (const [reported, expected] of [
    [undefined, null], [0, 0], [41, 41], [-1, null], [1.5, null], ['7', null], [null, null],
  ]) {
    const posts = [];
    const worker = entry('uor-v13-worker.mjs', 'handleGenerateV13', 'async function handleTestStitchRecover', {
      performance, activeTurn: null, activeTurnPromise: null, mountedModelId: null,
      self: { postMessage: (msg) => posts.push(msg) },
      getWasm: async () => ({
        v13_status: () => '{"mounted":true}',
        v13_begin_turn: () => '{"ok":true,"turn_id":1}',
        v13_step_turn: () => JSON.stringify({
          ok: true, status: 'done', full_text: 'ok', tokens_emitted: 1,
          stop_reason: 'eos', prefix_reused_tokens: reported,
        }),
      }),
    });
    await worker(1, {});
    assert.equal(posts.length, 1);
    assert.equal(posts[0].action, 'v13_complete');
    assert.equal(posts[0].prefixReusedTokens, expected, 'worker ' + reported);
    const modelId = 'uor-r4:qwen3-0.6b';
    const generate = entry('uor-r4-runtime.mjs', 'generate', 'export async function prewarmIfCached', {
      normalizeModelId: () => 'qwen3-0.6b', serializeOp: (f) => f(), ensureModelLoadedQueued: async () => {},
      NATIVE_READER_MODEL: { id: 'reader' }, loadedButterflyV4Entry: null, loadedCapabilities: {},
      defaultSpeculative: false, callV13Worker: async () => posts[0],
    });
    const trace = newTokenTrace({ modelId });
    const result = await runUorR4AgentTurn({
      modelId, chatId: 'test', messages: [], userPrompt: 'hello', trace,
      uorR4Runtime: { generate }, onText() {},
    });
    assert.equal(result.prefixReusedTokens, expected, 'turn ' + reported);
    assert.equal(trace.prefixReusedTokens, expected, 'trace ' + reported);
    const plain = JSON.parse(JSON.stringify(exportTokenTrace(trace)));
    assert.equal(plain.prefixReusedTokens, expected);
    assert.equal(plain.stopReason, 'eos');
    assert.equal(plain.includesContent, false);
  }
});
