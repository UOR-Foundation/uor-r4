// hologram-forge (ours, not upstream's; see VENDORED.md): what a Home chat token trace exports.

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
    tokenCount: tokenTotal(trace),
    includesContent: includeContent,
    events: trace.events.map(({ round, count, atMs, ids, text }) => ({
      round, count, atMs, ...(includeContent ? { ids, text } : {}),
    })),
  };
}
