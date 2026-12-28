export interface TokenEvent {
  round: number;
  count: number;
  atMs: number;
  ids: number[] | null;
  text: string | null;
}
export interface TokenTrace {
  id: string;
  modelId: string;
  artifactSha256: string | null;
  startedAt: string;
  stopReason: string | null;
  /** Prompt tokens the engine reused from its cache, summed over reported rounds. Null if no round reports reuse. */
  prefixReusedTokens: number | null;
  rounds: { outcome: "running" | "completed" | "cancelled" | "errored"; stopReason: string | null }[];
  events: TokenEvent[];
}
export function watchProjectTrace(
  ipc: {
    activeTraceRef?: (chatId: number) => unknown;
    on?: (channel: string, fn: (payload: unknown) => void) => (() => void) | void;
    removeListener?: (channel: string, fn: (payload: unknown) => void) => void;
  },
  chatId: number,
  show: (trace: TokenTrace | null) => void,
): () => void;
export function tokenTotal(trace: TokenTrace): number;
export function exportTokenTrace(trace: TokenTrace, options?: { includeContent?: boolean }): object;
type Point = [number, number];
export function activityView(
  trace: TokenTrace,
  depth: number,
): {
  max: { atMs: number; tokens: number; count: number };
  points: { base: Point; at: Point }[];
  axes: { origin: Point; atMs: Point; tokens: Point; count: Point };
};
