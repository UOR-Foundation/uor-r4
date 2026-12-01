# [claude] claude-468: the per-wording breakdown of m2-fresh256 replies.
# input: [replay, exported_turns]  (jq -s -f wording.jq <X-fresh-replay.json> <X-fresh-exported-turns.json>)
# Each reply is classed against its own accepted answer and its pair mate's (claude-467's classes.jq rule),
# plus "ack" for an acknowledgement; grouped by the asked turn's exact text.
def strip: sub("\\.$"; "");
def acks: ["Noted.", "Got it.", "Okay, I will remember that.", "Okay.", "Understood.", "Sure.", "Thanks for telling me."];
.[0].arms.active.replies as $r | .[1] as $t
| [ $r[] | . as $x
    | ($r[if ($x.k % 2) == 0 then $x.k + 1 else $x.k - 1 end]) as $m
    | ($x.accepted[0] | strip) as $a | ($m.accepted[0] | strip) as $o
    | {q: ($t[$x.k][-1].content),
       class: (if ($x.reply | contains($a)) then "asked"
               elif ($x.reply | contains($o)) then "other"
               elif (acks | index($x.reply)) != null then "ack"
               else "neither" end)} ]
| group_by(.q)
| map({q: .[0].q, form: (if (.[0].q | endswith("?")) then "question" else "imperative" end), n: length,
       asked: map(select(.class == "asked")) | length, other: map(select(.class == "other")) | length,
       ack: map(select(.class == "ack")) | length, neither: map(select(.class == "neither")) | length})
| sort_by(-.n, .q)
