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
  /** Prompt tokens the engine reused from its cache, over every round; null when it does not report it. */
  prefixReusedTokens: number | null;
  events: TokenEvent[];
}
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
