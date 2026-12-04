#!/usr/bin/env bash
# [claude] claude-483: the owner's bar (2026-12-04T04:28:56Z), per snapshot, from the dev run's verdict.json and the
# probe's alignment.json and s483-<snapshot>.json. A snapshot clears the bar only when every part holds at once:
#   job rows, job key higher >= 384/512; home rows, home key higher >= 384/512 (raw q.c, first entry);
#   headline synonym rows >= 120/148 (raw);
#   spent-panel role_swapped <= complete/4 (part 2, raw, all 512 pairs);
#   TRUNK_ACK_SHORTCUT_GONE and CONTROLS_ZERO;
#   P > 0 and Q > 0;
#   spent-panel pairs > 250/512 (part 2, raw).
# Reads only; draws no panel. usage: bar.sh RUN1_DIR PROBE1_DIR > bar.json
set -euo pipefail
RUN1=$1; PROBE=$2
SN="s25 s50 s100 s150 s200"
jq -n --slurpfile v "$RUN1/verdict.json" --slurpfile a "$PROBE/alignment.json" \
  --slurpfile p2 <(for s in $SN; do jq -c --arg s "$s" '{s: $s, t: .part2.raw.total}' "$PROBE/s483-$s.json"; done | jq -s .) \
  --arg names "$SN" '
  ($names | split(" ")) as $N | $v[0] as $v |
  def al(s): ($a[0] | map(select(.file == "claude-483-" + s))[0]);
  def sp(s): ($p2[0] | map(select(.s == s))[0].t);
  [$N[] as $s | al($s) as $al | sp($s) as $t |
    if ([$al.job_all.raw, $al.home_all.raw, $al.synonym_headline.raw, $al.synonym_headline.rows, $t.pairs, $t.complete,
         $t.role_swapped, $v.P_exact[$s], $v.Q_exact[$s], $v.m2_pairs[$s]] | all(type == "number")) and $al.synonym_headline.rows == 148
       and ([$v.TRUNK_ACK_SHORTCUT_GONE[$s], $v.CONTROLS_ZERO] | all(type == "boolean"))
    then . else error("a bar input for \($s) is missing") end |
    {snapshot: $s,
     job: $al.job_all.raw, home: $al.home_all.raw, synonyms: $al.synonym_headline.raw,
     spent_pairs: $t.pairs, spent_complete: $t.complete, spent_role_swapped: $t.role_swapped,
     P: $v.P_exact[$s], Q: $v.Q_exact[$s], dev_pairs: $v.m2_pairs[$s],
     ablated_imperative_acks: $v.m2_imperative_acks_ablated[$s],
     parts: {job_ge_384: ($al.job_all.raw >= 384), home_ge_384: ($al.home_all.raw >= 384),
             synonyms_ge_120: ($al.synonym_headline.raw >= 120),
             spent_role_swapped_le_quarter: (4 * $t.role_swapped <= $t.complete),
             shortcut_gone_controls_zero: ($v.TRUNK_ACK_SHORTCUT_GONE[$s] and $v.CONTROLS_ZERO),
             p_and_q_gt_0: ($v.P_exact[$s] > 0 and $v.Q_exact[$s] > 0),
             spent_pairs_gt_250: ($t.pairs > 250)}}
    | . + {clears_bar: (.parts | all), failing: [.parts | to_entries[] | select(.value | not) | .key]}]
  | . as $rows | [$rows[] | select(.clears_bar)] as $c
  | (if ($c | length) > 0
     then ($c | to_entries | max_by([.value.spent_pairs, .value.dev_pairs, .key]) | .value.snapshot)
     else ($rows | to_entries | max_by([.value.dev_pairs, .key]) | .value.snapshot) end) as $best
  | {owner_bar: "2026-12-04T04:28:56Z", snapshots: $rows, cleared: [$c[] | .snapshot],
     best_snapshot: $best, best_rule: "SHEET rule 4: among cleared, most spent pairs, then dev pairs, then later; else most dev pairs, then later",
     note: "spent-panel counts are development counts on spent panels, not a blind read; no panel is drawn here"}'
