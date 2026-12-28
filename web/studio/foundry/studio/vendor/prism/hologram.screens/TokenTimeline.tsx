// The tokens the local model's worker reported for the latest reply of a chat, one row per event.
import { useId, useState } from "react";
import { Button } from "@/components/ui/button";
import { activityView, exportTokenTrace, tokenTotal, type TokenTrace } from "../hologram.token-trace.mjs";

const NOT_REPORTED = "not reported";

export function TokenTimeline({ trace }: { trace: TokenTrace }) {
  const [includeContent, setIncludeContent] = useState(false);
  const [showActivity, setShowActivity] = useState(false);
  const total = tokenTotal(trace);

  const download = () => {
    const json = JSON.stringify(exportTokenTrace(trace, { includeContent }), null, 2);
    const url = URL.createObjectURL(new Blob([json], { type: "application/json" }));
    const a = document.createElement("a");
    a.href = url;
    a.download = `token-trace-${trace.id}.json`;
    a.click();
    URL.revokeObjectURL(url);
  };

  let shown = 0;
  return (
    <details className="mt-2 border-t border-border/60 pt-2 text-xs" data-testid="token-timeline">
      <summary className="cursor-pointer text-muted-foreground">
        Token timeline of the latest reply ({total} {total === 1 ? "token" : "tokens"})
      </summary>
      <dl className="my-2 grid grid-cols-[auto_1fr] gap-x-3 gap-y-0.5">
        <dt className="text-muted-foreground">Model</dt>
        <dd className="break-all">{trace.modelId}</dd>
        <dt className="text-muted-foreground">Artifact SHA-256</dt>
        <dd className="break-all font-mono">{trace.artifactSha256 ?? NOT_REPORTED}</dd>
        <dt className="text-muted-foreground">Stopped by</dt>
        <dd>{trace.stopReason ?? NOT_REPORTED}</dd>
        <dt className="text-muted-foreground">Generation rounds</dt>
        <dd>
          <ol>
            {trace.rounds.map(({ outcome, stopReason }, i) => (
              <li key={i}>Round {i + 1} · {outcome}{stopReason != null && ` · ${stopReason}`}</li>
            ))}
          </ol>
        </dd>
        <dt className="text-muted-foreground">Reported prompt tokens reused from cache</dt>
        <dd>{trace.prefixReusedTokens ?? NOT_REPORTED}</dd>
        {/* No engine the Studio lists sends a margin. */}
        <dt className="text-muted-foreground">Token margins</dt>
        <dd>{NOT_REPORTED}</dd>
      </dl>
      <div
        className="max-h-56 overflow-auto rounded-lg border border-border/60"
        role="region"
        aria-label="Token events"
        tabIndex={0}
      >
        <table className="w-full text-left">
          <caption className="sr-only">Token events in the order the model worker sent them</caption>
          <thead className="sticky top-0 bg-background text-muted-foreground">
            <tr>
              {["Tokens", "Round", "Received", "Ids", "Text"].map((name) => (
                <th key={name} scope="col" className="px-2 py-1 font-medium">{name}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {trace.events.map((event, i) => {
              const first = shown + 1;
              shown += event.count;
              return (
                <tr key={i} className="border-t border-border/40 align-top">
                  <th scope="row" className="whitespace-nowrap px-2 py-1 font-normal tabular-nums">
                    {event.count === 1 ? first : `${first}–${shown}`}
                  </th>
                  <td className="px-2 py-1 tabular-nums">{event.round + 1}</td>
                  <td className="whitespace-nowrap px-2 py-1 tabular-nums">{event.atMs} ms</td>
                  <td className="px-2 py-1 font-mono">{event.ids ? event.ids.join(" ") : NOT_REPORTED}</td>
                  <td className="whitespace-pre-wrap break-words px-2 py-1 font-mono">
                    {event.text === null ? NOT_REPORTED : JSON.stringify(event.text)}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      {showActivity && <ActivityView trace={trace} />}
      <div className="mt-2 flex flex-wrap items-center gap-3">
        <Button type="button" variant="outline" size="sm" aria-expanded={showActivity} onClick={() => setShowActivity(!showActivity)}>
          Activity view
        </Button>
        <Button type="button" variant="outline" size="sm" onClick={download} data-testid="token-timeline-export">
          Export JSON
        </Button>
        <label className="inline-flex items-center gap-1.5">
          <input type="checkbox" checked={includeContent} onChange={(e) => setIncludeContent(e.target.checked)} />
          Include token ids and text
        </label>
      </div>
    </details>
  );
}

// The same events as the table, drawn on three recorded values. Nothing moves unless the reader moves the slider.
function ActivityView({ trace }: { trace: TokenTrace }) {
  const [depth, setDepth] = useState(() => (matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 60));
  const slider = useId();
  const { max, points, axes } = activityView(trace, depth / 100);
  const x = (p: [number, number]) => 12 + p[0] * 296;
  const y = (p: [number, number]) => 168 - p[1] * 156;
  const line = (a: [number, number], b: [number, number]) => ({ x1: x(a), y1: y(a), x2: x(b), y2: y(b) });
  return (
    <figure className="mt-2 rounded-lg border border-border/60 p-2" data-testid="token-activity">
      <svg
        viewBox="0 0 320 180"
        className="mx-auto block w-full max-w-xl"
        role="img"
        aria-label={`${trace.events.length} token events by time received, tokens so far and tokens in the event. The table above lists the same events.`}
      >
        <g className="stroke-muted-foreground" strokeWidth="1">
          <line {...line(axes.origin, axes.atMs)} />
          <line {...line(axes.origin, axes.tokens)} />
          {depth > 0 && <line {...line(axes.origin, axes.count)} strokeDasharray="3 2" />}
        </g>
        {points.map(({ base, at }, i) => (
          <g key={i} className="fill-primary stroke-primary">
            {depth > 0 && <line {...line(base, at)} strokeWidth="1" opacity="0.4" />}
            <circle cx={x(at)} cy={y(at)} r="2.5" stroke="none" />
          </g>
        ))}
      </svg>
      <figcaption className="mt-1 space-y-0.5 text-muted-foreground">
        <div>Across: time received, 0 to {max.atMs} ms</div>
        <div>Up: tokens so far, 0 to {max.tokens}</div>
        <div>{depth > 0 ? `Back (dashed): tokens in the event, 0 to ${max.count}` : "Flat: tokens in the event are not drawn"}</div>
      </figcaption>
      <div className="mt-2 flex items-center gap-2">
        <label htmlFor={slider}>Depth</label>
        <input id={slider} type="range" min={0} max={100} step={10} value={depth} onChange={(e) => setDepth(Number(e.target.value))} />
      </div>
    </figure>
  );
}
