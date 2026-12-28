// hologram-forge (ours, not upstream's; see VENDORED.md): what a token trace exports, and where its activity view draws each event.

export function tokenTotal(trace) {
  return trace.events.reduce((n, event) => n + event.count, 0);
}

/** The export of a trace. Token ids count as content: anyone with the tokenizer can turn them back into the text. */
export function exportTokenTrace(trace, { includeContent = false } = {}) {
  return {
    schema: "uor-r4.studio-token-trace/1",
    id: trace.id,
    modelId: trace.modelId,
    artifactSha256: trace.artifactSha256,
    startedAt: trace.startedAt,
    stopReason: trace.stopReason,
    prefixReusedTokens: trace.prefixReusedTokens,
    rounds: trace.rounds.map(({ outcome, stopReason }) => ({ outcome, stopReason })),
    tokenCount: tokenTotal(trace),
    includesContent: includeContent,
    events: trace.events.map(({ round, count, atMs, ids, text }) => ({
      round, count, atMs, ...(includeContent ? { ids, text } : {}),
    })),
  };
}

/**
 * The activity view's three axes, each a recorded value: time received, tokens so far, tokens in the event.
 * `depth` (0 to 1) sets how far the third axis is drawn back in an oblique projection; at 0 the view is a flat
 * chart. Coordinates run from 0 to 1. `base` is the same event with the third value at zero.
 */
export function activityView(trace, depth) {
  const max = {
    atMs: Math.max(1, ...trace.events.map((event) => event.atMs)),
    tokens: Math.max(1, tokenTotal(trace)),
    count: Math.max(1, ...trace.events.map((event) => event.count)),
  };
  const back = depth / 2;
  const place = (x, y, z) => [(x + back * z) / (1 + back), (y + back * z) / (1 + back)];
  let tokens = 0;
  const points = trace.events.map(({ atMs, count }) => {
    tokens += count;
    const x = atMs / max.atMs;
    const y = tokens / max.tokens;
    return { base: place(x, y, 0), at: place(x, y, count / max.count) };
  });
  return { max, points, axes: { origin: place(0, 0, 0), atMs: place(1, 0, 0), tokens: place(0, 1, 0), count: place(0, 0, 1) } };
}

// Stream starts reach all subscribed windows, even when the host takes an early return.
// A late subscriber may recover a matching start from the local host only.
export function watchProjectTrace(ipc, chatId, show) {
  let active = null;
  const operation = ({ invocationRef: ref }) =>
    ref?.kind === "chat-stream" && ref.entityKey === chatId && typeof ref.operationId === "string"
      ? ref.operationId : null;
  const start = (payload) => {
    if (payload?.chatId !== chatId) return;
    active = operation(payload);
    show(null);
  };
  const receive = (payload) => {
    if (!active || payload?.chatId !== chatId || operation(payload) !== active) return;
    if (payload.final) active = null;
    show(payload.trace ?? null);
  };
  active = operation({ invocationRef: ipc.activeTraceRef?.(chatId) });
  const offStart = ipc.on?.("chat:stream:start", start);
  const offTrace = ipc.on?.("chat:token-trace", receive);
  return () => {
    if (typeof offStart === "function") offStart();
    else ipc.removeListener?.("chat:stream:start", start);
    if (typeof offTrace === "function") offTrace();
    else ipc.removeListener?.("chat:token-trace", receive);
  };
}
